"""Tests for AutoDebuggerAgent causal RCA, canary verification pass, and canary rollback."""

import unittest

from agentic_fabric.agents.auto_debugger import AutoDebuggerAgent
from agentic_fabric.bus import AgentMessageBus
from agentic_fabric.causal_graph import CrossLayerCausalGraph
from agentic_fabric.models import CrossLayerTelemetry


def _fault_tel(
    tick: int,
    active_fault: dict | None = None,
    latency_ms: float = 2.0,
    pdr: float = 0.999,
) -> CrossLayerTelemetry:
    return CrossLayerTelemetry.from_dict(
        {
            "tick": tick,
            "timestamp_ms": tick * 10,
            "generation": "five_g",
            "mode": "agentic_cross_layer",
            "outage_this_tick": False,
            "tier0_reflex_triggered": bool(active_fault),
            "active_faults": [active_fault] if active_fault else [],
            "layers": {
                "phy_sinr_db": 20.0,
                "phy_bler": 0.01,
                "phy_spectral_efficiency_bps_hz": 5.5,
                "phy_ris_gain_db": 2.5,
                "mac_mcs_index": 21,
                "mac_prb_utilization": 0.65,
                "mac_urllc_prb_share": 0.35,
                "mac_harq_retx_rate": 0.02,
                "rlc_window_utilization": 0.25,
                "rlc_stall_cycles": 0,
                "pdcp_queue_depth_pkts": 12.0,
                "pdcp_split_active": True,
                "rrc_handover_rate": 0.05,
                "rrc_ping_pong_events": 0,
                "mec_offload_ratio": 0.50,
                "mec_backhaul_load": 0.45,
                "upf_primary_healthy": active_fault is None,
                "upf_standby_active": active_fault is not None,
                "upf_tunnel_drop_rate": 0.0002,
                "cross_layer_sync_score": 0.95,
                "cross_layer_coupling_latency_ms": 0.16,
            },
            "kpis": {
                "throughput_mbps": 2400.0,
                "effective_goodput_mbps": 2800.0,
                "e2e_latency_ms": latency_ms,
                "jitter_ms": 0.2,
                "packet_delivery_ratio": pdr,
                "qoe_mos": 4.8,
                "nominal_uptime_pct": 100.0,
                "total_ticks": tick,
                "outage_ticks": 0,
                "avg_mttr_ms": 0.0,
            },
            "config": {
                "snapshot_id": 1,
                "tick": 0,
                "label": "init",
                "mcs_offset": 1,
                "ris_steering_gain_db": 2.5,
                "urllc_prb_reserve_ratio": 0.35,
                "semantic_compression_ratio": 1.18,
                "pdcp_split_ratio": 0.4,
                "mec_offload_ratio": 0.5,
                "ecn_mark_threshold": 0.55,
                "rrc_hysteresis_db": 4.0,
                "make_before_break_enabled": True,
                "cross_layer_damping": 0.82,
                "dual_cast_redundancy": True,
                "harq_max_retx": 6,
            },
        }
    )


class TestAutoDebugger(unittest.TestCase):
    def test_canary_passes_when_fault_resolved(self) -> None:
        bus = AgentMessageBus()
        dbg = AutoDebuggerAgent(bus, CrossLayerCausalGraph(), canary_window_ticks=2)
        fault = {
            "fault_type": "upf_tunnel_blackhole",
            "injected_at_tick": 1,
            "severity": 1.0,
            "layer": "core_upf",
            "reflex_mitigated": True,
            "description": "UPF blackhole",
        }
        props = dbg.step(_fault_tel(1, active_fault=fault, latency_ms=4.0))
        kinds = [p.command.action["kind"] for p in props]
        self.assertIn("snapshot_config", kinds)
        self.assertIn("restore_primary_upf", kinds)
        self.assertIn("resolve_fault", kinds)

        # Two healthy canary ticks -> verified pass
        dbg.step(_fault_tel(2, active_fault=None, latency_ms=2.2))
        dbg.step(_fault_tel(3, active_fault=None, latency_ms=2.1))
        self.assertEqual(len(dbg.incident_reports), 1)
        rep = dbg.incident_reports[0]
        self.assertTrue(rep.canary_passed)
        self.assertFalse(rep.rolled_back)

    def test_canary_triggers_automatic_rollback_on_regression(self) -> None:
        bus = AgentMessageBus()
        dbg = AutoDebuggerAgent(bus, CrossLayerCausalGraph(), canary_window_ticks=2)
        fault = {
            "fault_type": "rlc_arq_window_stall",
            "injected_at_tick": 1,
            "severity": 1.0,
            "layer": "rlc",
            "reflex_mitigated": True,
            "description": "RLC stall",
        }
        dbg.step(_fault_tel(1, active_fault=fault, latency_ms=5.0))
        # Simulate regression during canary window (fault persists & PDR drops)
        dbg.step(_fault_tel(2, active_fault=fault, latency_ms=95.0, pdr=0.75))
        props = dbg.step(_fault_tel(3, active_fault=fault, latency_ms=98.0, pdr=0.72))
        self.assertTrue(
            any(p.command.action["kind"] == "rollback_snapshot" for p in props)
        )
        self.assertEqual(len(dbg.incident_reports), 1)
        self.assertFalse(dbg.incident_reports[0].canary_passed)
        self.assertTrue(dbg.incident_reports[0].rolled_back)


if __name__ == "__main__":
    unittest.main()
