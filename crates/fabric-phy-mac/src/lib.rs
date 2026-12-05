#![forbid(unsafe_code)]

use fabric_types::{
    ActiveFault, EngineConfigSnapshot, FaultType, OperatingMode, ProtocolLayer, RadioGeneration,
};
use rand::{rngs::StdRng, Rng, SeedableRng};

/// Snapshot of L1 PHY + L2 MAC computations for a single network tick.
#[derive(Debug, Clone)]
pub struct PhyMacOutput {
    pub sinr_db: f64,
    pub bler: f64,
    pub spectral_efficiency_bps_hz: f64,
    pub effective_ris_gain_db: f64,
    pub mcs_index: u8,
    pub prb_utilization: f64,
    pub urllc_prb_share: f64,
    pub harq_retx_rate: f64,
    pub raw_phy_throughput_mbps: f64,
    pub mac_air_latency_ms: f64,
    /// Cross-layer warning emitted when channel fade or contention threatens higher layers.
    pub fade_warning: Option<(ProtocolLayer, String, f64)>,
}

/// Stateful 5G/6G L1 Physical + L2 MAC Channel & Scheduler Engine.
#[derive(Debug)]
pub struct PhyMacEngine {
    generation: RadioGeneration,
    rng: StdRng,
    base_sinr_db: f64,
    prev_sinr_db: f64,
    oscillation_phase: f64,
}

impl PhyMacEngine {
    /// Creates a new deterministic PHY/MAC engine for the given radio generation and RNG seed.
    #[must_use]
    pub fn new(generation: RadioGeneration, seed: u64) -> Self {
        let base_sinr_db = match generation {
            RadioGeneration::FiveG => 18.5,
            RadioGeneration::SixG => 22.0,
        };
        Self {
            generation,
            rng: StdRng::seed_from_u64(seed),
            base_sinr_db,
            prev_sinr_db: base_sinr_db,
            oscillation_phase: 0.0,
        }
    }

    /// Returns nominal carrier bandwidth in MHz and spatial MIMO stream count.
    #[must_use]
    pub const fn radio_profile(&self) -> (f64, f64) {
        match self.generation {
            // 200 MHz NR FR2 / aggregated FR1, 4 MIMO layers
            RadioGeneration::FiveG => (200.0, 4.0),
            // 1200 MHz Sub-THz 140 GHz, 8 coherent Cell-Free MIMO layers
            RadioGeneration::SixG => (1200.0, 8.0),
        }
    }

    /// Advances L1/L2 physics and scheduling by one tick given active faults and config.
    pub fn step(
        &mut self,
        tick: u64,
        mode: OperatingMode,
        config: &EngineConfigSnapshot,
        active_faults: &[ActiveFault],
    ) -> PhyMacOutput {
        // Slow quasi-periodic multipath + mobility fading + bounded Gaussian perturbation.
        let t = tick as f64;
        let mobility_wave = 2.4 * (t * 0.11).sin() + 1.1 * (t * 0.29).cos();
        let noise: f64 = self.rng.gen_range(-0.9..=0.9);

        let blockage_fault = active_faults
            .iter()
            .find(|f| f.fault_type == FaultType::SubThzBeamBlockage);
        let contention_fault = active_faults
            .iter()
            .find(|f| f.fault_type == FaultType::PrbContentionStorm);
        let osc_fault = active_faults
            .iter()
            .find(|f| f.fault_type == FaultType::CrossLayerFeedbackOscillation);

        // Cell-Free MIMO + RIS coherent gain (only strong in Agentic / configured mode).
        let cell_free_gain = match (self.generation, mode) {
            (RadioGeneration::FiveG, OperatingMode::BaselineSiloed) => 0.0,
            (RadioGeneration::FiveG, OperatingMode::AgenticCrossLayer) => 1.8,
            (RadioGeneration::SixG, OperatingMode::BaselineSiloed) => 1.5,
            (RadioGeneration::SixG, OperatingMode::AgenticCrossLayer) => 4.2,
        };

        let blockage_loss_db = blockage_fault.map_or(0.0, |f| match self.generation {
            RadioGeneration::FiveG => 12.5 * f.severity,
            RadioGeneration::SixG => 18.0 * f.severity,
        });

        // RIS steering recovers a large portion of Sub-THz / mmWave blockage when enabled.
        let effective_ris_gain_db = if blockage_fault.is_some() {
            config.ris_steering_gain_db
        } else {
            config.ris_steering_gain_db * 0.65
        };

        // Cross-layer feedback oscillation perturbs effective SINR via power/MCS hunting unless damped.
        self.oscillation_phase += 1.0;
        let osc_sinr_swing = if let Some(f) = osc_fault {
            let undamped = 1.0 - config.cross_layer_damping.clamp(0.0, 0.98);
            7.5 * f.severity * undamped * (self.oscillation_phase * 1.45).sin()
        } else {
            0.0
        };

        let sinr_db =
            (self.base_sinr_db + mobility_wave + noise + cell_free_gain + effective_ris_gain_db
                - blockage_loss_db
                + osc_sinr_swing)
                .clamp(-4.0, 38.0);

        let max_mcs: i32 = match self.generation {
            RadioGeneration::FiveG => 28,
            RadioGeneration::SixG => 31,
        };

        // Ideal MCS tracks SINR while preserving ~3 dB baseline margin for target BLER <= 1%.
        // Positive `mcs_offset` pushes higher QAM orders; excessive offset pushes margin negative and spikes BLER.
        let base_mcs = ((sinr_db + 2.5) * 0.80).round() as i32;
        let target_mcs = (base_mcs + i32::from(config.mcs_offset)).clamp(0, max_mcs);
        let mcs_index = target_mcs as u8;

        // Required SINR threshold for selected MCS with realistic HARQ operating knee.
        let required_sinr = (f64::from(mcs_index) / 0.80) - 5.5;
        let margin_db = sinr_db - required_sinr;
        let bler = (1.0 / (1.0 + ((margin_db + 1.4) * 1.35).exp())).clamp(0.0003, 0.78);

        // Spectral efficiency via MCS cap + Shannon-like scaling * (1 - BLER).
        let linear_sinr = 10.0_f64.powf(sinr_db / 10.0);
        let shannon_bound = (1.0 + linear_sinr).log2();
        let mcs_cap = match self.generation {
            RadioGeneration::FiveG => 0.30 + (f64::from(mcs_index) / 28.0) * 7.5, // up to ~7.8 bps/Hz (256-QAM)
            RadioGeneration::SixG => 0.40 + (f64::from(mcs_index) / 31.0) * 9.5, // up to ~9.9 bps/Hz (1024-QAM)
        };
        let spectral_efficiency_bps_hz = shannon_bound.min(mcs_cap) * (1.0 - bler * 0.80);

        let (bw_mhz, mimo_layers) = self.radio_profile();
        // Framing & cyclic prefix overhead ~16%; cross-layer coordinated MAC eliminates silo starvation waste.
        let framing_eff = 0.84;
        let cross_layer_sched_eff = match mode {
            OperatingMode::BaselineSiloed => 0.72,
            OperatingMode::AgenticCrossLayer => 0.96,
        };

        // PRB utilization & URLLC reservation dynamics.
        let storm_pressure = contention_fault.map_or(0.0, |f| 0.58 * f.severity);
        let base_load = 0.58 + 0.08 * (t * 0.17).sin().abs();
        let prb_utilization = (base_load + storm_pressure).clamp(0.25, 0.995);

        let urllc_prb_share = if contention_fault.is_some() {
            // In baseline mode without isolation clamp, best-effort storm squeezes URLLC share down.
            if config.urllc_prb_reserve_ratio >= 0.35 {
                config.urllc_prb_reserve_ratio
            } else {
                (config.urllc_prb_reserve_ratio * 0.45).max(0.05)
            }
        } else {
            config.urllc_prb_reserve_ratio
        };

        let raw_phy_throughput_mbps = bw_mhz
            * mimo_layers
            * spectral_efficiency_bps_hz
            * framing_eff
            * cross_layer_sched_eff
            * prb_utilization.min(0.95);

        // HARQ retransmission overhead & MAC air-interface latency.
        let harq_retx_rate =
            (bler * (1.0 + 0.12 * f64::from(config.harq_max_retx))).clamp(0.0, 0.85);
        let slot_ms = match self.generation {
            RadioGeneration::FiveG => 0.50,
            RadioGeneration::SixG => 0.125,
        };
        let contention_delay_ms = if contention_fault.is_some() && urllc_prb_share < 0.30 {
            14.0 * (1.0 - urllc_prb_share)
        } else if contention_fault.is_some() {
            1.8
        } else {
            0.0
        };
        let mac_air_latency_ms =
            slot_ms * (1.0 + 3.2 * harq_retx_rate) + contention_delay_ms + (prb_utilization * 0.85);

        let sinr_drop = self.prev_sinr_db - sinr_db;
        self.prev_sinr_db = sinr_db;

        let fade_warning = if matches!(mode, OperatingMode::AgenticCrossLayer)
            && (sinr_drop > 3.0 || bler > 0.12 || blockage_fault.is_some())
        {
            Some((
                ProtocolLayer::Pdcp,
                "phy_fade_precursor_dual_cast".to_owned(),
                (sinr_drop.max(bler * 25.0)).clamp(0.1, 1.0),
            ))
        } else {
            None
        };

        PhyMacOutput {
            sinr_db,
            bler,
            spectral_efficiency_bps_hz,
            effective_ris_gain_db,
            mcs_index,
            prb_utilization,
            urllc_prb_share,
            harq_retx_rate,
            raw_phy_throughput_mbps,
            mac_air_latency_ms,
            fade_warning,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ris_steering_mitigates_subthz_blockage_sinr_drop() {
        let mut eng_no_ris = PhyMacEngine::new(RadioGeneration::SixG, 42);
        let mut eng_with_ris = PhyMacEngine::new(RadioGeneration::SixG, 42);

        let fault = ActiveFault {
            fault_type: FaultType::SubThzBeamBlockage,
            injected_at_tick: 1,
            severity: 1.0,
            layer: ProtocolLayer::Phy,
            reflex_mitigated: false,
            description: "test blockage".to_owned(),
        };

        let mut cfg_no_ris = EngineConfigSnapshot::baseline_default(RadioGeneration::SixG);
        cfg_no_ris.ris_steering_gain_db = 0.0;
        let mut cfg_with_ris = EngineConfigSnapshot::agentic_default(RadioGeneration::SixG);
        cfg_with_ris.ris_steering_gain_db = 10.0;

        let out_no_ris = eng_no_ris.step(
            5,
            OperatingMode::BaselineSiloed,
            &cfg_no_ris,
            std::slice::from_ref(&fault),
        );
        let out_with_ris = eng_with_ris.step(
            5,
            OperatingMode::AgenticCrossLayer,
            &cfg_with_ris,
            std::slice::from_ref(&fault),
        );

        assert!(
            out_with_ris.sinr_db > out_no_ris.sinr_db + 10.0,
            "RIS + Cell-Free MIMO should strongly recover SINR: {} vs {}",
            out_with_ris.sinr_db,
            out_no_ris.sinr_db
        );
        assert!(out_with_ris.raw_phy_throughput_mbps > out_no_ris.raw_phy_throughput_mbps);
    }
}
