"""True End-to-End Integration Test: Spawns Rust `agentic-fabric` binary and attaches Python Swarm."""

import asyncio
import unittest

from agentic_fabric.cli import ALL_FAULTS, run_showcase_for_generation


class TestRustPythonE2E(unittest.TestCase):
    def test_full_closed_loop_rust_plus_python_5g_and_6g(self) -> None:
        for gen in ("5g", "6g"):
            res = asyncio.run(run_showcase_for_generation(gen, ticks=120, seed=2026))
            self.assertGreater(
                res["speedup_factor"],
                1.5,
                f"{gen}: expected Python+Rust Agentic speedup > 1.5x, got {res['speedup_factor']}",
            )
            self.assertGreater(
                res["latency_reduction_pct"],
                50.0,
                f"{gen}: expected >50% latency reduction",
            )
            self.assertAlmostEqual(
                res["agentic"]["nominal_uptime_pct"],
                100.0,
                places=3,
                msg=f"{gen}: expected 100.0% nominal uptime",
            )
            self.assertEqual(res["agentic"]["outage_ticks"], 0)
            self.assertEqual(res["agentic"]["faults_injected"], len(ALL_FAULTS))
            self.assertEqual(res["agentic"]["faults_healed"], len(ALL_FAULTS))
            self.assertEqual(len(res["incidents"]), len(ALL_FAULTS))
            self.assertTrue(all(inc["canary_passed"] for inc in res["incidents"]))


if __name__ == "__main__":
    unittest.main()
