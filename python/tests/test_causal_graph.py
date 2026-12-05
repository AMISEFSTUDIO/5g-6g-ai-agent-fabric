"""Unit tests for NetworkX Cross-Layer Causal Graph RCA and Digital Twin safety checks."""

import unittest

from agentic_fabric.causal_graph import CrossLayerCausalGraph
from agentic_fabric.models import CrossLayerTelemetry


def _sample_telemetry(**layer_overrides: object) -> CrossLayerTelemetry:
    raw = {
        "tick": 10,
        "timestamp_ms": 1000,
        "generation": "six_g",
        "mode": "agentic_cross_layer",
        "outage_this_tick": False,
        "tier0_reflex_triggered": False,
        "active_faults": [],
        "layers": {
            "phy_sinr_db": 22.0,
            "phy_bler": 0.01,
            "phy_spectral_efficiency_bps_hz": 7.5,
            "phy_ris_gain_db": 6.5,
            "mac_mcs_index": 26,
            "mac_prb_utilization": 0.65,
            "mac_urllc_prb_share": 0.35,
            "mac_harq_retx_rate": 0.02,
            "rlc_window_utilization": 0.25,
            "rlc_stall_cycles": 0,
            "pdcp_queue_depth_pkts": 15.0,
            "pdcp_split_active": True,
            "rrc_handover_rate": 0.05,
            "rrc_ping_pong_events": 0,
            "mec_offload_ratio": 0.50,
            "mec_backhaul_load": 0.45,
            "upf_primary_healthy": True,
            "upf_standby_active": False,
            "upf_tunnel_drop_rate": 0.0002,
            "cross_layer_sync_score": 0.96,
            "cross_layer_coupling_latency_ms": 0.16,
        },
        "kpis": {
            "throughput_mbps": 40000.0,
            "effective_goodput_mbps": 52000.0,
            "e2e_latency_ms": 1.8,
            "jitter_ms": 0.1,
            "packet_delivery_ratio": 0.999,
            "qoe_mos": 4.9,
            "nominal_uptime_pct": 100.0,
            "total_ticks": 10,
            "outage_ticks": 0,
            "avg_mttr_ms": 0.0,
        },
        "config": {
            "snapshot_id": 1,
            "tick": 0,
            "label": "init",
            "mcs_offset": 1,
            "ris_steering_gain_db": 6.5,
            "urllc_prb_reserve_ratio": 0.35,
            "semantic_compression_ratio": 1.28,
            "pdcp_split_ratio": 0.4,
            "mec_offload_ratio": 0.5,
            "ecn_mark_threshold": 0.55,
            "rrc_hysteresis_db": 4.0,
            "make_before_break_enabled": True,
            "cross_layer_damping": 0.8,
            "dual_cast_redundancy": True,
            "harq_max_retx": 6,
        },
    }
    for k, v in layer_overrides.items():
        raw["layers"][k] = v
    return CrossLayerTelemetry.from_dict(raw)


class TestCausalGraph(unittest.TestCase):
    def test_blast_radius_propagates_downstream(self) -> None:
        cg = CrossLayerCausalGraph()
        br = cg.blast_radius("phy")
        self.assertIn("mac", br)
        self.assertIn("pdcp", br)
        self.assertIn("app_qoe", br)

    def test_causal_rca_suppresses_downstream_cascade_when_phy_is_root(self) -> None:
        cg = CrossLayerCausalGraph()
        # Simulate PHY blockage cascading into PDCP queue spike
        tel = _sample_telemetry(
            phy_sinr_db=6.5,
            phy_bler=0.22,
            pdcp_queue_depth_pkts=160.0,
        )
        diags = cg.diagnose_root_causes(tel)
        self.assertEqual(len(diags), 1)
        self.assertEqual(diags[0].origin_layer, "phy")
        self.assertEqual(diags[0].fault_type, "sub_thz_beam_blockage")
        self.assertGreater(diags[0].confidence, 0.8)

    def test_digital_twin_blocks_unsafe_mcs_offset_at_low_sinr(self) -> None:
        cg = CrossLayerCausalGraph()
        tel = _sample_telemetry(phy_sinr_db=5.0)
        ok, _ = cg.what_if_verify_action(tel, {"kind": "set_mcs_offset", "offset": 3})
        self.assertFalse(ok)


if __name__ == "__main__":
    unittest.main()
