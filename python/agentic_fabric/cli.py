"""CLI entrypoint for the Python 5G/6G Multi-Agent AI Control Plane.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

import argparse
import asyncio
import json
from pathlib import Path
from typing import Any

from .agents import MetaSupervisorAgent
from .bridge_client import ManagedRustEngine, RustTcpIpcClient

ALL_FAULTS = [
    "sub_thz_beam_blockage",
    "prb_contention_storm",
    "rlc_arq_window_stall",
    "pdcp_bufferbloat_overflow",
    "rrc_handover_ping_pong",
    "mec_backhaul_congestion",
    "upf_tunnel_blackhole",
    "cross_layer_feedback_oscillation",
]


async def _run_attach(ipc_addr: str, max_ticks: int) -> None:
    host, port_s = ipc_addr.rsplit(":", 1)
    client = RustTcpIpcClient(host, int(port_s))
    await client.connect()
    supervisor = MetaSupervisorAgent()
    processed = 0
    print(f"[AMISEF AI Swarm] Connected to Rust fabric at {ipc_addr}")
    try:
        while max_ticks == 0 or processed < max_ticks:
            telemetry = await client.recv_telemetry(timeout=15.0)
            processed += 1
            commands = supervisor.step(telemetry)
            await client.send_actions(commands)
            if commands or telemetry.active_faults:
                print(
                    f"[T{telemetry.tick:04d} | {telemetry.generation}] "
                    f"Goodput={telemetry.kpis.effective_goodput_mbps:8.1f} Mbps | "
                    f"Lat={telemetry.kpis.e2e_latency_ms:5.2f} ms | "
                    f"Sync={telemetry.layers.cross_layer_sync_score * 100:5.1f}% | "
                    f"Uptime={telemetry.kpis.nominal_uptime_pct:7.3f}% | "
                    f"ActiveFaults={len(telemetry.active_faults)} | Actions={len(commands)}"
                )
    finally:
        await client.close()


async def run_showcase_for_generation(
    generation: str, ticks: int = 160, seed: int = 2026
) -> dict[str, Any]:
    """Runs identical fault schedule in Baseline Siloed vs live Rust+Python Multi-Agent AI."""
    interval = max(12, ticks // (len(ALL_FAULTS) + 1))

    async def _run_single(mode_cli: str) -> tuple[dict[str, Any], list[dict[str, Any]]]:
        async with ManagedRustEngine(
            generation=generation,
            mode=mode_cli,
            tick_ms=0,
            external_ai=True,
            seed=seed,
        ) as eng:
            client = RustTcpIpcClient(eng.ipc_host, eng.ipc_port)
            await client.connect()
            supervisor = MetaSupervisorAgent(canary_window_ticks=3)
            try:
                for t in range(1, ticks + 1):
                    if t % interval == 0:
                        idx = (t // interval) - 1
                        if 0 <= idx < len(ALL_FAULTS):
                            await client.inject_fault(ALL_FAULTS[idx], 1.0)
                    if mode_cli == "baseline" and (t % interval == 12):
                        await client.clear_faults()

                    await client.step_once()
                    frame = await client.recv_telemetry(timeout=5.0)
                    if mode_cli == "agentic":
                        cmds = supervisor.step(frame)
                        await client.send_actions(cmds)

                # Give canary monitor trailing ticks to close remaining incident reports
                if mode_cli == "agentic":
                    for _ in range(4):
                        await client.step_once()
                        frame = await client.recv_telemetry(timeout=5.0)
                        cmds = supervisor.step(frame)
                        await client.send_actions(cmds)
            finally:
                await client.close()

            summary = eng.http_summary()
            incidents = [
                {
                    "id": r.incident_id,
                    "fault_type": r.fault_type,
                    "origin_layer": r.origin_layer,
                    "mttr_ticks": r.mttr_ticks,
                    "confidence": r.confidence,
                    "canary_passed": r.canary_passed,
                    "rolled_back": r.rolled_back,
                    "before_latency_ms": round(r.before_latency_ms, 2),
                    "after_latency_ms": round(r.after_latency_ms, 2),
                }
                for r in supervisor.auto_debugger.incident_reports
            ]
            return summary, incidents

    baseline_sum, _ = await _run_single("baseline")
    agentic_sum, incidents = await _run_single("agentic")

    speedup = agentic_sum["avg_effective_goodput_mbps"] / max(
        1.0, baseline_sum["avg_effective_goodput_mbps"]
    )
    lat_red = (
        (baseline_sum["avg_latency_ms"] - agentic_sum["avg_latency_ms"])
        / max(0.01, baseline_sum["avg_latency_ms"])
    ) * 100.0
    return {
        "generation": generation,
        "baseline": baseline_sum,
        "agentic": agentic_sum,
        "speedup_factor": round(speedup, 3),
        "latency_reduction_pct": round(lat_red, 2),
        "incidents": incidents,
    }


async def _run_e2e_showcase(output_json: str | None) -> None:
    print("5G/6G AI Agent Fabric — Live Rust + Python Multi-Agent E2E Showcase (AMISEF)")
    results = []
    for gen in ("5g", "6g"):
        res = await run_showcase_for_generation(gen)
        results.append(res)
        b = res["baseline"]
        a = res["agentic"]
        print(f"\n=== Live Rust + Python Multi-Agent Comparison ({gen.upper()}) ===")
        print(
            f"  Baseline Siloed    | Goodput: {b['avg_effective_goodput_mbps']:8.1f} Mbps | "
            f"Avg Lat: {b['avg_latency_ms']:6.2f} ms | Sync: {b['avg_cross_layer_sync_score']*100:5.1f}% | "
            f"Uptime: {b['nominal_uptime_pct']:7.3f}% ({b['outage_ticks']} outages)"
        )
        print(
            f"  Rust+Python AI     | Goodput: {a['avg_effective_goodput_mbps']:8.1f} Mbps | "
            f"Avg Lat: {a['avg_latency_ms']:6.2f} ms | Sync: {a['avg_cross_layer_sync_score']*100:5.1f}% | "
            f"Uptime: {a['nominal_uptime_pct']:7.3f}% ({a['outage_ticks']} outages)"
        )
        print(
            f"  Gains              | Speedup: {res['speedup_factor']:.2f}x | "
            f"Latency Reduction: {res['latency_reduction_pct']:.1f}% | "
            f"Faults Healed by Python Auto-Debugger: {a['faults_healed']}/{a['faults_injected']} | "
            f"Canary Reports: {len(res['incidents'])}"
        )

    if output_json:
        Path(output_json).write_text(json.dumps(results, indent=2), encoding="utf-8")
        print(f"\nSaved E2E report to {output_json}")


async def _run_stress_debug(generation: str) -> None:
    print(f"5G/6G Auto-Debugger Causal RCA Forensic Stress Lab ({generation.upper()}) — AMISEF")
    res = await run_showcase_for_generation(generation, ticks=160, seed=2026)
    print("\nIncident Reports (Causal Graph RCA + Canary Verification):")
    for inc in res["incidents"]:
        status = "PASS" if inc["canary_passed"] else "ROLLBACK"
        print(
            f"  #{inc['id']:02d} [{status}] {inc['fault_type']:32s} | "
            f"Origin={inc['origin_layer']:16s} | Conf={inc['confidence']*100:5.1f}% | "
            f"MTTR={inc['mttr_ticks']} ticks | Lat {inc['before_latency_ms']:.2f} -> {inc['after_latency_ms']:.2f} ms"
        )
    print(
        f"\nTotal Nominal Uptime: {res['agentic']['nominal_uptime_pct']:.3f}% "
        f"({res['agentic']['outage_ticks']} outage ticks)"
    )


def main() -> None:
    parser = argparse.ArgumentParser(
        prog="agentic-fabric-ai",
        description="Python Multi-Agent AI Control Plane for 5G/6G Cross-Layer Fabric (AMISEF)",
    )
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_attach = sub.add_parser("attach", help="Attach AI Swarm to a running Rust engine IPC port")
    p_attach.add_argument("--ipc", default="127.0.0.1:9500")
    p_attach.add_argument("--max-ticks", type=int, default=0)

    p_show = sub.add_parser(
        "e2e-showcase", help="Run full Rust + Python closed-loop showcase across 5G & 6G"
    )
    p_show.add_argument("--out", default=None, help="Optional JSON report path")

    p_stress = sub.add_parser(
        "stress-debug", help="Run all 8 fault injections and print Causal RCA Incident Reports"
    )
    p_stress.add_argument("--gen", choices=["5g", "6g"], default="6g")

    args = parser.parse_args()
    if args.cmd == "attach":
        asyncio.run(_run_attach(args.ipc, args.max_ticks))
    elif args.cmd == "e2e-showcase":
        asyncio.run(_run_e2e_showcase(args.out))
    elif args.cmd == "stress-debug":
        asyncio.run(_run_stress_debug(args.gen))


if __name__ == "__main__":
    main()
