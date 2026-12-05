"""Unit tests for specialist AI agents and MetaSupervisor arbitration."""

import unittest

from agentic_fabric.agents import MetaSupervisorAgent
from agentic_fabric.models import CrossLayerTelemetry


def _make_tel(tick: int, sinr: float = 24.0, dual_cast: bool = False) -> CrossLayerTelemetry:
    return CrossLayerTelemetry.from_dict(
        {
            "tick": tick,
            "timestamp_ms": tick * 10,
            "generation": "six_g",
            "mode": "agentic_cross_layer",
            "outage_this_tick": False,
            "tier0_reflex_triggered": False,
            "active_faults": [],
            "layers": {
                "phy_sinr_db": sinr,
                "phy_bler": 0.005,
                "phy_spectral_efficiency_bps_hz": 8.2,
                "phy_ris_gain_db": 6.5,
                "mac_mcs_index": 27,
                "mac_prb_utilization": 0.65,
                "mac_urllc_prb_share": 0.30,
                "mac_harq_retx_rate": 0.01,
                "rlc_window_utilization": 0.22,
                "rlc_stall_cycles": 0,
                "pdcp_queue_depth_pkts": 80.0,
                "pdcp_split_active": True,
                "rrc_handover_rate": 0.05,
                "rrc_ping_pong_events": 0,
                "mec_offload_ratio": 0.45,
                "mec_backhaul_load": 0.75,
                "upf_primary_healthy": True,
                "upf_standby_active": False,
                "upf_tunnel_drop_rate": 0.0001,
                "cross_layer_sync_score": 0.85,
                "cross_layer_coupling_latency_ms": 0.2,
            },
            "kpis": {
                "throughput_mbps": 45000.0,
                "effective_goodput_mbps": 58000.0,
                "e2e_latency_ms": 2.1,
                "jitter_ms": 0.1,
                "packet_delivery_ratio": 0.999,
                "qoe_mos": 4.9,
                "nominal_uptime_pct": 100.0,
                "total_ticks": tick,
                "outage_ticks": 0,
                "avg_mttr_ms": 0.0,
            },
            "config": {
                "snapshot_id": 1,
                "tick": 0,
                "label": "init",
                "mcs_offset": 0,
                "ris_steering_gain_db": 4.0,
                "urllc_prb_reserve_ratio": 0.20,
                "semantic_compression_ratio": 1.15,
                "pdcp_split_ratio": 0.25,
                "mec_offload_ratio": 0.30,
                "ecn_mark_threshold": 0.70,
                "rrc_hysteresis_db": 2.0,
                "make_before_break_enabled": False,
                "cross_layer_damping": 0.50,
                "dual_cast_redundancy": dual_cast,
                "harq_max_retx": 6,
            },
        }
    )


class TestAgents(unittest.TestCase):
    def test_supervisor_coordinates_optimization_and_safety(self) -> None:
        sup = MetaSupervisorAgent()
        cmds = sup.step(_make_tel(1, sinr=25.0, dual_cast=False))
        kinds = [c.action["kind"] for c in cmds]
        self.assertIn("set_dual_cast_redundancy", kinds)
        self.assertIn("set_pdcp_split_and_mec", kinds)
        self.assertIn("set_rrc_hysteresis", kinds)
        self.assertIn("set_cross_layer_damping", kinds)
        self.assertGreater(len(sup.bus.recent()), 0)

    def test_baseline_mode_emits_zero_agent_commands(self) -> None:
        sup = MetaSupervisorAgent()
        tel = _make_tel(1)
        tel.mode = "baseline_siloed"
        self.assertEqual(sup.step(tel), [])


if __name__ == "__main__":
    unittest.main()
