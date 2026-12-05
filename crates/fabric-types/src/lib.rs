#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Cellular radio generation simulated and controlled by the fabric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RadioGeneration {
    /// 5G New Radio (FR1 3.5 GHz / FR2 28 GHz mmWave, 200 MHz bandwidth, 256-QAM, Massive MIMO).
    FiveG,
    /// 6G Sub-THz (140 GHz, 1200 MHz bandwidth, 1024-QAM, Cell-Free MIMO + RIS + Semantic Plane).
    SixG,
}

impl fmt::Display for RadioGeneration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FiveG => write!(f, "5G-NR"),
            Self::SixG => write!(f, "6G-SubTHz"),
        }
    }
}

/// Control-plane operating mode of the network engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingMode {
    /// Traditional layered network without cross-layer bus, Tier-0 reflex guard, or AI agents.
    BaselineSiloed,
    /// Full AI-native cross-layer bus + Tier-0 Rust ReflexGuard + Tier-1 Python Multi-Agent swarm.
    AgenticCrossLayer,
}

impl fmt::Display for OperatingMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BaselineSiloed => write!(f, "Baseline-Siloed"),
            Self::AgenticCrossLayer => write!(f, "Agentic-CrossLayer"),
        }
    }
}

/// Protocol stack and core domains bridged by the Cross-Layer Semantic Bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolLayer {
    Phy,
    Mac,
    Rlc,
    Pdcp,
    Rrc,
    TransportMec,
    CoreUpf,
    AppQoe,
}

impl fmt::Display for ProtocolLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Phy => write!(f, "L1-PHY"),
            Self::Mac => write!(f, "L2-MAC"),
            Self::Rlc => write!(f, "L2-RLC"),
            Self::Pdcp => write!(f, "L2-PDCP"),
            Self::Rrc => write!(f, "L3-RRC"),
            Self::TransportMec => write!(f, "Transport-MEC"),
            Self::CoreUpf => write!(f, "Core-UPF"),
            Self::AppQoe => write!(f, "App-QoE"),
        }
    }
}

/// Realistic runtime faults injectable across 5G/6G radio, transport, and core layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaultType {
    /// Severe 18 dB Sub-THz / mmWave obstruction or rain fade on L1 PHY.
    SubThzBeamBlockage,
    /// Heavy signaling/traffic storm saturating MAC PRBs and starving URLLC slices.
    PrbContentionStorm,
    /// Corrupted ARQ sliding-window state freezing RLC ACK progress.
    RlcArqWindowStall,
    /// Unpaced burst filling PDCP buffers causing severe latency & tail drops.
    PdcpBufferbloatOverflow,
    /// Collapsed handover hysteresis causing repeated RRC ping-pong disconnects.
    RrcHandoverPingPong,
    /// Backhaul bottleneck degrading edge/core forwarding capacity.
    MecBackhaulCongestion,
    /// Silent blackhole outage on primary N3/GTP-U UPF tunnel.
    UpfTunnelBlackhole,
    /// Destructive cross-layer oscillation between PHY MCS/power and MAC rate loops.
    CrossLayerFeedbackOscillation,
}

impl FaultType {
    /// Returns every supported fault variant in deterministic order.
    #[must_use]
    pub const fn all() -> [Self; 8] {
        [
            Self::SubThzBeamBlockage,
            Self::PrbContentionStorm,
            Self::RlcArqWindowStall,
            Self::PdcpBufferbloatOverflow,
            Self::RrcHandoverPingPong,
            Self::MecBackhaulCongestion,
            Self::UpfTunnelBlackhole,
            Self::CrossLayerFeedbackOscillation,
        ]
    }

    /// Primary protocol layer where this fault originates.
    #[must_use]
    pub const fn origin_layer(self) -> ProtocolLayer {
        match self {
            Self::SubThzBeamBlockage => ProtocolLayer::Phy,
            Self::PrbContentionStorm => ProtocolLayer::Mac,
            Self::RlcArqWindowStall => ProtocolLayer::Rlc,
            Self::PdcpBufferbloatOverflow => ProtocolLayer::Pdcp,
            Self::RrcHandoverPingPong => ProtocolLayer::Rrc,
            Self::MecBackhaulCongestion => ProtocolLayer::TransportMec,
            Self::UpfTunnelBlackhole => ProtocolLayer::CoreUpf,
            Self::CrossLayerFeedbackOscillation => ProtocolLayer::Mac,
        }
    }

    /// Human-readable diagnostic summary of the fault.
    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::SubThzBeamBlockage => {
                "Sub-THz/mmWave beam blockage & severe rain/obstacle attenuation"
            }
            Self::PrbContentionStorm => {
                "PRB contention storm starving low-latency URLLC/6QI slices"
            }
            Self::RlcArqWindowStall => "RLC AM ARQ sliding-window deadlock stalling transmissions",
            Self::PdcpBufferbloatOverflow => {
                "PDCP queue bufferbloat overflow inducing latency spikes and tail drop"
            }
            Self::RrcHandoverPingPong => {
                "RRC handover hysteresis collapse causing rapid ping-pong interruptions"
            }
            Self::MecBackhaulCongestion => {
                "Transport/MEC backhaul saturation bottlenecking core offload"
            }
            Self::UpfTunnelBlackhole => "Primary GTP-U/N3 UPF tunnel silent packet blackhole",
            Self::CrossLayerFeedbackOscillation => {
                "Cross-layer closed-loop control gain oscillation across PHY/MAC/PDCP"
            }
        }
    }
}

impl fmt::Display for FaultType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SubThzBeamBlockage => "sub_thz_beam_blockage",
            Self::PrbContentionStorm => "prb_contention_storm",
            Self::RlcArqWindowStall => "rlc_arq_window_stall",
            Self::PdcpBufferbloatOverflow => "pdcp_bufferbloat_overflow",
            Self::RrcHandoverPingPong => "rrc_handover_ping_pong",
            Self::MecBackhaulCongestion => "mec_backhaul_congestion",
            Self::UpfTunnelBlackhole => "upf_tunnel_blackhole",
            Self::CrossLayerFeedbackOscillation => "cross_layer_feedback_oscillation",
        };
        write!(f, "{s}")
    }
}

/// Active runtime fault tracked by the network engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveFault {
    pub fault_type: FaultType,
    pub injected_at_tick: u64,
    pub severity: f64,
    pub layer: ProtocolLayer,
    pub reflex_mitigated: bool,
    pub description: String,
}

/// Tunable runtime parameters across all protocol layers; snapshotted atomically before risky patches.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfigSnapshot {
    pub snapshot_id: u64,
    pub tick: u64,
    pub label: String,
    pub mcs_offset: i8,
    pub ris_steering_gain_db: f64,
    pub urllc_prb_reserve_ratio: f64,
    pub semantic_compression_ratio: f64,
    pub pdcp_split_ratio: f64,
    pub mec_offload_ratio: f64,
    pub ecn_mark_threshold: f64,
    pub rrc_hysteresis_db: f64,
    pub make_before_break_enabled: bool,
    pub cross_layer_damping: f64,
    pub dual_cast_redundancy: bool,
    pub harq_max_retx: u8,
}

impl EngineConfigSnapshot {
    /// Conservative baseline configuration representing traditional siloed cellular defaults.
    #[must_use]
    pub fn baseline_default(generation: RadioGeneration) -> Self {
        let (ris_gain, semantic_ratio) = match generation {
            RadioGeneration::FiveG => (0.0, 1.0),
            RadioGeneration::SixG => (1.5, 1.0),
        };
        Self {
            snapshot_id: 0,
            tick: 0,
            label: "baseline-siloed".to_owned(),
            mcs_offset: -3,
            ris_steering_gain_db: ris_gain,
            urllc_prb_reserve_ratio: 0.15,
            semantic_compression_ratio: semantic_ratio,
            pdcp_split_ratio: 0.0,
            mec_offload_ratio: 0.10,
            ecn_mark_threshold: 0.92,
            rrc_hysteresis_db: 1.5,
            make_before_break_enabled: false,
            cross_layer_damping: 0.0,
            dual_cast_redundancy: false,
            harq_max_retx: 4,
        }
    }

    /// Initial AI-optimized configuration for agentic cross-layer operation.
    #[must_use]
    pub fn agentic_default(generation: RadioGeneration) -> Self {
        let (ris_gain, semantic_ratio) = match generation {
            RadioGeneration::FiveG => (2.0, 1.12),
            RadioGeneration::SixG => (6.5, 1.28),
        };
        Self {
            snapshot_id: 1,
            tick: 0,
            label: "agentic-initial".to_owned(),
            mcs_offset: 1,
            ris_steering_gain_db: ris_gain,
            urllc_prb_reserve_ratio: 0.30,
            semantic_compression_ratio: semantic_ratio,
            pdcp_split_ratio: 0.35,
            mec_offload_ratio: 0.45,
            ecn_mark_threshold: 0.55,
            rrc_hysteresis_db: 4.0,
            make_before_break_enabled: true,
            cross_layer_damping: 0.78,
            dual_cast_redundancy: true,
            harq_max_retx: 6,
        }
    }

    /// Clamps every field within hard telecom physical & stability guardrails.
    pub fn clamp_safe_bounds(&mut self, generation: RadioGeneration) {
        self.mcs_offset = self.mcs_offset.clamp(-6, 4);
        let max_ris = match generation {
            RadioGeneration::FiveG => 4.5,
            RadioGeneration::SixG => 11.0,
        };
        self.ris_steering_gain_db = sanitize_f64(self.ris_steering_gain_db, 0.0, max_ris, 0.0);
        self.urllc_prb_reserve_ratio = sanitize_f64(self.urllc_prb_reserve_ratio, 0.10, 0.65, 0.25);
        let max_sem = match generation {
            RadioGeneration::FiveG => 1.25,
            RadioGeneration::SixG => 1.65,
        };
        self.semantic_compression_ratio =
            sanitize_f64(self.semantic_compression_ratio, 1.0, max_sem, 1.0);
        self.pdcp_split_ratio = sanitize_f64(self.pdcp_split_ratio, 0.0, 0.85, 0.25);
        self.mec_offload_ratio = sanitize_f64(self.mec_offload_ratio, 0.05, 0.85, 0.35);
        self.ecn_mark_threshold = sanitize_f64(self.ecn_mark_threshold, 0.25, 0.95, 0.55);
        self.rrc_hysteresis_db = sanitize_f64(self.rrc_hysteresis_db, 0.5, 8.0, 4.0);
        self.cross_layer_damping = sanitize_f64(self.cross_layer_damping, 0.0, 0.98, 0.75);
        self.harq_max_retx = self.harq_max_retx.clamp(2, 8);
    }
}

fn sanitize_f64(v: f64, min: f64, max: f64, fallback: f64) -> f64 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        fallback
    }
}

/// Real-time signal exchanged across protocol layers on the Cross-Layer Semantic Bus.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossLayerMessage {
    pub id: u64,
    pub tick: u64,
    pub source: ProtocolLayer,
    pub target: ProtocolLayer,
    pub signal_name: String,
    pub urgency: f64,
    pub payload_value: f64,
}

/// Typed control-plane action issued by Tier-0 Rust ReflexGuard or Tier-1 Python AI Agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ControlAction {
    SetMcsOffset {
        offset: i8,
    },
    SetRisSteering {
        gain_db: f64,
    },
    SetUrllcPrbReserve {
        ratio: f64,
    },
    SetSemanticCompression {
        ratio: f64,
    },
    SetPdcpSplitAndMec {
        split_ratio: f64,
        mec_offload_ratio: f64,
        ecn_threshold: f64,
    },
    SetRrcHysteresis {
        hysteresis_db: f64,
        make_before_break: bool,
    },
    SetCrossLayerDamping {
        damping: f64,
    },
    SetDualCastRedundancy {
        enabled: bool,
    },
    ResolveFault {
        fault_type: FaultType,
        remediation_note: String,
    },
    SwitchToStandbyUpf {
        reason: String,
    },
    RestorePrimaryUpf {
        reason: String,
    },
    FlushAndResetRlc {
        reason: String,
    },
    SnapshotConfig {
        label: String,
    },
    RollbackSnapshot,
}

impl ControlAction {
    /// Concise summary string used in audit logs and dashboards.
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            Self::SetMcsOffset { offset } => format!("set_mcs_offset({offset:+})"),
            Self::SetRisSteering { gain_db } => format!("set_ris_steering({gain_db:.2} dB)"),
            Self::SetUrllcPrbReserve { ratio } => {
                format!("set_urllc_prb_reserve({:.1}%)", ratio * 100.0)
            }
            Self::SetSemanticCompression { ratio } => {
                format!("set_semantic_compression({ratio:.2}x)")
            }
            Self::SetPdcpSplitAndMec {
                split_ratio,
                mec_offload_ratio,
                ecn_threshold,
            } => format!(
                "set_pdcp_mec(split={:.2}, mec={:.2}, ecn={:.2})",
                split_ratio, mec_offload_ratio, ecn_threshold
            ),
            Self::SetRrcHysteresis {
                hysteresis_db,
                make_before_break,
            } => format!("set_rrc_hyst({hysteresis_db:.1} dB, mbb={make_before_break})"),
            Self::SetCrossLayerDamping { damping } => {
                format!("set_cross_layer_damping({damping:.2})")
            }
            Self::SetDualCastRedundancy { enabled } => {
                format!("set_dual_cast_redundancy({enabled})")
            }
            Self::ResolveFault {
                fault_type,
                remediation_note,
            } => format!("resolve_fault({fault_type}: {remediation_note})"),
            Self::SwitchToStandbyUpf { reason } => format!("switch_standby_upf({reason})"),
            Self::RestorePrimaryUpf { reason } => format!("restore_primary_upf({reason})"),
            Self::FlushAndResetRlc { reason } => format!("flush_reset_rlc({reason})"),
            Self::SnapshotConfig { label } => format!("snapshot_config({label})"),
            Self::RollbackSnapshot => "rollback_snapshot()".to_owned(),
        }
    }
}

/// Envelope carrying an agent or operator action command.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionCommand {
    pub agent_id: String,
    pub reason: String,
    pub action: ControlAction,
}

/// Batch of commands submitted by the Python Multi-Agent Supervisor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionBatch {
    pub commands: Vec<ActionCommand>,
}

/// Immutable BLAKE3-hashed audit entry for every control action executed in Rust.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionAuditRecord {
    pub seq: u64,
    pub tick: u64,
    pub tier: String,
    pub agent_id: String,
    pub reason: String,
    pub action_summary: String,
    pub blake3_digest: String,
}

/// Per-layer radio, transport, core, and coupling metrics emitted every tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerTelemetry {
    pub phy_sinr_db: f64,
    pub phy_bler: f64,
    pub phy_spectral_efficiency_bps_hz: f64,
    pub phy_ris_gain_db: f64,
    pub mac_mcs_index: u8,
    pub mac_prb_utilization: f64,
    pub mac_urllc_prb_share: f64,
    pub mac_harq_retx_rate: f64,
    pub rlc_window_utilization: f64,
    pub rlc_stall_cycles: u32,
    pub pdcp_queue_depth_pkts: f64,
    pub pdcp_split_active: bool,
    pub rrc_handover_rate: f64,
    pub rrc_ping_pong_events: u32,
    pub mec_offload_ratio: f64,
    pub mec_backhaul_load: f64,
    pub upf_primary_healthy: bool,
    pub upf_standby_active: bool,
    pub upf_tunnel_drop_rate: f64,
    pub cross_layer_sync_score: f64,
    pub cross_layer_coupling_latency_ms: f64,
}

/// End-to-end service KPIs computed each tick and aggregated over the run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkKPIs {
    pub throughput_mbps: f64,
    pub effective_goodput_mbps: f64,
    pub e2e_latency_ms: f64,
    pub jitter_ms: f64,
    pub packet_delivery_ratio: f64,
    pub qoe_mos: f64,
    pub nominal_uptime_pct: f64,
    pub total_ticks: u64,
    pub outage_ticks: u64,
    pub avg_mttr_ms: f64,
}

/// Complete telemetry frame streamed from Rust to Python AI agents and Web NOC UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossLayerTelemetry {
    pub tick: u64,
    pub timestamp_ms: u64,
    pub generation: RadioGeneration,
    pub mode: OperatingMode,
    pub layers: LayerTelemetry,
    pub kpis: NetworkKPIs,
    pub config: EngineConfigSnapshot,
    pub active_faults: Vec<ActiveFault>,
    pub recent_cross_layer_msgs: Vec<CrossLayerMessage>,
    pub recent_actions: Vec<ActionAuditRecord>,
    pub outage_this_tick: bool,
    pub tier0_reflex_triggered: bool,
}

/// Summary statistics from an A/B benchmark run comparing Baseline vs Agentic Cross-Layer AI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub generation: RadioGeneration,
    pub mode: OperatingMode,
    pub ticks: u64,
    pub avg_throughput_mbps: f64,
    pub avg_effective_goodput_mbps: f64,
    pub avg_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub avg_packet_delivery_ratio: f64,
    pub avg_cross_layer_sync_score: f64,
    pub nominal_uptime_pct: f64,
    pub outage_ticks: u64,
    pub faults_injected: u64,
    pub faults_healed: u64,
    pub tier0_reflex_saves: u64,
}

/// Side-by-side comparison metrics between traditional siloed network and Agentic AI fabric.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub generation: RadioGeneration,
    pub baseline: RunSummary,
    pub agentic: RunSummary,
    pub goodput_speedup_factor: f64,
    pub latency_reduction_pct: f64,
    pub sync_improvement_pct: f64,
    pub uptime_gain_pct_points: f64,
}

/// Domain errors returned by the fabric crates without panicking.
#[derive(Debug, Error)]
pub enum FabricError {
    #[error("invalid control parameter: {0}")]
    InvalidParameter(String),
    #[error("no configuration snapshot available for rollback")]
    NoSnapshotAvailable,
    #[error("bridge I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
