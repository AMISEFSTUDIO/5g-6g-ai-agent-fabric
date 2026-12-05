"""Typed telemetry, action, diagnosis, and forensic incident models mirroring Rust schemas.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any


@dataclass(slots=True)
class ActiveFault:
    fault_type: str
    injected_at_tick: int
    severity: float
    layer: str
    reflex_mitigated: bool
    description: str

    @classmethod
    def from_dict(cls, raw: dict[str, Any]) -> ActiveFault:
        return cls(
            fault_type=str(raw["fault_type"]),
            injected_at_tick=int(raw["injected_at_tick"]),
            severity=float(raw["severity"]),
            layer=str(raw["layer"]),
            reflex_mitigated=bool(raw["reflex_mitigated"]),
            description=str(raw.get("description", "")),
        )


@dataclass(slots=True)
class LayerTelemetry:
    phy_sinr_db: float
    phy_bler: float
    phy_spectral_efficiency_bps_hz: float
    phy_ris_gain_db: float
    mac_mcs_index: int
    mac_prb_utilization: float
    mac_urllc_prb_share: float
    mac_harq_retx_rate: float
    rlc_window_utilization: float
    rlc_stall_cycles: int
    pdcp_queue_depth_pkts: float
    pdcp_split_active: bool
    rrc_handover_rate: float
    rrc_ping_pong_events: int
    mec_offload_ratio: float
    mec_backhaul_load: float
    upf_primary_healthy: bool
    upf_standby_active: bool
    upf_tunnel_drop_rate: float
    cross_layer_sync_score: float
    cross_layer_coupling_latency_ms: float

    @classmethod
    def from_dict(cls, raw: dict[str, Any]) -> LayerTelemetry:
        return cls(
            phy_sinr_db=float(raw["phy_sinr_db"]),
            phy_bler=float(raw["phy_bler"]),
            phy_spectral_efficiency_bps_hz=float(raw["phy_spectral_efficiency_bps_hz"]),
            phy_ris_gain_db=float(raw["phy_ris_gain_db"]),
            mac_mcs_index=int(raw["mac_mcs_index"]),
            mac_prb_utilization=float(raw["mac_prb_utilization"]),
            mac_urllc_prb_share=float(raw["mac_urllc_prb_share"]),
            mac_harq_retx_rate=float(raw["mac_harq_retx_rate"]),
            rlc_window_utilization=float(raw["rlc_window_utilization"]),
            rlc_stall_cycles=int(raw["rlc_stall_cycles"]),
            pdcp_queue_depth_pkts=float(raw["pdcp_queue_depth_pkts"]),
            pdcp_split_active=bool(raw["pdcp_split_active"]),
            rrc_handover_rate=float(raw["rrc_handover_rate"]),
            rrc_ping_pong_events=int(raw["rrc_ping_pong_events"]),
            mec_offload_ratio=float(raw["mec_offload_ratio"]),
            mec_backhaul_load=float(raw["mec_backhaul_load"]),
            upf_primary_healthy=bool(raw["upf_primary_healthy"]),
            upf_standby_active=bool(raw["upf_standby_active"]),
            upf_tunnel_drop_rate=float(raw["upf_tunnel_drop_rate"]),
            cross_layer_sync_score=float(raw["cross_layer_sync_score"]),
            cross_layer_coupling_latency_ms=float(raw["cross_layer_coupling_latency_ms"]),
        )


@dataclass(slots=True)
class NetworkKPIs:
    throughput_mbps: float
    effective_goodput_mbps: float
    e2e_latency_ms: float
    jitter_ms: float
    packet_delivery_ratio: float
    qoe_mos: float
    nominal_uptime_pct: float
    total_ticks: int
    outage_ticks: int
    avg_mttr_ms: float

    @classmethod
    def from_dict(cls, raw: dict[str, Any]) -> NetworkKPIs:
        return cls(
            throughput_mbps=float(raw["throughput_mbps"]),
            effective_goodput_mbps=float(raw["effective_goodput_mbps"]),
            e2e_latency_ms=float(raw["e2e_latency_ms"]),
            jitter_ms=float(raw["jitter_ms"]),
            packet_delivery_ratio=float(raw["packet_delivery_ratio"]),
            qoe_mos=float(raw["qoe_mos"]),
            nominal_uptime_pct=float(raw["nominal_uptime_pct"]),
            total_ticks=int(raw["total_ticks"]),
            outage_ticks=int(raw["outage_ticks"]),
            avg_mttr_ms=float(raw["avg_mttr_ms"]),
        )


@dataclass(slots=True)
class EngineConfigSnapshot:
    snapshot_id: int
    tick: int
    label: str
    mcs_offset: int
    ris_steering_gain_db: float
    urllc_prb_reserve_ratio: float
    semantic_compression_ratio: float
    pdcp_split_ratio: float
    mec_offload_ratio: float
    ecn_mark_threshold: float
    rrc_hysteresis_db: float
    make_before_break_enabled: bool
    cross_layer_damping: float
    dual_cast_redundancy: bool
    harq_max_retx: int

    @classmethod
    def from_dict(cls, raw: dict[str, Any]) -> EngineConfigSnapshot:
        return cls(
            snapshot_id=int(raw["snapshot_id"]),
            tick=int(raw["tick"]),
            label=str(raw["label"]),
            mcs_offset=int(raw["mcs_offset"]),
            ris_steering_gain_db=float(raw["ris_steering_gain_db"]),
            urllc_prb_reserve_ratio=float(raw["urllc_prb_reserve_ratio"]),
            semantic_compression_ratio=float(raw["semantic_compression_ratio"]),
            pdcp_split_ratio=float(raw["pdcp_split_ratio"]),
            mec_offload_ratio=float(raw["mec_offload_ratio"]),
            ecn_mark_threshold=float(raw["ecn_mark_threshold"]),
            rrc_hysteresis_db=float(raw["rrc_hysteresis_db"]),
            make_before_break_enabled=bool(raw["make_before_break_enabled"]),
            cross_layer_damping=float(raw["cross_layer_damping"]),
            dual_cast_redundancy=bool(raw["dual_cast_redundancy"]),
            harq_max_retx=int(raw["harq_max_retx"]),
        )


@dataclass(slots=True)
class CrossLayerTelemetry:
    tick: int
    timestamp_ms: int
    generation: str
    mode: str
    layers: LayerTelemetry
    kpis: NetworkKPIs
    config: EngineConfigSnapshot
    active_faults: list[ActiveFault]
    outage_this_tick: bool
    tier0_reflex_triggered: bool

    @classmethod
    def from_dict(cls, raw: dict[str, Any]) -> CrossLayerTelemetry:
        return cls(
            tick=int(raw["tick"]),
            timestamp_ms=int(raw["timestamp_ms"]),
            generation=str(raw["generation"]),
            mode=str(raw["mode"]),
            layers=LayerTelemetry.from_dict(raw["layers"]),
            kpis=NetworkKPIs.from_dict(raw["kpis"]),
            config=EngineConfigSnapshot.from_dict(raw["config"]),
            active_faults=[ActiveFault.from_dict(f) for f in raw.get("active_faults", [])],
            outage_this_tick=bool(raw.get("outage_this_tick", False)),
            tier0_reflex_triggered=bool(raw.get("tier0_reflex_triggered", False)),
        )


@dataclass(slots=True)
class ActionCommand:
    agent_id: str
    reason: str
    action: dict[str, Any]

    def to_dict(self) -> dict[str, Any]:
        return {
            "agent_id": self.agent_id,
            "reason": self.reason,
            "action": self.action,
        }


@dataclass(slots=True)
class AgentProposal:
    agent_id: str
    priority: int
    domain_key: str
    command: ActionCommand


@dataclass(slots=True)
class AgentMessage:
    tick: int
    topic: str
    sender: str
    payload: dict[str, Any]


@dataclass(slots=True)
class RootCauseDiagnosis:
    fault_type: str
    origin_layer: str
    confidence: float
    blast_radius: list[str]
    evidence: list[str]


@dataclass(slots=True)
class IncidentReport:
    incident_id: int
    fault_type: str
    origin_layer: str
    detected_tick: int
    resolved_tick: int | None
    mttr_ticks: int
    confidence: float
    canary_passed: bool
    rolled_back: bool
    remediation_actions: list[str]
    blast_radius: list[str]
    before_latency_ms: float
    after_latency_ms: float
    evidence: list[str] = field(default_factory=list)


def act_set_mcs_offset(offset: int) -> dict[str, Any]:
    return {"kind": "set_mcs_offset", "offset": int(offset)}


def act_set_ris_steering(gain_db: float) -> dict[str, Any]:
    return {"kind": "set_ris_steering", "gain_db": float(gain_db)}


def act_set_urllc_prb_reserve(ratio: float) -> dict[str, Any]:
    return {"kind": "set_urllc_prb_reserve", "ratio": float(ratio)}


def act_set_semantic_compression(ratio: float) -> dict[str, Any]:
    return {"kind": "set_semantic_compression", "ratio": float(ratio)}


def act_set_pdcp_split_and_mec(
    split_ratio: float, mec_offload_ratio: float, ecn_threshold: float
) -> dict[str, Any]:
    return {
        "kind": "set_pdcp_split_and_mec",
        "split_ratio": float(split_ratio),
        "mec_offload_ratio": float(mec_offload_ratio),
        "ecn_threshold": float(ecn_threshold),
    }


def act_set_rrc_hysteresis(hysteresis_db: float, make_before_break: bool) -> dict[str, Any]:
    return {
        "kind": "set_rrc_hysteresis",
        "hysteresis_db": float(hysteresis_db),
        "make_before_break": bool(make_before_break),
    }


def act_set_cross_layer_damping(damping: float) -> dict[str, Any]:
    return {"kind": "set_cross_layer_damping", "damping": float(damping)}


def act_set_dual_cast_redundancy(enabled: bool) -> dict[str, Any]:
    return {"kind": "set_dual_cast_redundancy", "enabled": bool(enabled)}


def act_resolve_fault(fault_type: str, remediation_note: str) -> dict[str, Any]:
    return {
        "kind": "resolve_fault",
        "fault_type": fault_type,
        "remediation_note": remediation_note,
    }


def act_restore_primary_upf(reason: str) -> dict[str, Any]:
    return {"kind": "restore_primary_upf", "reason": reason}


def act_flush_reset_rlc(reason: str) -> dict[str, Any]:
    return {"kind": "flush_and_reset_rlc", "reason": reason}


def act_snapshot_config(label: str) -> dict[str, Any]:
    return {"kind": "snapshot_config", "label": label}


def act_rollback_snapshot() -> dict[str, Any]:
    return {"kind": "rollback_snapshot"}
