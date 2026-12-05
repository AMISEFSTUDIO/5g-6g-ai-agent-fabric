#![forbid(unsafe_code)]

use fabric_crosslayer::CrossLayerStack;
use fabric_faults::{FaultRegistry, ReflexGuard, SnapshotStore};
use fabric_phy_mac::PhyMacEngine;
use fabric_types::{
    ActionAuditRecord, ActionCommand, BenchmarkComparison, ControlAction, CrossLayerTelemetry,
    EngineConfigSnapshot, FabricError, FaultType, NetworkKPIs, OperatingMode, RadioGeneration,
    RunSummary,
};
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

const TICK_DURATION_MS: f64 = 10.0;
const MAX_HISTORY: usize = 300;
const MAX_AUDIT_RECORDS: usize = 128;

/// High-speed 5G/6G Cross-Layer Network Engine coordinating PHY/MAC, Upper Stack, Faults & AI Control.
#[derive(Debug)]
pub struct NetworkEngine {
    generation: RadioGeneration,
    mode: OperatingMode,
    tick: u64,
    seed: u64,
    config: EngineConfigSnapshot,
    phy_mac: PhyMacEngine,
    stack: CrossLayerStack,
    faults: FaultRegistry,
    reflex: ReflexGuard,
    snapshots: SnapshotStore,
    pending_commands: VecDeque<ActionCommand>,
    history: VecDeque<CrossLayerTelemetry>,
    audit_log: VecDeque<ActionAuditRecord>,
    next_audit_seq: u64,
    outage_ticks: u64,
    throughput_sum: f64,
    goodput_sum: f64,
    latency_samples: Vec<f64>,
    pdr_sum: f64,
    sync_sum: f64,
    enable_builtin_tier1_heal: bool,
}

impl NetworkEngine {
    /// Creates a new network engine instance.
    ///
    /// Set `enable_builtin_tier1_heal` to `false` when an external Python Multi-Agent Swarm
    /// drives Tier-1 optimization and causal root-cause fault resolution.
    #[must_use]
    pub fn new(
        generation: RadioGeneration,
        mode: OperatingMode,
        seed: u64,
        enable_builtin_tier1_heal: bool,
    ) -> Self {
        let config = match mode {
            OperatingMode::BaselineSiloed => EngineConfigSnapshot::baseline_default(generation),
            OperatingMode::AgenticCrossLayer => EngineConfigSnapshot::agentic_default(generation),
        };
        Self {
            generation,
            mode,
            tick: 0,
            seed,
            config,
            phy_mac: PhyMacEngine::new(generation, seed),
            stack: CrossLayerStack::new(generation),
            faults: FaultRegistry::new(),
            reflex: ReflexGuard,
            snapshots: SnapshotStore::new(16),
            pending_commands: VecDeque::new(),
            history: VecDeque::with_capacity(MAX_HISTORY),
            audit_log: VecDeque::with_capacity(MAX_AUDIT_RECORDS),
            next_audit_seq: 1,
            outage_ticks: 0,
            throughput_sum: 0.0,
            goodput_sum: 0.0,
            latency_samples: Vec::new(),
            pdr_sum: 0.0,
            sync_sum: 0.0,
            enable_builtin_tier1_heal,
        }
    }

    /// Switches operating mode (`BaselineSiloed` vs `AgenticCrossLayer`) at runtime.
    pub fn set_mode(&mut self, mode: OperatingMode) {
        self.mode = mode;
        self.snapshots
            .save(self.config.clone(), self.tick, "pre-mode-switch");
        self.config = match mode {
            OperatingMode::BaselineSiloed => {
                EngineConfigSnapshot::baseline_default(self.generation)
            }
            OperatingMode::AgenticCrossLayer => {
                EngineConfigSnapshot::agentic_default(self.generation)
            }
        };
        if matches!(mode, OperatingMode::BaselineSiloed) {
            self.stack.restore_primary_upf();
        }
    }

    /// Injects a live fault into the running network.
    pub fn inject_fault(&mut self, fault_type: FaultType, severity: f64) {
        self.faults.inject(fault_type, self.tick, severity);
    }

    /// Clears all active faults immediately (operator reset).
    pub fn clear_faults(&mut self) {
        self.faults.clear_all();
        self.stack.restore_primary_upf();
        self.stack.reset_rlc_window();
    }

    /// Queues external AI Agent or operator control commands for deterministic execution.
    pub fn enqueue_commands(&mut self, commands: Vec<ActionCommand>) {
        for cmd in commands {
            self.pending_commands.push_back(cmd);
        }
    }

    /// Executes an immediate snapshot rollback.
    pub fn rollback_config(&mut self, actor: &str, reason: &str) -> Result<(), FabricError> {
        let restored = self.snapshots.rollback()?;
        self.config = restored;
        self.config.clamp_safe_bounds(self.generation);
        self.record_audit("Tier-1", actor, reason, "rollback_snapshot()");
        Ok(())
    }

    /// Returns latest telemetry frame if at least one tick has executed.
    #[must_use]
    pub fn latest_telemetry(&self) -> Option<&CrossLayerTelemetry> {
        self.history.back()
    }

    /// Returns bounded telemetry time-series history.
    #[must_use]
    pub fn history(&self) -> Vec<CrossLayerTelemetry> {
        self.history.iter().cloned().collect()
    }

    /// Returns current radio generation.
    #[must_use]
    pub const fn generation(&self) -> RadioGeneration {
        self.generation
    }

    /// Returns current operating mode.
    #[must_use]
    pub const fn mode(&self) -> OperatingMode {
        self.mode
    }

    /// Advances the network engine by one tick, executing queued AI actions and Tier-0 reflex guards.
    pub fn step(&mut self) -> CrossLayerTelemetry {
        self.tick += 1;
        let mut tier0_triggered = false;

        // 1. Drain externally queued AI Agent / operator actions.
        let queued: Vec<ActionCommand> = self.pending_commands.drain(..).collect();
        for cmd in queued {
            self.apply_command("Tier-1", &cmd);
        }

        // 2. Run Rust Tier-0 sub-ms ReflexGuard before forwarding user traffic so outages never materialize.
        let reflex_cmds =
            self.reflex
                .evaluate(self.mode, self.generation, &self.config, &mut self.faults);
        if !reflex_cmds.is_empty() {
            tier0_triggered = true;
            for cmd in reflex_cmds {
                self.apply_command("Tier-0", &cmd);
            }
        }

        // 3. Optional standalone Rust Tier-1 auto-resolver (for Rust-only benchmark/demo runs).
        if self.enable_builtin_tier1_heal && matches!(self.mode, OperatingMode::AgenticCrossLayer) {
            self.run_builtin_tier1_stabilizer();
        }

        // 4. Advance L1 PHY + L2 MAC, then upper cross-layer stack + Core UPF.
        let phy_out = self.phy_mac.step(
            self.tick,
            self.mode,
            &self.config,
            self.faults.active_faults(),
        );
        let stack_out = self.stack.step(
            self.tick,
            self.mode,
            &self.config,
            &phy_out,
            self.faults.active_faults(),
        );

        let min_viable_throughput = match self.generation {
            RadioGeneration::FiveG => 120.0,
            RadioGeneration::SixG => 1500.0,
        };
        let outage_this_tick = stack_out.packet_delivery_ratio < 0.88
            || stack_out.e2e_latency_ms > 90.0
            || stack_out.delivered_throughput_mbps < min_viable_throughput;

        if outage_this_tick {
            self.outage_ticks += 1;
        }

        self.throughput_sum += stack_out.delivered_throughput_mbps;
        self.goodput_sum += stack_out.effective_goodput_mbps;
        self.latency_samples.push(stack_out.e2e_latency_ms);
        self.pdr_sum += stack_out.packet_delivery_ratio;
        self.sync_sum += stack_out.layer_telemetry.cross_layer_sync_score;

        let nominal_uptime_pct =
            ((self.tick - self.outage_ticks) as f64 / (self.tick as f64)) * 100.0;

        let qoe_mos = compute_qoe_mos(
            stack_out.effective_goodput_mbps,
            stack_out.e2e_latency_ms,
            stack_out.packet_delivery_ratio,
            self.generation,
        );

        let kpis = NetworkKPIs {
            throughput_mbps: stack_out.delivered_throughput_mbps,
            effective_goodput_mbps: stack_out.effective_goodput_mbps,
            e2e_latency_ms: stack_out.e2e_latency_ms,
            jitter_ms: stack_out.jitter_ms,
            packet_delivery_ratio: stack_out.packet_delivery_ratio,
            qoe_mos,
            nominal_uptime_pct,
            total_ticks: self.tick,
            outage_ticks: self.outage_ticks,
            avg_mttr_ms: self.faults.avg_mttr_ms(),
        };

        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(self.tick * 10, |d| d.as_millis() as u64);

        let frame = CrossLayerTelemetry {
            tick: self.tick,
            timestamp_ms,
            generation: self.generation,
            mode: self.mode,
            layers: stack_out.layer_telemetry,
            kpis,
            config: self.config.clone(),
            active_faults: self.faults.active_faults().to_vec(),
            recent_cross_layer_msgs: stack_out.emitted_messages,
            recent_actions: self.audit_log.iter().rev().take(8).cloned().collect(),
            outage_this_tick,
            tier0_reflex_triggered: tier0_triggered,
        };

        if self.history.len() >= MAX_HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(frame.clone());
        frame
    }

    fn apply_command(&mut self, tier: &str, cmd: &ActionCommand) {
        let summary = cmd.action.summary();
        match &cmd.action {
            ControlAction::SetMcsOffset { offset } => {
                self.config.mcs_offset = *offset;
            }
            ControlAction::SetRisSteering { gain_db } => {
                self.config.ris_steering_gain_db = *gain_db;
            }
            ControlAction::SetUrllcPrbReserve { ratio } => {
                self.config.urllc_prb_reserve_ratio = *ratio;
            }
            ControlAction::SetSemanticCompression { ratio } => {
                self.config.semantic_compression_ratio = *ratio;
            }
            ControlAction::SetPdcpSplitAndMec {
                split_ratio,
                mec_offload_ratio,
                ecn_threshold,
            } => {
                self.config.pdcp_split_ratio = *split_ratio;
                self.config.mec_offload_ratio = *mec_offload_ratio;
                self.config.ecn_mark_threshold = *ecn_threshold;
            }
            ControlAction::SetRrcHysteresis {
                hysteresis_db,
                make_before_break,
            } => {
                self.config.rrc_hysteresis_db = *hysteresis_db;
                self.config.make_before_break_enabled = *make_before_break;
            }
            ControlAction::SetCrossLayerDamping { damping } => {
                self.config.cross_layer_damping = *damping;
            }
            ControlAction::SetDualCastRedundancy { enabled } => {
                self.config.dual_cast_redundancy = *enabled;
            }
            ControlAction::ResolveFault { fault_type, .. } => {
                self.faults
                    .resolve(*fault_type, self.tick, TICK_DURATION_MS);
                if *fault_type == FaultType::UpfTunnelBlackhole {
                    self.stack.restore_primary_upf();
                } else if *fault_type == FaultType::RlcArqWindowStall {
                    self.stack.reset_rlc_window();
                }
            }
            ControlAction::SwitchToStandbyUpf { .. } => {
                self.stack.activate_standby_upf();
            }
            ControlAction::RestorePrimaryUpf { .. } => {
                self.stack.restore_primary_upf();
            }
            ControlAction::FlushAndResetRlc { .. } => {
                self.stack.reset_rlc_window();
            }
            ControlAction::SnapshotConfig { label } => {
                self.snapshots
                    .save(self.config.clone(), self.tick, label.clone());
            }
            ControlAction::RollbackSnapshot => {
                if let Ok(restored) = self.snapshots.rollback() {
                    self.config = restored;
                }
            }
        }
        self.config.clamp_safe_bounds(self.generation);
        self.record_audit(tier, &cmd.agent_id, &cmd.reason, &summary);
    }

    fn run_builtin_tier1_stabilizer(&mut self) {
        let to_resolve: Vec<FaultType> = self
            .faults
            .active_faults()
            .iter()
            .filter(|f| self.tick.saturating_sub(f.injected_at_tick) >= 2)
            .map(|f| f.fault_type)
            .collect();

        for ft in to_resolve {
            let cmd = ActionCommand {
                agent_id: "tier1-rust-builtin-debugger".to_owned(),
                reason: format!("Autonomous causal remediation for {ft}"),
                action: ControlAction::ResolveFault {
                    fault_type: ft,
                    remediation_note: "builtin-stabilizer-verified".to_owned(),
                },
            };
            self.apply_command("Tier-1", &cmd);
        }
    }

    fn record_audit(&mut self, tier: &str, agent_id: &str, reason: &str, action_summary: &str) {
        let seq = self.next_audit_seq;
        self.next_audit_seq += 1;
        let preimage = format!(
            "{seq}|{}|{tier}|{agent_id}|{action_summary}|{reason}|seed={}",
            self.tick, self.seed
        );
        let blake3_digest = blake3::hash(preimage.as_bytes()).to_hex().to_string();

        if self.audit_log.len() >= MAX_AUDIT_RECORDS {
            self.audit_log.pop_front();
        }
        self.audit_log.push_back(ActionAuditRecord {
            seq,
            tick: self.tick,
            tier: tier.to_owned(),
            agent_id: agent_id.to_owned(),
            reason: reason.to_owned(),
            action_summary: action_summary.to_owned(),
            blake3_digest,
        });
    }

    /// Produces a deterministic summary of all ticks run so far.
    #[must_use]
    pub fn summarize(&self) -> RunSummary {
        let n = self.tick.max(1) as f64;
        let mut sorted = self.latency_samples.clone();
        sorted.sort_by(f64::total_cmp);
        let p99_idx = ((sorted.len() as f64) * 0.99)
            .floor()
            .clamp(0.0, sorted.len().saturating_sub(1) as f64) as usize;
        let p99_latency_ms = sorted.get(p99_idx).copied().unwrap_or(0.0);
        let avg_latency_ms = sorted.iter().sum::<f64>() / (sorted.len().max(1) as f64);

        RunSummary {
            generation: self.generation,
            mode: self.mode,
            ticks: self.tick,
            avg_throughput_mbps: self.throughput_sum / n,
            avg_effective_goodput_mbps: self.goodput_sum / n,
            avg_latency_ms,
            p99_latency_ms,
            avg_packet_delivery_ratio: self.pdr_sum / n,
            avg_cross_layer_sync_score: self.sync_sum / n,
            nominal_uptime_pct: ((self.tick - self.outage_ticks) as f64 / n) * 100.0,
            outage_ticks: self.outage_ticks,
            faults_injected: self.faults.faults_injected,
            faults_healed: self.faults.faults_healed,
            tier0_reflex_saves: self.faults.tier0_reflex_saves,
        }
    }
}

/// Runs an identical deterministic fault schedule against Baseline Siloed vs Agentic Cross-Layer AI.
#[must_use]
pub fn run_ab_benchmark(generation: RadioGeneration, ticks: u64, seed: u64) -> BenchmarkComparison {
    let total_ticks = ticks.max(80);
    let mut base = NetworkEngine::new(generation, OperatingMode::BaselineSiloed, seed, false);
    let mut agentic = NetworkEngine::new(generation, OperatingMode::AgenticCrossLayer, seed, true);

    let faults = FaultType::all();
    let interval = (total_ticks / (faults.len() as u64 + 1)).max(8);

    for t in 1..=total_ticks {
        if t % interval == 0 {
            let idx = ((t / interval) as usize).saturating_sub(1);
            if let Some(&ft) = faults.get(idx) {
                base.inject_fault(ft, 1.0);
                agentic.inject_fault(ft, 1.0);
            }
        }
        // In Baseline mode, assume slow manual operator recovery only after 14 ticks!
        if t % interval == 14 {
            base.clear_faults();
        }
        base.step();
        agentic.step();
    }

    let baseline = base.summarize();
    let agentic_sum = agentic.summarize();
    let goodput_speedup_factor =
        agentic_sum.avg_effective_goodput_mbps / baseline.avg_effective_goodput_mbps.max(1.0);
    let latency_reduction_pct = ((baseline.avg_latency_ms - agentic_sum.avg_latency_ms)
        / baseline.avg_latency_ms.max(0.01))
        * 100.0;
    let sync_improvement_pct = ((agentic_sum.avg_cross_layer_sync_score
        - baseline.avg_cross_layer_sync_score)
        / baseline.avg_cross_layer_sync_score.max(0.01))
        * 100.0;
    let uptime_gain_pct_points = agentic_sum.nominal_uptime_pct - baseline.nominal_uptime_pct;

    BenchmarkComparison {
        generation,
        baseline,
        agentic: agentic_sum,
        goodput_speedup_factor,
        latency_reduction_pct,
        sync_improvement_pct,
        uptime_gain_pct_points,
    }
}

fn compute_qoe_mos(
    goodput_mbps: f64,
    latency_ms: f64,
    pdr: f64,
    generation: RadioGeneration,
) -> f64 {
    let target_rate = match generation {
        RadioGeneration::FiveG => 1800.0,
        RadioGeneration::SixG => 18000.0,
    };
    let rate_score = (goodput_mbps / target_rate).clamp(0.0, 1.0);
    let lat_score = (1.0 - (latency_ms / 85.0)).clamp(0.0, 1.0);
    let pdr_score = ((pdr - 0.80) / 0.20).clamp(0.0, 1.0);
    let combined = 0.40 * rate_score + 0.35 * lat_score + 0.25 * pdr_score;
    (1.0 + combined * 4.0).clamp(1.0, 5.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ab_benchmark_shows_agentic_superiority_in_5g_and_6g() {
        for gen in [RadioGeneration::FiveG, RadioGeneration::SixG] {
            let cmp = run_ab_benchmark(gen, 180, 1337);
            assert!(
                cmp.agentic.avg_effective_goodput_mbps > cmp.baseline.avg_effective_goodput_mbps,
                "{gen}: expected agentic goodput > baseline"
            );
            assert!(
                cmp.agentic.avg_latency_ms < cmp.baseline.avg_latency_ms,
                "{gen}: expected agentic latency < baseline"
            );
            assert!(
                cmp.agentic.avg_cross_layer_sync_score > cmp.baseline.avg_cross_layer_sync_score,
                "{gen}: expected agentic cross-layer sync > baseline"
            );
            assert!(
                (cmp.agentic.nominal_uptime_pct - 100.0).abs() < 1e-6,
                "{gen}: expected nominal 100% uptime, got {}",
                cmp.agentic.nominal_uptime_pct
            );
        }
    }
}
