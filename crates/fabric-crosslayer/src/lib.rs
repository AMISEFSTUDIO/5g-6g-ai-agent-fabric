#![forbid(unsafe_code)]

use fabric_phy_mac::PhyMacOutput;
use fabric_types::{
    ActiveFault, CrossLayerMessage, EngineConfigSnapshot, FaultType, LayerTelemetry, OperatingMode,
    ProtocolLayer, RadioGeneration,
};
use std::collections::VecDeque;

/// Output of upper-layer + cross-layer processing for one network tick.
#[derive(Debug, Clone)]
pub struct CrossLayerStepOutput {
    pub layer_telemetry: LayerTelemetry,
    pub delivered_throughput_mbps: f64,
    pub effective_goodput_mbps: f64,
    pub e2e_latency_ms: f64,
    pub jitter_ms: f64,
    pub packet_delivery_ratio: f64,
    pub emitted_messages: Vec<CrossLayerMessage>,
}

/// Stateful upper stack (RLC, PDCP, RRC, Transport/MEC, Core UPF) + Cross-Layer Semantic Bus.
#[derive(Debug)]
pub struct CrossLayerStack {
    generation: RadioGeneration,
    next_msg_id: u64,
    rlc_stall_cycles: u32,
    pdcp_queue_pkts: f64,
    rrc_ping_pong_events: u32,
    prev_latency_ms: f64,
    primary_upf_healthy: bool,
    standby_upf_active: bool,
    bus_history: VecDeque<CrossLayerMessage>,
}

impl CrossLayerStack {
    /// Initializes a clean cross-layer protocol stack.
    #[must_use]
    pub fn new(generation: RadioGeneration) -> Self {
        Self {
            generation,
            next_msg_id: 1,
            rlc_stall_cycles: 0,
            pdcp_queue_pkts: 12.0,
            rrc_ping_pong_events: 0,
            prev_latency_ms: match generation {
                RadioGeneration::FiveG => 4.5,
                RadioGeneration::SixG => 0.8,
            },
            primary_upf_healthy: true,
            standby_upf_active: false,
            bus_history: VecDeque::with_capacity(64),
        }
    }

    /// Resets stalled RLC ARQ sliding window state (invoked by Auto-Debugger / ReflexGuard).
    pub fn reset_rlc_window(&mut self) {
        self.rlc_stall_cycles = 0;
        self.pdcp_queue_pkts = (self.pdcp_queue_pkts * 0.25).max(6.0);
    }

    /// Switches user-plane forwarding onto the redundant standby GTP-U/N3 UPF path.
    pub fn activate_standby_upf(&mut self) {
        self.standby_upf_active = true;
    }

    /// Restores primary UPF path once primary tunnel health is verified.
    pub fn restore_primary_upf(&mut self) {
        self.primary_upf_healthy = true;
        self.standby_upf_active = false;
    }

    /// Returns recent cross-layer bus messages.
    #[must_use]
    pub fn recent_messages(&self) -> Vec<CrossLayerMessage> {
        self.bus_history.iter().cloned().collect()
    }

    fn push_bus_msg(&mut self, mut msg: CrossLayerMessage, emitted: &mut Vec<CrossLayerMessage>) {
        msg.id = self.next_msg_id;
        msg.urgency = msg.urgency.clamp(0.0, 1.0);
        self.next_msg_id += 1;
        if self.bus_history.len() >= 32 {
            self.bus_history.pop_front();
        }
        self.bus_history.push_back(msg.clone());
        emitted.push(msg);
    }

    /// Advances RLC, PDCP, RRC, Transport/MEC, and Core UPF given PHY/MAC output & faults.
    pub fn step(
        &mut self,
        tick: u64,
        mode: OperatingMode,
        config: &EngineConfigSnapshot,
        phy: &PhyMacOutput,
        active_faults: &[ActiveFault],
    ) -> CrossLayerStepOutput {
        let mut emitted = Vec::new();

        let has_rlc_stall = active_faults
            .iter()
            .any(|f| f.fault_type == FaultType::RlcArqWindowStall);
        let has_bufferbloat = active_faults
            .iter()
            .any(|f| f.fault_type == FaultType::PdcpBufferbloatOverflow);
        let has_ping_pong = active_faults
            .iter()
            .any(|f| f.fault_type == FaultType::RrcHandoverPingPong);
        let has_mec_cong = active_faults
            .iter()
            .any(|f| f.fault_type == FaultType::MecBackhaulCongestion);
        let has_upf_blackhole = active_faults
            .iter()
            .any(|f| f.fault_type == FaultType::UpfTunnelBlackhole);
        let has_oscillation = active_faults
            .iter()
            .any(|f| f.fault_type == FaultType::CrossLayerFeedbackOscillation);

        // --- 1. Cross-Layer Semantic Bus Propagation (Only instant & coherent in Agentic mode) ---
        if matches!(mode, OperatingMode::AgenticCrossLayer) {
            if let Some((target, sig, urgency)) = &phy.fade_warning {
                self.push_bus_msg(
                    CrossLayerMessage {
                        id: 0,
                        tick,
                        source: ProtocolLayer::Phy,
                        target: *target,
                        signal_name: sig.clone(),
                        urgency: *urgency,
                        payload_value: phy.sinr_db,
                    },
                    &mut emitted,
                );
            }
            if phy.prb_utilization > 0.82 {
                self.push_bus_msg(
                    CrossLayerMessage {
                        id: 0,
                        tick,
                        source: ProtocolLayer::Mac,
                        target: ProtocolLayer::TransportMec,
                        signal_name: "mac_congestion_ecn_hint".to_owned(),
                        urgency: (phy.prb_utilization - 0.70).clamp(0.2, 1.0),
                        payload_value: phy.prb_utilization,
                    },
                    &mut emitted,
                );
            }
            if has_mec_cong || config.mec_offload_ratio >= 0.45 {
                self.push_bus_msg(
                    CrossLayerMessage {
                        id: 0,
                        tick,
                        source: ProtocolLayer::TransportMec,
                        target: ProtocolLayer::Pdcp,
                        signal_name: "mec_edge_offload_ready".to_owned(),
                        urgency: 0.55,
                        payload_value: config.mec_offload_ratio,
                    },
                    &mut emitted,
                );
            }
            if has_upf_blackhole || self.standby_upf_active {
                self.push_bus_msg(
                    CrossLayerMessage {
                        id: 0,
                        tick,
                        source: ProtocolLayer::CoreUpf,
                        target: ProtocolLayer::Rrc,
                        signal_name: "upf_standby_path_coupled".to_owned(),
                        urgency: 0.95,
                        payload_value: 1.0,
                    },
                    &mut emitted,
                );
            }
        }

        // --- 2. RLC AM Sliding Window ---
        if has_rlc_stall {
            self.rlc_stall_cycles = self.rlc_stall_cycles.saturating_add(1);
        } else if self.rlc_stall_cycles > 0 {
            self.rlc_stall_cycles = self.rlc_stall_cycles.saturating_sub(2);
        }
        let rlc_window_utilization = if has_rlc_stall {
            (0.75 + 0.05 * f64::from(self.rlc_stall_cycles)).clamp(0.75, 1.0)
        } else {
            (0.18 + phy.harq_retx_rate * 0.45).clamp(0.10, 0.78)
        };
        let rlc_delay_ms = if has_rlc_stall {
            16.0 + f64::from(self.rlc_stall_cycles.min(20)) * 4.5
        } else {
            0.35 + phy.harq_retx_rate * 1.4
        };

        // --- 3. PDCP Bufferbloat, Split-Bearer & ECN Pacing ---
        let arrival_burst = if has_bufferbloat { 180.0 } else { 22.0 };
        let ecn_pacing_relief = if matches!(mode, OperatingMode::AgenticCrossLayer) {
            (1.0 - config.ecn_mark_threshold) * 260.0 + config.pdcp_split_ratio * 120.0
        } else {
            15.0
        };
        let drain_rate = 24.0 + ecn_pacing_relief + config.mec_offload_ratio * 45.0;
        self.pdcp_queue_pkts =
            (self.pdcp_queue_pkts + arrival_burst - drain_rate).clamp(4.0, 950.0);

        let pdcp_split_active =
            config.pdcp_split_ratio >= 0.20 || matches!(mode, OperatingMode::AgenticCrossLayer);
        let pdcp_queue_delay_ms = if matches!(mode, OperatingMode::BaselineSiloed) {
            (self.pdcp_queue_pkts * 0.085).clamp(1.2, 75.0)
        } else {
            (self.pdcp_queue_pkts * 0.022 * (1.0 - config.pdcp_split_ratio * 0.55))
                .clamp(0.15, 22.0)
        };

        // --- 4. RRC Mobility & Handover Ping-Pong ---
        let ho_damped = config.rrc_hysteresis_db >= 3.5 && config.make_before_break_enabled;
        let (rrc_handover_rate, rrc_ho_loss, rrc_delay_ms) = if has_ping_pong && !ho_damped {
            self.rrc_ping_pong_events = self.rrc_ping_pong_events.saturating_add(1);
            (0.85, 0.14, 18.5)
        } else if has_ping_pong && ho_damped {
            (0.12, 0.002, 0.6)
        } else if config.make_before_break_enabled {
            (0.05, 0.0002, 0.15)
        } else {
            (0.14, 0.008, 1.8)
        };

        // --- 5. Transport / MEC Edge Cache Offload ---
        let backhaul_capacity_factor = if has_mec_cong { 0.28 } else { 1.0 };
        let core_bound_fraction = (1.0 - config.mec_offload_ratio).clamp(0.15, 0.95);
        let mec_backhaul_load = (core_bound_fraction / backhaul_capacity_factor).clamp(0.12, 1.0);
        let transport_delay_ms = if has_mec_cong && config.mec_offload_ratio < 0.55 {
            28.0 * (1.0 - config.mec_offload_ratio)
        } else if has_mec_cong {
            2.4
        } else {
            match self.generation {
                RadioGeneration::FiveG => 2.1 * (1.0 - config.mec_offload_ratio * 0.55),
                RadioGeneration::SixG => 0.45 * (1.0 - config.mec_offload_ratio * 0.65),
            }
        };

        // --- 6. Core UPF Primary & Hitless Standby Failover ---
        self.primary_upf_healthy = !has_upf_blackhole;
        let upf_tunnel_drop_rate = if self.primary_upf_healthy || self.standby_upf_active {
            0.0002
        } else {
            // Unmitigated primary UPF blackhole drops virtually all core-bound packets!
            0.96
        };
        let upf_delay_ms = if self.standby_upf_active {
            match self.generation {
                RadioGeneration::FiveG => 1.4,
                RadioGeneration::SixG => 0.35,
            }
        } else {
            match self.generation {
                RadioGeneration::FiveG => 1.2,
                RadioGeneration::SixG => 0.25,
            }
        };

        // --- 7. End-to-End Throughput, Packet Delivery, Latency & Cross-Layer Sync ---
        // HARQ Chase-combining + RLC AM recovers typical 1-5% PHY BLER into negligible IP loss;
        // severe >25% BLER breaks through HARQ budget.
        let harq_exp = 1.6 + (f64::from(config.harq_max_retx) / 4.0);
        let bler_loss = phy.bler.powf(harq_exp).clamp(0.0, 0.65);
        let buffer_tail_drop = if self.pdcp_queue_pkts > 500.0 {
            ((self.pdcp_queue_pkts - 500.0) / 1400.0).clamp(0.0, 0.25)
        } else {
            0.0
        };
        let dual_cast_bonus = if config.dual_cast_redundancy {
            0.85
        } else {
            1.0
        };
        let combined_loss =
            ((bler_loss + rrc_ho_loss + buffer_tail_drop) * dual_cast_bonus).clamp(0.0, 0.92);

        // If primary UPF is blackholed and standby isn't active, core-bound traffic fails.
        let core_survival = 1.0 - upf_tunnel_drop_rate * core_bound_fraction;
        let packet_delivery_ratio = ((1.0 - combined_loss) * core_survival).clamp(0.0, 0.99999);

        let rlc_throughput_factor = if has_rlc_stall { 0.38 } else { 1.0 };
        let mec_cap_factor = if has_mec_cong && config.mec_offload_ratio < 0.50 {
            0.48 + config.mec_offload_ratio * 0.65
        } else {
            1.0
        };

        let delivered_throughput_mbps = (phy.raw_phy_throughput_mbps
            * packet_delivery_ratio
            * rlc_throughput_factor
            * mec_cap_factor)
            .max(0.0);
        // Semantic / neural compression multiplies application-level information goodput!
        let effective_goodput_mbps = delivered_throughput_mbps * config.semantic_compression_ratio;

        let e2e_latency_ms = (phy.mac_air_latency_ms
            + rlc_delay_ms
            + pdcp_queue_delay_ms
            + rrc_delay_ms
            + transport_delay_ms
            + upf_delay_ms)
            .clamp(0.25, 450.0);
        let jitter_ms = (e2e_latency_ms - self.prev_latency_ms).abs();
        self.prev_latency_ms = e2e_latency_ms;

        // Cross-layer sync score measures alignment across all 7 layers (penalized by silos, faults, and oscillation).
        let base_sync = match mode {
            OperatingMode::BaselineSiloed => 0.44,
            OperatingMode::AgenticCrossLayer => 0.93,
        };
        let osc_penalty = if has_oscillation {
            0.28 * (1.0 - config.cross_layer_damping)
        } else {
            0.0
        };
        let queue_penalty = ((self.pdcp_queue_pkts - 60.0).max(0.0) / 1200.0).min(0.25);
        let fault_penalty = (active_faults.len() as f64) * 0.04;
        let sync_bonus = if matches!(mode, OperatingMode::AgenticCrossLayer) {
            0.04 * config.cross_layer_damping
        } else {
            0.0
        };
        let cross_layer_sync_score =
            (base_sync + sync_bonus - osc_penalty - queue_penalty - fault_penalty)
                .clamp(0.15, 0.995);

        let cross_layer_coupling_latency_ms = match mode {
            OperatingMode::BaselineSiloed => 18.0 + pdcp_queue_delay_ms * 0.35,
            OperatingMode::AgenticCrossLayer => 0.14 + (1.0 - cross_layer_sync_score) * 1.2,
        };

        let layer_telemetry = LayerTelemetry {
            phy_sinr_db: phy.sinr_db,
            phy_bler: phy.bler,
            phy_spectral_efficiency_bps_hz: phy.spectral_efficiency_bps_hz,
            phy_ris_gain_db: phy.effective_ris_gain_db,
            mac_mcs_index: phy.mcs_index,
            mac_prb_utilization: phy.prb_utilization,
            mac_urllc_prb_share: phy.urllc_prb_share,
            mac_harq_retx_rate: phy.harq_retx_rate,
            rlc_window_utilization,
            rlc_stall_cycles: self.rlc_stall_cycles,
            pdcp_queue_depth_pkts: self.pdcp_queue_pkts,
            pdcp_split_active,
            rrc_handover_rate,
            rrc_ping_pong_events: self.rrc_ping_pong_events,
            mec_offload_ratio: config.mec_offload_ratio,
            mec_backhaul_load,
            upf_primary_healthy: self.primary_upf_healthy,
            upf_standby_active: self.standby_upf_active,
            upf_tunnel_drop_rate,
            cross_layer_sync_score,
            cross_layer_coupling_latency_ms,
        };

        CrossLayerStepOutput {
            layer_telemetry,
            delivered_throughput_mbps,
            effective_goodput_mbps,
            e2e_latency_ms,
            jitter_ms,
            packet_delivery_ratio,
            emitted_messages: emitted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fabric_phy_mac::PhyMacEngine;
    use fabric_types::ActiveFault;

    #[test]
    fn standby_upf_prevents_blackhole_packet_collapse() {
        let mut phy_engine = PhyMacEngine::new(RadioGeneration::FiveG, 7);
        let mut stack_unprotected = CrossLayerStack::new(RadioGeneration::FiveG);
        let mut stack_protected = CrossLayerStack::new(RadioGeneration::FiveG);
        stack_protected.activate_standby_upf();

        let cfg = EngineConfigSnapshot::agentic_default(RadioGeneration::FiveG);
        let blackhole = [ActiveFault {
            fault_type: FaultType::UpfTunnelBlackhole,
            injected_at_tick: 1,
            severity: 1.0,
            layer: ProtocolLayer::CoreUpf,
            reflex_mitigated: false,
            description: "upf blackhole".to_owned(),
        }];

        let phy = phy_engine.step(2, OperatingMode::AgenticCrossLayer, &cfg, &blackhole);
        let unprotected =
            stack_unprotected.step(2, OperatingMode::BaselineSiloed, &cfg, &phy, &blackhole);
        let protected =
            stack_protected.step(2, OperatingMode::AgenticCrossLayer, &cfg, &phy, &blackhole);

        assert!(unprotected.packet_delivery_ratio < 0.65);
        assert!(protected.packet_delivery_ratio > 0.97);
    }
}
