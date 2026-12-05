"""NetworkX Cross-Layer Causal Dependency Graph for Root-Cause Analysis & Digital Twin checks.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

import networkx as nx

from .models import CrossLayerTelemetry, RootCauseDiagnosis

LAYER_TO_FAULT: dict[str, str] = {
    "phy": "sub_thz_beam_blockage",
    "mac": "prb_contention_storm",
    "rlc": "rlc_arq_window_stall",
    "pdcp": "pdcp_bufferbloat_overflow",
    "rrc": "rrc_handover_ping_pong",
    "transport_mec": "mec_backhaul_congestion",
    "core_upf": "upf_tunnel_blackhole",
    "cross_layer_loop": "cross_layer_feedback_oscillation",
}


class CrossLayerCausalGraph:
    """Directed Acyclic Causal Graph spanning L1 PHY through Core UPF & App QoE."""

    def __init__(self) -> None:
        self.graph = nx.DiGraph()
        nodes = [
            "phy",
            "mac",
            "rlc",
            "pdcp",
            "rrc",
            "transport_mec",
            "core_upf",
            "cross_layer_loop",
            "app_qoe",
        ]
        self.graph.add_nodes_from(nodes)
        edges = [
            ("phy", "mac", 0.95),
            ("phy", "rrc", 0.80),
            ("mac", "rlc", 0.90),
            ("rlc", "pdcp", 0.92),
            ("pdcp", "transport_mec", 0.85),
            ("rrc", "pdcp", 0.78),
            ("transport_mec", "core_upf", 0.88),
            ("cross_layer_loop", "phy", 0.72),
            ("cross_layer_loop", "mac", 0.84),
            ("pdcp", "app_qoe", 0.90),
            ("core_upf", "app_qoe", 0.96),
            ("rrc", "app_qoe", 0.82),
        ]
        for src, dst, weight in edges:
            self.graph.add_edge(src, dst, weight=weight)

    def blast_radius(self, origin_layer: str) -> list[str]:
        """Returns downstream protocol layers impacted by an anomaly at `origin_layer`."""
        if origin_layer not in self.graph:
            return []
        order = list(nx.topological_sort(self.graph))
        desc = nx.descendants(self.graph, origin_layer)
        return [n for n in order if n in desc]

    def score_layer_anomalies(
        self, telemetry: CrossLayerTelemetry, stat_z_scores: dict[str, float] | None = None
    ) -> dict[str, tuple[float, list[str]]]:
        """Computes per-node anomaly scores [0, 1] and textual evidence from live telemetry."""
        l = telemetry.layers
        z = stat_z_scores or {}
        scores: dict[str, tuple[float, list[str]]] = {}

        # 1. L1 PHY
        phy_ev: list[str] = []
        phy_s = 0.0
        if l.phy_sinr_db < 13.0:
            phy_s += 0.55
            phy_ev.append(f"SINR dropped to {l.phy_sinr_db:.1f} dB")
        if l.phy_bler > 0.08:
            phy_s += 0.35
            phy_ev.append(f"BLER elevated at {l.phy_bler * 100:.1f}%")
        if z.get("sinr_drop", 0.0) > 2.5:
            phy_s += 0.25
            phy_ev.append(f"SINR drop Z={z['sinr_drop']:.1f}")
        scores["phy"] = (min(1.0, phy_s), phy_ev)

        # 2. L2 MAC
        mac_ev: list[str] = []
        mac_s = 0.0
        if l.mac_prb_utilization > 0.92:
            mac_s += 0.55
            mac_ev.append(f"PRB saturation {l.mac_prb_utilization * 100:.1f}%")
        if l.mac_urllc_prb_share < 0.20:
            mac_s += 0.35
            mac_ev.append(f"URLLC slice starved at {l.mac_urllc_prb_share * 100:.1f}%")
        scores["mac"] = (min(1.0, mac_s), mac_ev)

        # 3. L2 RLC
        rlc_ev: list[str] = []
        rlc_s = 0.0
        if l.rlc_stall_cycles > 0:
            rlc_s += 0.75
            rlc_ev.append(f"RLC ARQ stall_cycles={l.rlc_stall_cycles}")
        if l.rlc_window_utilization > 0.72:
            rlc_s += 0.30
            rlc_ev.append(f"RLC window utilization {l.rlc_window_utilization * 100:.0f}%")
        scores["rlc"] = (min(1.0, rlc_s), rlc_ev)

        # 4. L2 PDCP
        pdcp_ev: list[str] = []
        pdcp_s = 0.0
        if l.pdcp_queue_depth_pkts > 95.0:
            pdcp_s += 0.70
            pdcp_ev.append(f"PDCP queue depth {l.pdcp_queue_depth_pkts:.0f} pkts")
        if z.get("pdcp_queue", 0.0) > 2.5:
            pdcp_s += 0.30
            pdcp_ev.append(f"Queue Z-score={z['pdcp_queue']:.1f}")
        scores["pdcp"] = (min(1.0, pdcp_s), pdcp_ev)

        # 5. L3 RRC
        rrc_ev: list[str] = []
        rrc_s = 0.0
        if l.rrc_handover_rate > 0.45:
            rrc_s += 0.65
            rrc_ev.append(f"Excessive handover rate {l.rrc_handover_rate:.2f}")
        if l.rrc_ping_pong_events > 0:
            rrc_s += 0.35
            rrc_ev.append(f"RRC ping-pong events={l.rrc_ping_pong_events}")
        scores["rrc"] = (min(1.0, rrc_s), rrc_ev)

        # 6. Transport / MEC
        mec_ev: list[str] = []
        mec_s = 0.0
        if l.mec_backhaul_load > 0.82:
            mec_s += 0.75
            mec_ev.append(f"MEC backhaul load {l.mec_backhaul_load * 100:.0f}%")
        scores["transport_mec"] = (min(1.0, mec_s), mec_ev)

        # 7. Core UPF
        upf_ev: list[str] = []
        upf_s = 0.0
        if not l.upf_primary_healthy:
            upf_s += 0.85
            upf_ev.append("Primary N3/GTP-U UPF tunnel unhealthy")
        if l.upf_tunnel_drop_rate > 0.05:
            upf_s += 0.40
            upf_ev.append(f"UPF tunnel drop rate {l.upf_tunnel_drop_rate * 100:.1f}%")
        scores["core_upf"] = (min(1.0, upf_s), upf_ev)

        # 8. Cross-Layer Feedback Loop
        loop_ev: list[str] = []
        loop_s = 0.0
        if l.cross_layer_sync_score < 0.84 or z.get("sinr_osc_std", 0.0) > 2.2:
            loop_s += 0.65
            loop_ev.append(
                f"Cross-layer sync degraded ({l.cross_layer_sync_score * 100:.1f}%), coupling={l.cross_layer_coupling_latency_ms:.2f}ms"
            )
        scores["cross_layer_loop"] = (min(1.0, loop_s), loop_ev)

        # Incorporate explicit telemetry fault flags as corroborating observations (never skipping RCA scoring)
        for af in telemetry.active_faults:
            node = "cross_layer_loop" if af.fault_type == "cross_layer_feedback_oscillation" else af.layer
            if node in scores:
                cur_s, cur_ev = scores[node]
                boosted = max(cur_s, 0.82)
                msg = f"Layer fault telemetry signal: {af.fault_type} (tier0_protected={af.reflex_mitigated})"
                if msg not in cur_ev:
                    cur_ev.append(msg)
                scores[node] = (boosted, cur_ev)

        return scores

    def diagnose_root_causes(
        self, telemetry: CrossLayerTelemetry, stat_z_scores: dict[str, float] | None = None
    ) -> list[RootCauseDiagnosis]:
        """Traces anomalous layers via causal DAG ancestors to isolate root causes from downstream cascade."""
        scores = self.score_layer_anomalies(telemetry, stat_z_scores)
        anomalous_nodes = {n for n, (s, _) in scores.items() if s >= 0.45}

        diagnoses: list[RootCauseDiagnosis] = []
        for node in nx.topological_sort(self.graph):
            if node not in anomalous_nodes or node == "app_qoe":
                continue

            # If a causal ancestor is ALSO anomalous AND not matched to an explicit distinct active fault on `node`,
            # treat `node` as a downstream cascade unless `node` corresponds to its own active fault.
            active_fault_types = {f.fault_type for f in telemetry.active_faults}
            candidate_fault = LAYER_TO_FAULT.get(node)
            ancestors = nx.ancestors(self.graph, node)
            anomalous_ancestors = ancestors.intersection(anomalous_nodes)

            is_explicit_fault = candidate_fault in active_fault_types
            if anomalous_ancestors and not is_explicit_fault:
                # Downstream symptom explained by upstream causal parent!
                continue

            score, ev = scores[node]
            if candidate_fault is None:
                continue
            diagnoses.append(
                RootCauseDiagnosis(
                    fault_type=candidate_fault,
                    origin_layer=node,
                    confidence=round(min(0.99, 0.55 + score * 0.44), 3),
                    blast_radius=self.blast_radius(node),
                    evidence=ev,
                )
            )

        diagnoses.sort(key=lambda d: d.confidence, reverse=True)
        return diagnoses

    def what_if_verify_action(
        self, telemetry: CrossLayerTelemetry, action: dict[str, Any]
    ) -> tuple[bool, str]:
        """Digital Twin safety check preventing actions that would violate 5G/6G URLLC bounds."""
        kind = action.get("kind")
        if kind == "set_mcs_offset":
            offset = int(action.get("offset", 0))
            if telemetry.layers.phy_sinr_db < 8.0 and offset > 0:
                return False, "Blocked positive MCS offset under low SINR (<8 dB)"
        if kind == "set_urllc_prb_reserve":
            ratio = float(action.get("ratio", 0.25))
            if ratio < 0.15:
                return False, "Blocked URLLC PRB share below 15% safety floor"
        if kind == "restore_primary_upf" and any(
            f.fault_type == "upf_tunnel_blackhole" for f in telemetry.active_faults
        ):
            # Allow restore only when paired with ResolveFault in same batch (checked by supervisor)
            pass
        return True, "Digital Twin invariants satisfied"
