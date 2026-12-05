#![forbid(unsafe_code)]

use fabric_types::{
    ActionCommand, ActiveFault, ControlAction, EngineConfigSnapshot, FabricError, FaultType,
    OperatingMode, RadioGeneration,
};
use std::collections::VecDeque;

/// Bounded history of configuration snapshots for deterministic canary rollback.
#[derive(Debug)]
pub struct SnapshotStore {
    max_snapshots: usize,
    next_id: u64,
    snapshots: VecDeque<EngineConfigSnapshot>,
}

impl SnapshotStore {
    /// Creates a new snapshot store with bounded capacity.
    #[must_use]
    pub fn new(max_snapshots: usize) -> Self {
        Self {
            max_snapshots: max_snapshots.max(2),
            next_id: 2,
            snapshots: VecDeque::with_capacity(max_snapshots.max(2)),
        }
    }

    /// Saves a labeled snapshot of the current configuration.
    pub fn save(
        &mut self,
        mut cfg: EngineConfigSnapshot,
        tick: u64,
        label: impl Into<String>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        cfg.snapshot_id = id;
        cfg.tick = tick;
        cfg.label = label.into();
        if self.snapshots.len() >= self.max_snapshots {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back(cfg);
        id
    }

    /// Pops and returns the most recent snapshot for rollback.
    pub fn rollback(&mut self) -> Result<EngineConfigSnapshot, FabricError> {
        self.snapshots
            .pop_back()
            .ok_or(FabricError::NoSnapshotAvailable)
    }

    /// Number of stored snapshots.
    #[must_use]
    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    /// Whether the snapshot ring is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }
}

/// Manages active runtime faults, injection counts, and MTTR statistics.
#[derive(Debug, Default)]
pub struct FaultRegistry {
    active: Vec<ActiveFault>,
    pub faults_injected: u64,
    pub faults_healed: u64,
    pub tier0_reflex_saves: u64,
    mttr_sum_ms: f64,
}

impl FaultRegistry {
    /// Creates an empty fault registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns slice of currently active faults.
    #[must_use]
    pub fn active_faults(&self) -> &[ActiveFault] {
        &self.active
    }

    /// Injects a fault (or updates severity if already present).
    pub fn inject(&mut self, fault_type: FaultType, tick: u64, severity: f64) {
        let sev = if severity.is_finite() {
            severity.clamp(0.1, 1.5)
        } else {
            1.0
        };
        if let Some(existing) = self.active.iter_mut().find(|f| f.fault_type == fault_type) {
            existing.severity = existing.severity.max(sev);
            return;
        }
        self.faults_injected += 1;
        self.active.push(ActiveFault {
            fault_type,
            injected_at_tick: tick,
            severity: sev,
            layer: fault_type.origin_layer(),
            reflex_mitigated: false,
            description: fault_type.summary().to_owned(),
        });
    }

    /// Marks a specific fault as healed and records its MTTR.
    pub fn resolve(
        &mut self,
        fault_type: FaultType,
        current_tick: u64,
        tick_duration_ms: f64,
    ) -> bool {
        if let Some(pos) = self.active.iter().position(|f| f.fault_type == fault_type) {
            let removed = self.active.remove(pos);
            let elapsed_ticks = current_tick.saturating_sub(removed.injected_at_tick).max(1);
            let mttr_ms = (elapsed_ticks as f64) * tick_duration_ms;
            self.faults_healed += 1;
            self.mttr_sum_ms += mttr_ms;
            true
        } else {
            false
        }
    }

    /// Clears all faults cleanly.
    pub fn clear_all(&mut self) {
        self.active.clear();
    }

    /// Average Mean Time To Recover (MTTR) in milliseconds across healed faults.
    #[must_use]
    pub fn avg_mttr_ms(&self) -> f64 {
        if self.faults_healed == 0 {
            0.0
        } else {
            self.mttr_sum_ms / (self.faults_healed as f64)
        }
    }

    /// Marks a fault as protected by Tier-0 survival reflex without clearing root cause.
    pub fn mark_reflex_mitigated(&mut self, fault_type: FaultType) {
        if let Some(f) = self.active.iter_mut().find(|x| x.fault_type == fault_type) {
            if !f.reflex_mitigated {
                f.reflex_mitigated = true;
                self.tier0_reflex_saves += 1;
            }
        }
    }
}

/// Sub-millisecond Tier-0 Reflex Guard embedded inside the Rust fast path.
///
/// Prevents hard service outages immediately when severe faults strike while Tier-1 Python
/// Multi-Agent Auto-Debugger runs causal RCA and permanent root-cause remediation.
#[derive(Debug, Default)]
pub struct ReflexGuard;

impl ReflexGuard {
    /// Evaluates active faults and emits immediate survival commands in Agentic mode.
    pub fn evaluate(
        &self,
        mode: OperatingMode,
        generation: RadioGeneration,
        config: &EngineConfigSnapshot,
        registry: &mut FaultRegistry,
    ) -> Vec<ActionCommand> {
        if !matches!(mode, OperatingMode::AgenticCrossLayer) {
            return Vec::new();
        }

        let mut cmds = Vec::new();
        let active_snapshot: Vec<ActiveFault> = registry.active_faults().to_vec();

        for fault in active_snapshot {
            if fault.reflex_mitigated {
                continue;
            }
            match fault.fault_type {
                FaultType::UpfTunnelBlackhole => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Hitless failover to standby UPF on primary N3 tunnel blackhole"
                            .to_owned(),
                        action: ControlAction::SwitchToStandbyUpf {
                            reason: "tier0_blackhole_guard".to_owned(),
                        },
                    });
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Enable Make-Before-Break dual-cast protection".to_owned(),
                        action: ControlAction::SetDualCastRedundancy { enabled: true },
                    });
                }
                FaultType::SubThzBeamBlockage => {
                    let boost_db = match generation {
                        RadioGeneration::FiveG => 4.5,
                        RadioGeneration::SixG => 10.5,
                    };
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Emergency RIS beam reroute + conservative MCS survival clamp"
                            .to_owned(),
                        action: ControlAction::SetRisSteering { gain_db: boost_db },
                    });
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Engage dual-cast redundancy during blockage recovery".to_owned(),
                        action: ControlAction::SetDualCastRedundancy { enabled: true },
                    });
                }
                FaultType::PrbContentionStorm => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Enforce 42% URLLC/6QI PRB reservation shield against storm"
                            .to_owned(),
                        action: ControlAction::SetUrllcPrbReserve { ratio: 0.42 },
                    });
                }
                FaultType::RlcArqWindowStall => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Emergency RLC ARQ sliding window resynchronization".to_owned(),
                        action: ControlAction::FlushAndResetRlc {
                            reason: "tier0_rlc_stall_breaker".to_owned(),
                        },
                    });
                }
                FaultType::PdcpBufferbloatOverflow => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Engage PDCP split-bearer + aggressive ECN pacing clamp".to_owned(),
                        action: ControlAction::SetPdcpSplitAndMec {
                            split_ratio: 0.72,
                            mec_offload_ratio: config.mec_offload_ratio.max(0.60),
                            ecn_threshold: 0.35,
                        },
                    });
                }
                FaultType::RrcHandoverPingPong => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Snap RRC hysteresis >= 5.0 dB and force Make-Before-Break"
                            .to_owned(),
                        action: ControlAction::SetRrcHysteresis {
                            hysteresis_db: 5.0,
                            make_before_break: true,
                        },
                    });
                }
                FaultType::MecBackhaulCongestion => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Divert 75% eligible flows to local MEC edge cache".to_owned(),
                        action: ControlAction::SetPdcpSplitAndMec {
                            split_ratio: config.pdcp_split_ratio.max(0.55),
                            mec_offload_ratio: 0.75,
                            ecn_threshold: 0.45,
                        },
                    });
                }
                FaultType::CrossLayerFeedbackOscillation => {
                    cmds.push(ActionCommand {
                        agent_id: "tier0-rust-reflex".to_owned(),
                        reason: "Apply cross-layer damping 0.92 to quench feedback hunting"
                            .to_owned(),
                        action: ControlAction::SetCrossLayerDamping { damping: 0.92 },
                    });
                }
            }
            registry.mark_reflex_mitigated(fault.fault_type);
        }

        cmds
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_save_and_rollback_preserves_state() {
        let mut store = SnapshotStore::new(4);
        let mut cfg = EngineConfigSnapshot::agentic_default(RadioGeneration::SixG);
        cfg.mcs_offset = 2;
        store.save(cfg.clone(), 10, "good-state");

        let restored = store.rollback().expect("snapshot should exist");
        assert_eq!(restored.mcs_offset, 2);
        assert_eq!(restored.label, "good-state");
        assert!(store.rollback().is_err());
    }

    #[test]
    fn tier0_reflex_guard_emits_standby_failover_on_blackhole() {
        let mut reg = FaultRegistry::new();
        reg.inject(FaultType::UpfTunnelBlackhole, 5, 1.0);
        let cfg = EngineConfigSnapshot::agentic_default(RadioGeneration::FiveG);
        let guard = ReflexGuard;

        let cmds = guard.evaluate(
            OperatingMode::AgenticCrossLayer,
            RadioGeneration::FiveG,
            &cfg,
            &mut reg,
        );
        assert!(!cmds.is_empty());
        assert_eq!(reg.tier0_reflex_saves, 1);
        assert!(reg.active_faults()[0].reflex_mitigated);
    }
}
