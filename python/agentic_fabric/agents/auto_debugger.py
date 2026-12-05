"""AutoDebuggerAgent: Live Anomaly Detection, Causal Graph RCA, Remediation & Canary Rollback.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

from collections import deque
from dataclasses import dataclass

import numpy as np

from ..bus import AgentMessageBus
from ..causal_graph import CrossLayerCausalGraph
from ..models import (
    ActionCommand,
    AgentMessage,
    AgentProposal,
    CrossLayerTelemetry,
    IncidentReport,
    RootCauseDiagnosis,
    act_flush_reset_rlc,
    act_resolve_fault,
    act_restore_primary_upf,
    act_rollback_snapshot,
    act_set_cross_layer_damping,
    act_set_pdcp_split_and_mec,
    act_set_ris_steering,
    act_set_rrc_hysteresis,
    act_set_urllc_prb_reserve,
    act_snapshot_config,
)


@dataclass(slots=True)
class _PendingCanary:
    incident_id: int
    diagnosis: RootCauseDiagnosis
    detected_tick: int
    patched_tick: int
    before_latency_ms: float
    remediation_actions: list[str]
    ticks_remaining: int


class AutoDebuggerAgent:
    """Autonomous live debugger diagnosing cross-layer faults and verifying patches via canary."""

    AGENT_ID = "auto-debugger"

    def __init__(
        self,
        bus: AgentMessageBus,
        causal_graph: CrossLayerCausalGraph,
        canary_window_ticks: int = 3,
    ) -> None:
        self.bus = bus
        self.causal_graph = causal_graph
        self.canary_window_ticks = max(2, canary_window_ticks)
        self._sinr_hist: deque[float] = deque(maxlen=24)
        self._queue_hist: deque[float] = deque(maxlen=24)
        self._pending_canaries: list[_PendingCanary] = []
        self._in_flight_faults: set[str] = set()
        self.incident_reports: list[IncidentReport] = []
        self._next_incident_id = 1

    def _compute_modified_z_scores(self, telemetry: CrossLayerTelemetry) -> dict[str, float]:
        l = telemetry.layers
        z_scores: dict[str, float] = {}

        if len(self._sinr_hist) >= 6:
            arr = np.asarray(self._sinr_hist, dtype=np.float64)
            med = float(np.median(arr))
            mad = float(np.median(np.abs(arr - med))) + 0.25
            z_scores["sinr_drop"] = max(0.0, 0.6745 * (med - l.phy_sinr_db) / mad)
            z_scores["sinr_osc_std"] = float(np.std(arr[-6:]))

        if len(self._queue_hist) >= 6:
            q_arr = np.asarray(self._queue_hist, dtype=np.float64)
            q_med = float(np.median(q_arr))
            q_mad = float(np.median(np.abs(q_arr - q_med))) + 2.0
            z_scores["pdcp_queue"] = max(0.0, 0.6745 * (l.pdcp_queue_depth_pkts - q_med) / q_mad)

        self._sinr_hist.append(l.phy_sinr_db)
        self._queue_hist.append(l.pdcp_queue_depth_pkts)
        return z_scores

    def _build_remediation(
        self, diagnosis: RootCauseDiagnosis, telemetry: CrossLayerTelemetry
    ) -> list[AgentProposal]:
        ft = diagnosis.fault_type
        proposals: list[AgentProposal] = []

        # 1. Always take an atomic Rust snapshot prior to applying runtime repair
        proposals.append(
            AgentProposal(
                agent_id=self.AGENT_ID,
                priority=88,
                domain_key=f"snapshot_{ft}",
                command=ActionCommand(
                    agent_id=self.AGENT_ID,
                    reason=f"Canary pre-patch snapshot before healing {ft}",
                    action=act_snapshot_config(f"pre-heal-{ft}"),
                ),
            )
        )

        # 2. Layer-specific corrective patch
        if ft == "sub_thz_beam_blockage":
            gain = 10.5 if telemetry.generation == "six_g" else 4.2
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="phy_ris",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: reroute Sub-THz beam via RIS phase array",
                        action=act_set_ris_steering(gain),
                    ),
                )
            )
        elif ft == "prb_contention_storm":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="mac_prb",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: enforce URLLC slice PRB shield (45%)",
                        action=act_set_urllc_prb_reserve(0.45),
                    ),
                )
            )
        elif ft == "rlc_arq_window_stall":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="rlc_reset",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: flush & resync deadlocked RLC ARQ window",
                        action=act_flush_reset_rlc("causal-rca-rlc-stall"),
                    ),
                )
            )
        elif ft == "pdcp_bufferbloat_overflow":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="pdcp_mec",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: engage PDCP split-bearer & ECN drain clamp",
                        action=act_set_pdcp_split_and_mec(0.75, 0.65, 0.34),
                    ),
                )
            )
        elif ft == "rrc_handover_ping_pong":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="rrc_mobility",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: lock RRC hysteresis 5.5 dB + Make-Before-Break",
                        action=act_set_rrc_hysteresis(5.5, True),
                    ),
                )
            )
        elif ft == "mec_backhaul_congestion":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="pdcp_mec",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: divert 78% traffic to local MEC edge cache",
                        action=act_set_pdcp_split_and_mec(0.60, 0.78, 0.42),
                    ),
                )
            )
        elif ft == "upf_tunnel_blackhole":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="upf_restore",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: rebuild & verify primary N3/GTP-U UPF tunnel",
                        action=act_restore_primary_upf("causal-rca-upf-heal"),
                    ),
                )
            )
        elif ft == "cross_layer_feedback_oscillation":
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=84,
                    domain_key="cross_layer_damping",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Auto-Debugger: apply 0.94 gain damping across PHY/MAC/PDCP",
                        action=act_set_cross_layer_damping(0.94),
                    ),
                )
            )

        # 3. Resolve fault in engine once targeted layer remediation is dispatched
        proposals.append(
            AgentProposal(
                agent_id=self.AGENT_ID,
                priority=82,
                domain_key=f"resolve_{ft}",
                command=ActionCommand(
                    agent_id=self.AGENT_ID,
                    reason=(
                        f"Causal RCA ({diagnosis.confidence:.0%} conf) isolated {ft} at {diagnosis.origin_layer}"
                    ),
                    action=act_resolve_fault(
                        ft,
                        f"remediated via causal graph ({', '.join(diagnosis.evidence[:2])})",
                    ),
                ),
            )
        )
        return proposals

    def _evaluate_canaries(self, telemetry: CrossLayerTelemetry) -> list[AgentProposal]:
        proposals: list[AgentProposal] = []
        still_pending: list[_PendingCanary] = []
        active_names = {f.fault_type for f in telemetry.active_faults}

        for c in self._pending_canaries:
            c.ticks_remaining -= 1
            if c.ticks_remaining > 0:
                still_pending.append(c)
                continue

            fault_still_present = c.diagnosis.fault_type in active_names
            severe_regression = (
                telemetry.kpis.packet_delivery_ratio < 0.88
                or telemetry.kpis.e2e_latency_ms > max(65.0, c.before_latency_ms * 2.5)
            )
            rolled_back = False
            canary_passed = (not fault_still_present) and (not severe_regression)

            if not canary_passed:
                rolled_back = True
                proposals.append(
                    AgentProposal(
                        agent_id=self.AGENT_ID,
                        priority=99,
                        domain_key="canary_rollback",
                        command=ActionCommand(
                            agent_id=self.AGENT_ID,
                            reason=f"Canary regression detected for {c.diagnosis.fault_type}; rolling back snapshot",
                            action=act_rollback_snapshot(),
                        ),
                    )
                )

            self._in_flight_faults.discard(c.diagnosis.fault_type)
            report = IncidentReport(
                incident_id=c.incident_id,
                fault_type=c.diagnosis.fault_type,
                origin_layer=c.diagnosis.origin_layer,
                detected_tick=c.detected_tick,
                resolved_tick=telemetry.tick if canary_passed else None,
                mttr_ticks=max(1, telemetry.tick - c.detected_tick),
                confidence=c.diagnosis.confidence,
                canary_passed=canary_passed,
                rolled_back=rolled_back,
                remediation_actions=c.remediation_actions,
                blast_radius=c.diagnosis.blast_radius,
                before_latency_ms=c.before_latency_ms,
                after_latency_ms=telemetry.kpis.e2e_latency_ms,
                evidence=c.diagnosis.evidence,
            )
            self.incident_reports.append(report)
            self.bus.publish(
                AgentMessage(
                    tick=telemetry.tick,
                    topic="heal.canary",
                    sender=self.AGENT_ID,
                    payload={
                        "incident_id": report.incident_id,
                        "fault_type": report.fault_type,
                        "canary_passed": report.canary_passed,
                        "rolled_back": report.rolled_back,
                        "mttr_ticks": report.mttr_ticks,
                    },
                )
            )

        self._pending_canaries = still_pending
        return proposals

    def step(self, telemetry: CrossLayerTelemetry) -> list[AgentProposal]:
        proposals = self._evaluate_canaries(telemetry)
        z_scores = self._compute_modified_z_scores(telemetry)

        diagnoses = self.causal_graph.diagnose_root_causes(telemetry, z_scores)
        active_names = {f.fault_type for f in telemetry.active_faults}

        for diag in diagnoses:
            # Only trigger active remediation when an actual fault is confirmed in telemetry or critical anomaly hits
            if diag.fault_type not in active_names and diag.confidence < 0.85:
                continue
            if diag.fault_type in self._in_flight_faults:
                continue

            self.bus.publish(
                AgentMessage(
                    tick=telemetry.tick,
                    topic="rca.diagnosis",
                    sender=self.AGENT_ID,
                    payload={
                        "fault_type": diag.fault_type,
                        "origin_layer": diag.origin_layer,
                        "confidence": diag.confidence,
                        "blast_radius": diag.blast_radius,
                    },
                )
            )

            rem_props = self._build_remediation(diag, telemetry)
            proposals.extend(rem_props)
            self._in_flight_faults.add(diag.fault_type)
            self._pending_canaries.append(
                _PendingCanary(
                    incident_id=self._next_incident_id,
                    diagnosis=diag,
                    detected_tick=telemetry.tick,
                    patched_tick=telemetry.tick,
                    before_latency_ms=telemetry.kpis.e2e_latency_ms,
                    remediation_actions=[
                        str(p.command.action.get("kind")) for p in rem_props
                    ],
                    ticks_remaining=self.canary_window_ticks,
                )
            )
            self._next_incident_id += 1

        return proposals
