"""Async TCP NDJSON IPC client & managed Rust engine subprocess bridge.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

import asyncio
import json
import os
import re
import shutil
import subprocess
import urllib.request
from pathlib import Path
from typing import Any

from .models import ActionCommand, CrossLayerTelemetry

_READY_RE = re.compile(r"READY\s+http=(\S+)\s+ipc=(\S+)")


def find_rust_binary(project_root: Path | None = None) -> Path:
    """Finds the compiled `agentic-fabric` binary in target/{release,debug} or PATH."""
    root = project_root or Path(__file__).resolve().parents[2]
    exe = "agentic-fabric.exe" if os.name == "nt" else "agentic-fabric"
    candidates = [
        root / "target" / "release" / exe,
        root / "target" / "debug" / exe,
    ]
    for path in candidates:
        if path.is_file():
            return path
    found = shutil.which(exe)
    if found:
        return Path(found)
    raise FileNotFoundError(
        f"Could not find {exe} in {[str(c) for c in candidates]} or PATH. "
        "Build Rust first with `cargo build`."
    )


class RustTcpIpcClient:
    """Bidirectional async NDJSON TCP client connected to Rust `fabric-bridge`."""

    def __init__(self, host: str, port: int) -> None:
        self.host = host
        self.port = port
        self._reader: asyncio.StreamReader | None = None
        self._writer: asyncio.StreamWriter | None = None

    async def connect(self) -> None:
        self._reader, self._writer = await asyncio.open_connection(self.host, self.port)

    async def close(self) -> None:
        if self._writer is not None:
            self._writer.close()
            try:
                await self._writer.wait_closed()
            except OSError:
                pass
            self._writer = None
            self._reader = None

    async def _send_json(self, payload: dict[str, Any]) -> None:
        if self._writer is None:
            raise RuntimeError("IPC client is not connected")
        raw = (json.dumps(payload, separators=(",", ":")) + "\n").encode("utf-8")
        self._writer.write(raw)
        await self._writer.drain()

    async def recv_telemetry(self, timeout: float = 5.0) -> CrossLayerTelemetry:
        if self._reader is None:
            raise RuntimeError("IPC client is not connected")
        line = await asyncio.wait_for(self._reader.readline(), timeout=timeout)
        if not line:
            raise ConnectionError("Rust IPC stream closed")
        return CrossLayerTelemetry.from_dict(json.loads(line.decode("utf-8")))

    async def send_actions(self, commands: list[ActionCommand]) -> None:
        if not commands:
            return
        await self._send_json(
            {"type": "actions", "commands": [cmd.to_dict() for cmd in commands]}
        )

    async def inject_fault(self, fault_type: str, severity: float = 1.0) -> None:
        await self._send_json(
            {"type": "inject_fault", "fault_type": fault_type, "severity": severity}
        )

    async def clear_faults(self) -> None:
        await self._send_json({"type": "clear_faults"})

    async def set_mode(self, mode: str) -> None:
        await self._send_json({"type": "set_mode", "mode": mode})

    async def rollback(self, actor: str, reason: str) -> None:
        await self._send_json({"type": "rollback", "actor": actor, "reason": reason})

    async def step_once(self) -> None:
        await self._send_json({"type": "step_once"})


class ManagedRustEngine:
    """Context manager that launches the Rust `agentic-fabric serve` engine and exposes ports."""

    def __init__(
        self,
        generation: str = "6g",
        mode: str = "agentic",
        tick_ms: int = 0,
        external_ai: bool = True,
        seed: int = 2026,
        binary_path: Path | None = None,
    ) -> None:
        self.generation = generation
        self.mode = mode
        self.tick_ms = tick_ms
        self.external_ai = external_ai
        self.seed = seed
        self.binary_path = binary_path or find_rust_binary()
        self.proc: asyncio.subprocess.Process | None = None
        self.http_addr: str = ""
        self.ipc_host: str = ""
        self.ipc_port: int = 0

    async def __aenter__(self) -> ManagedRustEngine:
        args = [
            str(self.binary_path),
            "serve",
            "--gen",
            self.generation,
            "--mode",
            self.mode,
            "--http-addr",
            "127.0.0.1:0",
            "--ipc-addr",
            "127.0.0.1:0",
            "--tick-ms",
            str(self.tick_ms),
            "--seed",
            str(self.seed),
        ]
        if self.external_ai:
            args.append("--external-ai")

        self.proc = await asyncio.create_subprocess_exec(
            *args,
            stdout=asyncio.subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        assert self.proc.stdout is not None
        deadline = asyncio.get_running_loop().time() + 10.0
        while True:
            rem = deadline - asyncio.get_running_loop().time()
            if rem <= 0:
                raise TimeoutError("Timed out waiting for Rust engine READY banner")
            raw_line = await asyncio.wait_for(self.proc.stdout.readline(), timeout=rem)
            if not raw_line:
                stderr_out = ""
                if self.proc.stderr is not None:
                    stderr_out = (await self.proc.stderr.read()).decode("utf-8", errors="replace")
                raise RuntimeError(f"Rust engine exited prematurely: {stderr_out}")
            text = raw_line.decode("utf-8", errors="replace").strip()
            m = _READY_RE.search(text)
            if m:
                self.http_addr = m.group(1)
                ipc_str = m.group(2)
                host, port_s = ipc_str.rsplit(":", 1)
                self.ipc_host = host
                self.ipc_port = int(port_s)
                break
        return self

    async def __aexit__(self, *_: object) -> None:
        if self.proc is not None and self.proc.returncode is None:
            self.proc.terminate()
            try:
                await asyncio.wait_for(self.proc.wait(), timeout=3.0)
            except asyncio.TimeoutError:
                self.proc.kill()
                await self.proc.wait()

    def http_summary(self) -> dict[str, Any]:
        """Fetches `/api/v1/summary` from the running Rust Axum server."""
        with urllib.request.urlopen(f"http://{self.http_addr}/api/v1/summary", timeout=3.0) as resp:
            return json.loads(resp.read().decode("utf-8"))
