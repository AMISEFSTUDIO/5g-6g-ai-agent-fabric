# Security Policy — `5g-6g-ai-agent-fabric`

**Creator, Maintainer & Copyright Holder:** **AMISEF** (`amisef.studio@gmail.com`)  
**Repository:** [https://github.com/AMISEF/5g-6g-ai-agent-fabric](https://github.com/AMISEF/5g-6g-ai-agent-fabric)

---

## Supported Versions

Active security updates target the `main` branch (`0.1.x`).

| Version | Supported | Notes |
| --- | --- | --- |
| `main` (`0.1.x`) | Yes | Active Rust + Python cross-layer AI fabric |
| Older commits | No | Upgrade to latest `main` |

---

## Built-In Security & AI Safety Architecture

Connecting autonomous AI agents directly to a 5G/6G network dataplane introduces unique safety and security surfaces (parameter poisoning, feedback instability, malformed telemetry/IPC frames, and runaway remediations). `5g-6g-ai-agent-fabric` enforces defense-in-depth **by construction**:

### 1. Memory-Safe Rust Fast Path (`#![forbid(unsafe_code)]`)
- Zero `unsafe` blocks are permitted anywhere in the Rust workspace (`[workspace.lints.rust] unsafe_code = "forbid"`).
- Eliminates buffer overflows, out-of-bounds memory corruption, and data races across telemetry parsers, Axum HTTP endpoints, and TCP NDJSON IPC handlers.

### 2. Hard Telecom Bounds Clamping (`EngineConfigSnapshot::clamp_safe_bounds`)
- Even if an external AI agent, contextual bandit, or IPC client emits extreme or non-finite values (`NaN`, `Inf`, negative PRB share, unsafe MCS offset), the Rust engine unconditionally clamps every control parameter inside physically safe bounds (`mcs_offset` in `[-6, 4]`, `urllc_prb_reserve_ratio` in `[0.10, 0.65]`, `rrc_hysteresis_db` in `[0.5, 8.0]`, etc.).

### 3. Digital Twin Pre-Execution Check & Atomic Canary Rollback
- **`CrossLayerCausalGraph::what_if_verify_action`:** Blocks dangerous control proposals (such as positive MCS boosts under low SINR `< 8.0 dB` or dropping URLLC PRB protection below the `15%` floor) before transmission.
- **Pre-Patch Snapshots & Canary Guard:** Every `AutoDebuggerAgent` remediation snapshots the live Rust config via `SnapshotConfig`, verifies KPIs across a multi-tick canary window, and triggers automatic `RollbackSnapshot` if packet delivery drops or latency spikes.

### 4. Immutable Cryptographic Audit Trail (`BLAKE3`)
- Every Tier-0 Rust ReflexGuard and Tier-1 Python AI Agent action applied in `NetworkEngine` is hashed into a bounded audit ledger with `blake3`, capturing sequence number, tick, tier, agent identity, action summary, and reason.

### 5. Bounded Queues & Localhost Default Binding
- Telemetry history (`MAX_HISTORY = 300`), audit logs (`MAX_AUDIT_RECORDS = 128`), snapshot ring buffers (`16`), and Python agent message buses (`256`) are strictly bounded against memory-exhaustion DoS.
- `agentic-fabric serve` binds to loopback (`127.0.0.1`) by default so neither the Web NOC control API nor the TCP NDJSON IPC socket is exposed on public interfaces without explicit operator configuration and mutual-TLS / VPN wrapping.

---

## Disclaimer

> [!WARNING]
> This software is an **experimental research, simulation, and engineering testbed** for AI-native 5G/6G cross-layer optimization and self-healing. Before connecting to live carrier RAN/Core equipment, enforce mTLS, OAuth2/JWT authentication on all HTTP/IPC interfaces, RBAC, and hardware HSM key protection.

---

## Reporting a Vulnerability

**Please do not open public GitHub issues or pull requests for undisclosed security vulnerabilities.**

Report vulnerabilities privately to **AMISEF**:
1. **GitHub Security Advisories:** Use the **Security** tab -> **Report a vulnerability** on `AMISEF/5g-6g-ai-agent-fabric`.
2. **Email:** `amisef.studio@gmail.com`

Please include steps to reproduce, affected crate or Python module, and expected vs. observed impact.
- **Acknowledgment:** Within **48 hours**
- **Triage:** Within **5 business days**
- **Remediation Target:** Within **30 days** for critical/high severity issues
