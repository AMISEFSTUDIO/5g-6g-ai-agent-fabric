<div align="center">

# `5g-6g-ai-agent-fabric`

**AI & Multi-Agent Cross-Layer Optimization, Runtime Auto-Debugging, and Nominal 100% Uptime Self-Healing Fabric for 5G & 6G Networks — Built Completely in Rust + Python**

[English Educational Guide](#english-documentation) · [راهنمای جامع آموزشی فارسی](#persian-documentation) · [Architecture](ARCHITECTURE.md) · [Security Policy](SECURITY.md) · [MIT License](LICENSE)

[![CI](https://github.com/AMISEF/5g-6g-ai-agent-fabric/actions/workflows/ci.yml/badge.svg)](https://github.com/AMISEF/5g-6g-ai-agent-fabric/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust 1.85+](https://img.shields.io/badge/Rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![Python 3.11+](https://img.shields.io/badge/Python-3.11%2B-3776ab.svg)](https://www.python.org)
[![Unsafe Forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen.svg)](SECURITY.md)
[![Author & Copyright: AMISEF](https://img.shields.io/badge/Author%20%26%20Copyright-AMISEF-1f6feb.svg)](https://github.com/AMISEF)

</div>

---

<a id="english-documentation"></a>

# English Documentation (Complete Educational Guide)

## Table of Contents (English)
1. [Why Traditional 5G/6G Networks Hit Speed & Stability Walls](#1-why-traditional-5g6g-networks-hit-speed--stability-walls)
2. [How AI & Multi-Agent Systems Transform 5G and 6G](#2-how-ai--multi-agent-systems-transform-5g-and-6g)
3. [Cross-Layer Communication & Coordination Explained](#3-cross-layer-communication--coordination-explained)
4. [Runtime Auto-Debugging, Causal RCA & Nominal 100% Uptime](#4-runtime-auto-debugging-causal-rca--nominal-100-uptime)
5. [Dual-Language System Architecture (Rust + Python)](#5-dual-language-system-architecture-rust--python)
6. [8 Injectable Runtime Faults & Autonomous Healing Playbooks](#6-8-injectable-runtime-faults--autonomous-healing-playbooks)
7. [Verified Rust + Python Benchmark Results](#7-verified-rust--python-benchmark-results)
8. [Step-by-Step Installation & Usage Guide](#8-step-by-step-installation--usage-guide)
9. [Security, License & Copyright (`AMISEF`)](#9-security-license--copyright-amisef)

---

### 1. Why Traditional 5G/6G Networks Hit Speed & Stability Walls

Even with massive radio spectrum in **5G NR** (`200 MHz` FR1/FR2 mmWave) and **6G Sub-THz** (`140 GHz`, `1200 MHz` bandwidth), real-world internet speed and stability frequently suffer because cellular protocol stacks operate in **rigid, blind silos**:

- **The Siloed Layer Problem ("Blind Layer Syndrome"):**  
  `L1 PHY` knows immediately when signal-to-noise ratio (`SINR`) drops due to mobility or a 140 GHz Sub-THz rain/obstacle blockage, yet `L2 PDCP` and `Transport/TCP` do not learn about it until packets are already queued, delayed, or dropped dozens of milliseconds later—triggering **bufferbloat** and **throughput collapse**.
- **Conservative Link Adaptation:**  
  Without predictive channel intelligence, Outer-Loop Link Adaptation (`OLLA`) applies heavy safety backoffs (`MCS -3`), leaving `256-QAM` / `1024-QAM` spectral efficiency unused.
- **Reactive Mobility & Hard Handovers:**  
  Traditional `L3 RRC` waits until `RSRP/SINR` falls below a static threshold, causing handover ping-pong loops and brief disconnects.
- **Slow Manual Fault Debugging:**  
  When an operational anomaly occurs at runtime (e.g., an `RLC ARQ` window deadlock, `UPF` tunnel blackhole, or feedback oscillation across layers), alarms cascade across every layer simultaneously, forcing engineers to sift manually through logs while users experience outages.

---

### 2. How AI & Multi-Agent Systems Transform 5G and 6G

Instead of a single monolithic model trying to guess everything, **`5g-6g-ai-agent-fabric`** deploys a **cooperative swarm of specialized AI Agents** working on top of a **memory-safe Rust cross-layer dataplane**, mirroring modern **O-RAN dApps / Near-RT RIC xApps / 3GPP NWDAF** principles:

```mermaid
flowchart TB
    subgraph RUST["Rust Real-Time Engine & Cross-Layer Dataplane (#![forbid(unsafe_code)])"]
        direction LR
        PHY["L1 PHY\n5G NR / 6G Sub-THz + RIS"] --> MAC["L2 MAC\nPRB / MCS / HARQ"]
        MAC --> RLC["L2 RLC\nARQ Sliding Window"]
        RLC --> PDCP["L2 PDCP\nSplit-Bearer & ECN"]
        PDCP --> RRC["L3 RRC\nMake-Before-Break"]
        RRC --> MEC["Transport / MEC\nEdge Cache Offload"]
        MEC --> UPF["Core UPF\nPrimary + Standby GTP-U"]
        BUS["Cross-Layer Semantic Bus\n(0.14 ms coupling)"] <--> PHY & MAC & RLC & PDCP & RRC & MEC & UPF
        T0["Tier-0 Rust ReflexGuard\n(<50 us Hitless Survival)"] -.-> PHY & MAC & PDCP & UPF
    end

    subgraph PYTHON["Python Multi-Agent AI Control Plane"]
        SUP["MetaSupervisorAgent\n(Priority Arbitration + Digital Twin Check)"]
        OPT["PhyMacOptimizerAgent\n(LinUCB Contextual Bandit + EWMA Predictor)"]
        COORD["CrossLayerCoordinatorAgent\n(Impedance Matching + Loop Damping)"]
        DBG["AutoDebuggerAgent\n(Modified Z-Score + NetworkX Causal RCA + Canary Rollback)"]
        GUARD["SelfHealingGuardianAgent\n(Dual-Cast + 100% Nominal Uptime SLA)"]
        SUP --> OPT & COORD & DBG & GUARD
    end

    RUST -- "Live TCP NDJSON Telemetry + Axum SSE" --> PYTHON
    PYTHON -- "Bounded ActionBatch (Snapshots / Patches / Tuning)" --> RUST
```

---

### 3. Cross-Layer Communication & Coordination Explained

In this architecture, protocol layers no longer act blindly:

1. **Cross-Layer Semantic Bus (`fabric-crosslayer`):**  
   - When `L1 PHY` detects a rapid SINR drop or blockage precursor, it emits `phy_fade_precursor_dual_cast` directly to `L2 PDCP` within the same forwarding cycle—activating **Split-Bearer** and **Make-Before-Break Dual-Cast** before packets drop.
   - When `L2 MAC` sees PRB pressure `> 82%`, it emits `mac_congestion_ecn_hint` to `Transport/MEC`, raising local edge-cache offloading (`mec_offload_ratio`) and tightening `ECN` pacing (`ecn_mark_threshold`) so queues drain smoothly without TCP timeout collapse.
   - When `Core UPF` activates its standby path, `upf_standby_path_coupled` informs `L3 RRC` immediately.
2. **Coordinated AI Optimization (`PhyMacOptimizerAgent` + `CrossLayerCoordinatorAgent`):**  
   - **`PhyMacOptimizerAgent` (`numpy` LinUCB Contextual Bandit):** Continuously observes a 6-dimensional radio context `[1, SINR, SINR_slope, BLER, PRB_util, is_6G]` and learns optimal `(mcs_offset, ris_steering_gain_db, semantic_compression_ratio, urllc_prb_reserve_ratio)` online—unlocking `256-QAM`/`1024-QAM`, RIS phase-array gain (`+10.5 dB` in 6G Sub-THz), and AI semantic compression without spiking BLER.
   - **`CrossLayerCoordinatorAgent`:** Eliminates inter-layer impedance mismatch (bufferbloat) and detects closed-loop oscillations via rolling SINR variance, applying `cross_layer_damping` so PHY, MAC, and PDCP never fight one another.

---

### 4. Runtime Auto-Debugging, Causal RCA & Nominal 100% Uptime

How does the network debug itself **while actively running** and preserve **nominal 100% uptime**?

1. **Tier-0 Rust ReflexGuard (`< 50 µs` Data-Plane Survival):**  
   Before any severe fault (such as a silent `UpfTunnelBlackhole` or `SubThzBeamBlockage`) can drop user packets, Tier-0 switches traffic to the redundant standby UPF tunnel or engages emergency RIS beam steering + dual-cast redundancy **inside the same tick**. User traffic stays uninterrupted (`0 outage ticks`), while the root-cause fault flag remains visible for Tier-1 forensic diagnosis.
2. **Tier-1 Python `AutoDebuggerAgent` (Detect → Isolate → Snapshot → Heal → Canary Verify):**  
   - **Statistical + Invariant Detection:** Computes rolling **Modified Z-Scores (MAD)** alongside per-layer invariants.
   - **Causal Graph Root-Cause Analysis (`networkx.DiGraph`):** Because an upstream PHY blockage or RLC stall causes downstream PDCP queues and App QoE to look broken simultaneously, naive threshold rules treat every layer as faulty. `CrossLayerCausalGraph` walks topological ancestors (`phy -> mac -> rlc -> pdcp -> transport_mec -> core_upf -> app_qoe`) to suppress downstream cascades and isolate the true root-cause origin layer.
   - **Atomic Pre-Patch Snapshot:** Sends `SnapshotConfig` to Rust before modifying runtime parameters.
   - **Targeted Remediation + Canary Verification:** Applies the exact repair action (`FlushAndResetRlc`, `RestorePrimaryUpf`, RIS reroute, ECN drain, URLLC PRB shield, RRC hysteresis lock, or loop damping) + `ResolveFault`, then monitors a multi-tick **Canary Window**.
   - **Automatic Canary Rollback:** If latency degrades or packet delivery falls during the canary window, `AutoDebuggerAgent` automatically sends `RollbackSnapshot` to Rust, restoring the last known-good state.

> [!NOTE]
> **What "Nominal 100% Uptime" Means Technically:**  
> In this project, an outage tick occurs if packet delivery falls below `88%`, end-to-end latency exceeds `90 ms`, or viable slice goodput collapses (`< 120 Mbps` 5G / `< 1500 Mbps` 6G). Physical RF fades and tunnel drops still happen transiently, but hitless standby path switching, Make-Before-Break dual-cast, and sub-second causal healing prevent hard service blackouts—producing **100.000% nominal effective session availability** (`0` outage ticks) during our fault-injection tests.

---

### 5. Dual-Language System Architecture (Rust + Python)

| Component | Language | Responsibility |
| --- | --- | --- |
| `crates/fabric-types` | Rust | Shared `5G/6G` schemas, cross-layer telemetry, 8 fault models, bounded `EngineConfigSnapshot`, `ControlAction` |
| `crates/fabric-phy-mac` | Rust | `5G NR` (`200 MHz`, 4x4 MIMO, 256-QAM) & `6G Sub-THz` (`140 GHz`, `1200 MHz`, 8x8 Cell-Free + RIS, 1024-QAM) |
| `crates/fabric-crosslayer` | Rust | `RLC` ARQ window, `PDCP` split-bearer/ECN, `RRC` handover state, `MEC` offload, `UPF` primary/standby, `CrossLayerBus` |
| `crates/fabric-faults` | Rust | 8-fault live registry, MTTR statistics, Tier-0 `ReflexGuard`, bounded `SnapshotStore` |
| `crates/fabric-engine` | Rust | Real-time & deterministic `NetworkEngine`, `BLAKE3` action audit ledger, A/B benchmark runner |
| `crates/fabric-bridge` | Rust | **Axum HTTP/SSE** server, embedded **Web NOC Dashboard** (`/`), bidirectional **TCP NDJSON IPC** (`:9500`) |
| `src/main.rs` | Rust | `agentic-fabric` CLI (`serve`, `benchmark`, `demo`) |
| `python/agentic_fabric/bus.py` | Python | Async/sync multi-agent pub/sub message bus (`phy.prediction`, `crosslayer.impedance`, `rca.diagnosis`, `heal.canary`) |
| `python/agentic_fabric/causal_graph.py` | Python | `networkx` Cross-Layer Causal DAG, blast-radius analyzer & Digital Twin pre-execution safety verifier |
| `python/agentic_fabric/agents/` | Python | `PhyMacOptimizerAgent` (`numpy` LinUCB), `CrossLayerCoordinatorAgent`, `AutoDebuggerAgent`, `SelfHealingGuardianAgent`, `MetaSupervisorAgent` |
| `python/agentic_fabric/bridge_client.py` | Python | Async TCP NDJSON IPC client + `ManagedRustEngine` subprocess orchestrator |
| `python/agentic_fabric/cli.py` | Python | `agentic-fabric-ai` CLI (`attach`, `e2e-showcase`, `stress-debug`) |

---

### 6. 8 Injectable Runtime Faults & Autonomous Healing Playbooks

| # | Fault (`FaultType`) | Origin Layer | Impact Without AI | Autonomous Tier-0 + Tier-1 Healing |
| --- | --- | --- | --- | --- |
| 1 | `sub_thz_beam_blockage` | `L1 PHY` | `-12.5` to `-18 dB` SINR drop, throughput crash | Emergency RIS steering (`+10.5 dB` 6G) + Dual-Cast + Causal RCA repair |
| 2 | `prb_contention_storm` | `L2 MAC` | Traffic storm starves URLLC PRBs (`< 10%`), high jitter | Dynamic URLLC PRB shield (`42–45%` isolated floor) |
| 3 | `rlc_arq_window_stall` | `L2 RLC` | Sliding window deadlocks, latency spikes `> 100 ms` | Immediate `FlushAndResetRlc` resync + canary verification |
| 4 | `pdcp_bufferbloat_overflow` | `L2 PDCP` | Queue explodes (`> 500 pkts`), tail-drop & latency spike | `PDCP` split-bearer (`0.75`) + `ECN` clamp (`0.34`) + `MEC` drain |
| 5 | `rrc_handover_ping_pong` | `L3 RRC` | Rapid cell flip-flops, `14%` handover packet loss | Hysteresis lock (`5.5 dB`) + **Make-Before-Break** |
| 6 | `mec_backhaul_congestion` | `Transport/MEC` | Core backhaul drops to `28%` capacity | Divert `75–78%` traffic to local MEC edge cache |
| 7 | `upf_tunnel_blackhole` | `Core UPF` | Primary `N3/GTP-U` tunnel silently drops `96%` packets | `<50 µs` hitless switchover to Standby UPF + primary tunnel rebuild |
| 8 | `cross_layer_feedback_oscillation` | `Cross-Layer Loop` | MCS/power & MAC loops hunt wildly, sync drops | Roll variance detection + closed-loop damping (`0.94`) |

---

### 7. Verified Rust + Python Benchmark Results

Running the real closed-loop Rust (`--external-ai`) + Python Multi-Agent Swarm benchmark (`python -m agentic_fabric.cli e2e-showcase`) with identical deterministic fault schedules yields:

| Generation | Mode | Avg Goodput | Avg Latency | Cross-Layer Sync | Nominal Uptime | Outage Ticks | Faults Healed |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **5G NR** (`200 MHz`) | Baseline Siloed (AI OFF) | `994.3 Mbps` | `19.75 ms` | `37.7%` | `80.000%` | `32 / 160` | — |
| **5G NR** (`200 MHz`) | **Rust + Python AI Agents** | **`2,514.2 Mbps` (`2.53x`)** | **`4.56 ms` (`-76.9%`)** | **`96.1%`** | **`100.000%`** | **`0 / 160`** | **`8 / 8`** |
| **6G Sub-THz** (`1.2 GHz`) | Baseline Siloed (AI OFF) | `18,144.4 Mbps` | `16.98 ms` | `37.7%` | `80.000%` | `32 / 160` | — |
| **6G Sub-THz** (`1.2 GHz`) | **Rust + Python AI Agents** | **`45,271.9 Mbps` (`2.50x`)** | **`2.02 ms` (`-88.1%`)** | **`96.1%`** | **`100.000%`** | **`0 / 160`** | **`8 / 8`** |

---

### 8. Step-by-Step Installation & Usage Guide

#### Prerequisites
- **Rust** `1.85+` (`cargo`, `rustc`)
- **Python** `3.11+` (`numpy`, `networkx`, `PyYAML`)

#### 1) Clone & Build Rust + Install Python Package
```bash
git clone https://github.com/AMISEF/5g-6g-ai-agent-fabric.git
cd 5g-6g-ai-agent-fabric

# Build Rust engine (workspace)
cargo build --release

# Install Python Multi-Agent Control Plane
pip install -e ".[dev]"
```
*(Note on Windows LLVM-MinGW environments: if your default GNU toolchain lacks `libgcc_eh`, use `cargo +stable-x86_64-pc-windows-gnullvm ...`.)*

#### 2) Run Full Rust + Python Closed-Loop E2E Showcase
```bash
PYTHONPATH=python python -m agentic_fabric.cli e2e-showcase
```

#### 3) Run Auto-Debugger Causal RCA Forensic Stress Lab
```bash
PYTHONPATH=python python -m agentic_fabric.cli stress-debug --gen 6g
```

#### 4) Launch Live Interactive Web NOC Dashboard + Attach AI Agents
Terminal 1 — Start the Rust 6G Engine & Live Web NOC (`http://127.0.0.1:8080`):
```bash
cargo run --release -- serve --gen 6g --http-addr 127.0.0.1:8080 --ipc-addr 127.0.0.1:9500 --tick-ms 150 --external-ai
```
Terminal 2 — Attach the Python Multi-Agent AI Swarm over TCP IPC:
```bash
PYTHONPATH=python python -m agentic_fabric.cli attach --ipc 127.0.0.1:9500
```
Open **`http://127.0.0.1:8080`** in your browser to toggle **AI Agents ON vs Baseline Siloed**, inject any of the 8 faults live, and inspect cross-layer bus signals & autonomous agent actions in real time!

#### 5) Run All Tests & Linters
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
PYTHONPATH=python python -m unittest discover -s python/tests -v
```

---

### 9. Security, License & Copyright (`AMISEF`)

- **Creator, Author & Copyright Holder:** **AMISEF** (`amisef.studio@gmail.com`)
- **License:** [MIT License](LICENSE) — `Copyright (c) 2026 AMISEF`
- **Security Policy:** See [SECURITY.md](SECURITY.md) for memory-safety guarantees (`#![forbid(unsafe_code)]`), telecom bounds clamping, Digital Twin validation, `BLAKE3` audit trails, and vulnerability disclosure.

---
---

<a id="persian-documentation"></a>

<div dir="rtl">

# راهنمای کامل و آموزشی فارسی (`5g-6g-ai-agent-fabric`)

## فهرست مطالب (فارسی)
1. [مقدمه: چرا شبکه‌های سنتی 5G و 6G دچار افت سرعت و قطعی می‌شوند؟](#p1)
2. [نقش هوش مصنوعی (AI) و عامل‌های هوشمند (AI Agents) در بهبود کیفیت و سرعت اینترنت](#p2)
3. [ارتباط بین‌لایه ای (Cross-Layer Communication) دقیقاً چگونه کار می‌کند؟](#p3)
4. [دیباگ خودکار حین اجرای شبکه (Runtime Auto-Debugging) و آپتایم اسمی ۱۰۰٪](#p4)
5. [معماری دو زبانه Rust + Python (چرا هر دو زبان ضروری هستند؟)](#p5)
6. [معرفی ۸ خطای واقعی شبکه و نحوه ترمیم خودکار آن‌ها](#p6)
7. [نتایج بنچمارک واقعی (مقایسه حالت سنتی و هوشمند)](#p7)
8. [آموزش گام‌به‌گام نصب، اجرا و مشاهده داشبورد زنده NOC](#p8)
9. [امنیت، لایسنس و مالکیت معنوی (`AMISEF`)](#p9)

---

<a id="p1"></a>

### ۱. مقدمه: چرا شبکه‌های سنتی 5G و 6G دچار افت سرعت و قطعی می‌شوند؟

در شبکه‌های مخابراتی نسل پنجم (**5G NR**) و نسل ششم (**6G Sub-THz**)، حتی با وجود پهنای باند عظیم رادیویی، کاربران در عمل با نوسان سرعت، تأخیر ناگهانی (Latency Spike) و قطعی‌های لحظه‌ای روبه‌رو می‌شوند. سه علت ریشه‌ای اصلی وجود دارد:

۱. **جزیره‌ای بودن لایه‌های شبکه (Layer Siloing / سندرم لایه‌های نابینا):**  
   در معماری کلاسیک، هر لایه (`PHY`، `MAC`، `RLC`، `PDCP`، `RRC`، `Transport/MEC`، `Core UPF`) فقط وضعیت داخلی خودش را می‌بیند. برای مثال، وقتی در فرکانس تراهرتز (`140 GHz` در 6G) یک مانع یا باران باعث افت شدید سیگنال در لایه فیزیکی (`L1 PHY`) می‌شود، لایه‌های بالاتر مثل `PDCP` و `Transport` چند ده میلی‌ثانیه بعد (پس از پر شدن صف‌ها و اتلاف بسته‌ها) متوجه بحران می‌شوند. نتیجه؟ پدیده‌ی **Bufferbloat** و سقوط ناگهانی سرعت اینترنت!

۲. **تنظیمات محافظه‌کارانه و ثابت در لینک رادیویی:**  
   الگوریتم‌های قدیمی `OLLA` به دلیل نداشتن پیش‌بینی هوشمند کانال، مدولاسیون (`MCS`) را پایین نگه می‌دارند و بخش بزرگی از ظرفیت واقعی طیف (`256-QAM` در 5G و `1024-QAM` در 6G) هدر می‌رود.

۳. **دیباگ دستی و واکنشی به جای خودترمیمی زنده:**  
   وقتی در حین کار شبکه خطایی مانند قفل شدن پنجره `RLC ARQ`، سیاه‌چاله شدن تونل `UPF` در هسته شبکه یا نوسان حلقه‌های کنترلی رخ می‌دهد، ده‌ها هشدار هم‌زمان در لایه‌های پایین و بالا ثبت می‌شود و سیستم بدون دخالت هوش مصنوعی نمی‌تواند علت ریشه‌ای را سریع پیدا و برطرف کند.

---

<a id="p2"></a>

### ۲. نقش هوش مصنوعی (AI) و عامل‌های هوشمند (AI Agents) در بهبود کیفیت و سرعت اینترنت

پروژه **`5g-6g-ai-agent-fabric`** به‌جای یک مدل تک‌بعدی، از یک **تیم چندعامله (Multi-Agent Swarm)** در پایتون روی یک هسته فوق‌سریع و امن در زبان **Rust** استفاده می‌کند که هر عامل مأموریت تخصصی خود را انجام می‌دهد:

- **`PhyMacOptimizerAgent` (عامل بهینه‌ساز سرعت و طیف رادیویی):**  
  با استفاده از الگوریتم یادگیری تقویتی آنلاین **LinUCB Contextual Bandit** (با `numpy`) و پیش‌بین EWMA روند `SINR`، در هر لحظه بهترین ترکیب **مدولاسیون (`MCS Offset`)**، **زاویه‌دهی هوشمند سطوح بازتابنده (`RIS Beamforming` تا +۱۰.۵ دسی‌بل در 6G)**، **فشرده‌سازی معنایی هوش مصنوعی (`Semantic Compression`)** و **رزرو منابع `URLLC`** را یاد می‌گیرد تا سرعت اینترنت (Goodput) به حداکثر برسد بدون آنکه نرخ خطای بلاک (`BLER`) منفجر شود.
- **`CrossLayerCoordinatorAgent` (عامل هماهنگ‌کننده ارتباط بین‌لایه‌ای):**  
  به‌صورت پیوسته تطابق نرخ بین لایه `PHY`، صف `PDCP` و ترافیک لبه `MEC` را بررسی می‌کند؛ با فعال‌سازی هم‌زمان **Split-Bearer**، **تخلیه بار روی سرور لبه (`MEC Offload`)** و **نشانه گذاری پیش‌گیرانه `ECN`**، از انباشت صف (Bufferbloat) جلوگیری کرده و با تشخیص واریانس نوسانی، ضریب میرایی (`Cross-Layer Damping`) را طوری تنظیم می‌کند که لایه‌ها هرگز با هم تداخل مخرب نداشته باشند.
- **`AutoDebuggerAgent` (عامل دیباگ خودکار خطا در حین اجرا):**  
  تغییرات آماری (`Modified Z-Score / MAD`) و قواعد سلامت هر لایه را پایش می‌کند، علت اصلی خطا را در گراف علیّت بین‌لایه‌ای (`NetworkX Causal Graph`) ردیابی می‌کند، قبل از اعمال اصلاح از وضعیت Rust **اسنپ‌شات اتمیک** می‌گیرد، پچ ترمیمی را اعمال می‌کند، در یک **پنجره قناری (Canary Window)** نتیجه را می‌سنجد و در صورت افت کیفیت، **به‌صورت خودکار Rollback** می‌کند!
- **`SelfHealingGuardianAgent` (عامل نگهبان پایداری و آپتایم اسمی ۱۰۰٪):**  
  مسیرهای افزونه هم‌زمان (`Dual-Cast` و `Make-Before-Break`) را فعال نگه می‌دارد تا در زمان خرابی لینک یا تونل هسته، هیچ قطعی محسوسی به کاربر منتقل نشود.
- **`MetaSupervisorAgent` (عامل ناظر کل و داور ایمنی دیجیتال توئین):**  
  پیشنهادهای تمام عامل‌ها را بر اساس اولویت ایمنی داوری کرده، پیش از ارسال به Rust از فیلتر **Digital Twin (`what_if_verify_action`)** عبور می‌دهد (مثلاً اجازه نمی‌دهد در SINR پایین، MCS خطرناک انتخاب شود) و دستورات نهایی را ارسال می‌کند.

---

<a id="p3"></a>

### ۳. ارتباط بین‌لایه‌ای (Cross-Layer Communication) دقیقاً چگونه کار می‌کند؟

در موتور Rust این پروژه یک **باس معنایی بین‌لایه‌ای (`CrossLayerBus`)** پیاده‌سازی شده است که تمام ۷ لایه را به‌طور مستقیم با تأخیر حدود **۰.۱۴ میلی‌ثانیه** به هم متصل می‌کند:

۱. **ارتباط مستقیم `PHY ← PDCP/MEC`:** به‌محض اینکه لایه فیزیکی نشانه‌های افت سیگنال یا انسداد پرتو را ببیند، پیام `phy_fade_precursor_dual_cast` را مستقیماً به `PDCP` می‌فرستد تا مسیر دوم فوراً آماده شود.  
۲. **ارتباط مستقیم `MAC ← Transport/MEC`:** وقتی اشغال منابع `PRB` از ۸۲٪ عبور کند، سیگنال `mac_congestion_ecn_hint` باعث می‌شود بخشی از ترافیک روی کش لبه (`MEC`) تخلیه شود و فشار به هسته شبکه منتقل نگردد.  
۳. **ارتباط مستقیم `Core UPF ← RRC`:** در صورت اختلال تونل اصلی `UPF`، تغییر مسیر به `Standby UPF` فوراً به لایه `RRC` و `PDCP` اطلاع داده می‌شود تا انسجام نشست کاربر حفظ شود.

به همین دلیل در آزمایش‌ها، شاخص همگام‌سازی بین‌لایه‌ای (**Cross-Layer Sync Score**) از حدود **۳۷.۷٪** (در حالت سنتی) به **۹۶.۱٪** در معماری هوشمند ما ارتقا پیدا می‌کند!

---

<a id="p4"></a>

### ۴. دیباگ خودکار حین اجرای شبکه و مفهوم «آپتایم اسمی ۱۰۰٪»

چطور شبکه هم‌زمان که ترافیک کاربران در جریان است، خودش را دیباگ و ترمیم می‌کند؟ این کار در **دو لایه زمانی (Two-Tier Closed Loop)** انجام می‌شود:

- **سطح صفر (`Tier-0 Rust ReflexGuard` — واکنش زیر ۵۰ میکروثانیه در مسیر داده):**  
  داخل هسته Rust، یک گارد واکنشی فوق‌سریع قرار دارد. به‌محض بروز خطای بحرانی (مثل سیاه‌چاله شدن تونل اصلی `UPF` یا انسداد ناگهانی لینک `Sub-THz`)، همان لحظه مسیر جایگزین (`Standby UPF`، `RIS Reroute` یا `ECN Clamp`) را در مسیر انتقال داده فعال می‌کند تا جریان بسته‌ها قطع نشود.
- **سطح یک (`Tier-1 Python AutoDebuggerAgent` — ریشه‌یابی علیّتی و ترمیم ریشه خطا):**  
  خطای ریشه‌ای همچنان ثبت باقی می‌ماند تا عامل دیباگر پایتون با پیمایش گراف علیّت (`phy -> mac -> rlc -> pdcp -> transport_mec -> core_upf -> app_qoe`) خطای اصلی را از علائم ثانویه تمیز دهد (مثلاً تشخیص دهد پر شدن صف `PDCP` ناشی از خرابی `L1 PHY` بوده نه خود `PDCP`!)، نسخه پشتیبان (`SnapshotConfig`) بگیرد، دستور ترمیم ریشه‌ای بفرستد و پس از تأیید در پنجره **Canary** گزارش کامل حادثه (Incident Report) تولید کند.

> **توضیح شفاف درباره «آپتایم ۱۰۰٪ اسمی (Nominal 100% Uptime)»:**  
> در این شبیه‌سازی مهندسی، هر تیک زمانی که نرخ تحویل بسته زیر `88%` برود یا تأخیر سرتاسری از `90 ms` عبور کند یا پهنای باند زیر حداقل مجاز سقوط کند، به عنوان «قطعی سرویس (Outage Tick)» شمارش می‌شود. ترکیب گارد لحظه‌ای Tier-0 در Rust و دیباگر خودکار Tier-1 در Python باعث می‌شود در زمان وقوع خطاهای تزریق‌شده، سرویس کاربر دچار سیاهی و قطعی نشود و **آپتایم مؤثر اسمی ۱۰۰.۰۰۰٪ (۰ تیک قطعی)** ثبت گردد؛ در عین حال افت لحظه‌ای سیگنال فیزیکی همچنان صادقانه ثبت شده و توسط مسیرهای افزونه جذب می‌شود.

---

<a id="p5"></a>

### ۵. معماری دو زبانه Rust + Python (چرا هر دو زبان؟)

انتخاب هم‌زمان **Rust** و **Python** دقیقاً بر اساس نیاز واقعی شبکه‌های نسل جدید انجام شده است:

- **بخش Rust (`#![forbid(unsafe_code)]`):**  
  پردازش مسیر داده، شبیه‌سازی دقیق فیزیک `5G NR` و `6G Sub-THz`، صف‌های `RLC/PDCP`، سوئیچینگ `UPF`، ثبت وقایع رمزنگاری‌شده با **`BLAKE3`**، گارد واکنشی Tier-0، سرور **Axum HTTP/SSE** برای داشبورد وب زنده NOC و سوکت سریع **TCP NDJSON IPC** همگی با Rust نوشته شده‌اند تا حداکثر سرعت، صفر باگ حافظه و پایداری قطعی داشته باشند.
- **بخش Python (`agentic_fabric`):**  
  مغز هوش مصنوعی شامل **LinUCB Bandit (`numpy`)**، **گراف علیّت (`networkx`)**، **تشخیص ناهنجاری آماری (`Modified Z-Score`)**، **باس ارتباطی چندعامله** و **کنترل‌کننده Canary/Rollback** با پایتون توسعه یافته است و از طریق کانال بی‌درنگ TCP NDJSON به Rust متصل می‌شود.

---

<a id="p6"></a>

### ۶. معرفی ۸ خطای واقعی شبکه و نحوه ترمیم خودکار آن‌ها

۱. **`sub_thz_beam_blockage` (لایه PHY):** افت شدید ۱۸ دسی‌بلی سیگنال در فرکانس تراهرتز ← تغییر فاز فوری آرایه RIS و فعال‌سازی مسیر دوگانه Dual-Cast.  
۲. **`prb_contention_storm` (لایه MAC):** هجوم ترافیک و اشباع بلوک‌های رادیویی علیه سرویس‌های حساس ← ایزوله‌سازی و رزرو ۴۵٪ منابع برای اسلایس URLLC.  
۳. **`rlc_arq_window_stall` (لایه RLC):** قفل شدن پنجره ارسال مجدد ARQ و پرش تأخیر ← تخلیه و همگام‌سازی فوری پنجره RLC (`FlushAndResetRlc`).  
۴. **`pdcp_bufferbloat_overflow` (لایه PDCP):** سرریز بافر و افت بسته‌های انتهایی ← فعال‌سازی Split-Bearer و کنترل فشار ECN.  
۵. **`rrc_handover_ping_pong` (لایه RRC):** جابه‌جایی مکرر و مخرب بین دکل‌ها ← قفل هیسترزیس روی ۵.۵ دسی‌بل + هنداوور بدون قطعی (`Make-Before-Break`).  
۶. **`mec_backhaul_congestion` (لایه Transport/MEC):** گلوگاه لینک پشتی به هسته ← انتقال ۷۸٪ جریان ترافیک به سرور کش لبه (MEC).  
۷. **`upf_tunnel_blackhole` (لایه Core UPF):** قطع کامل و بی‌صدای تونل اصلی GTP-U/N3 ← سوئیچ آنی بدون قطعی به تونل رزرو Standby و بازسازی تونل اصلی.  
۸. **`cross_layer_feedback_oscillation` (حلقه بین‌لایه‌ای):** نوسان مخرب بین تنظیمات توان/MCS و صف MAC ← تشخیص واریانس و اعمال ضریب میرایی `0.94`.

---

<a id="p7"></a>

### ۷. نتایج بنچمارک واقعی (مقایسه حالت سنتی و هوشمند)

در تست سرتاسری واقعی بین موتور **Rust** و عامل‌های هوشمند **Python** با سناریوی یکسان تزریق هر ۸ خطا:

| نسل شبکه | حالت اجرا | میانگین سرعت مؤثر (Goodput) | میانگین تأخیر | همگام‌سازی لایه‌ها | آپتایم اسمی | تعداد تیک قطعی | خطاهای ترمیم‌شده |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **5G NR** | سنتی جزیره‌ای (بدون AI) | `994.3 Mbps` | `19.75 ms` | `37.7%` | `80.000%` | `32 از 160` | — |
| **5G NR** | **هوشمند Rust + Python AI** | **`2,514.2 Mbps` (۲.۵۳ برابر)** | **`4.56 ms` (۷۶.۹٪ کاهش)** | **`96.1%`** | **`100.000%`** | **`0 از 160`** | **`8 / 8`** |
| **6G Sub-THz** | سنتی جزیره‌ای (بدون AI) | `18,144.4 Mbps` | `16.98 ms` | `37.7%` | `80.000%` | `32 از 160` | — |
| **6G Sub-THz** | **هوشمند Rust + Python AI** | **`45,271.9 Mbps` (۲.۵۰ برابر)** | **`2.02 ms` (۸۸.۱٪ کاهش)** | **`96.1%`** | **`100.000%`** | **`0 از 160`** | **`8 / 8`** |

---

<a id="p8"></a>

### ۸. آموزش گام‌به‌گام نصب، اجرا و مشاهده داشبورد زنده NOC

#### پیش‌نیازها
- **Rust** نسخه `1.85` به بالا (`cargo`, `rustc`)
- **Python** نسخه `3.11` به بالا (`numpy`, `networkx`, `PyYAML`)

#### ۱) کامپایل هسته Rust و نصب پکیج پایتون
```bash
git clone https://github.com/AMISEF/5g-6g-ai-agent-fabric.git
cd 5g-6g-ai-agent-fabric

cargo build --release
pip install -e ".[dev]"
```

#### ۲) اجرای نمایش کامل سرتاسری (Rust + Python AI Agents)
```bash
PYTHONPATH=python python -m agentic_fabric.cli e2e-showcase
```

#### ۳) اجرای آزمایشگاه دیباگ خودکار و مشاهده گزارش‌های RCA
```bash
PYTHONPATH=python python -m agentic_fabric.cli stress-debug --gen 6g
```

#### ۴) اجرای زنده شبکه + داشبورد وب NOC + اتصال عامل‌های هوشمند
ترمینال اول — راه‌اندازی هسته Rust و داشبورد وب در آدرس `http://127.0.0.1:8080`:
```bash
cargo run --release -- serve --gen 6g --http-addr 127.0.0.1:8080 --ipc-addr 127.0.0.1:9500 --tick-ms 150 --external-ai
```
ترمینال دوم — اتصال عامل‌های هوشمند پایتون به سوکت IPC:
```bash
PYTHONPATH=python python -m agentic_fabric.cli attach --ipc 127.0.0.1:9500
```
حالا آدرس **`http://127.0.0.1:8080`** را در مرورگر باز کنید؛ می‌توانید به‌صورت زنده حالت **AI Agents ON** را با **Baseline Siloed** مقایسه کنید، هر یک از ۸ خطا را تزریق نمایید و نحوه ریشه‌یابی، ارسال پیام بین لایه‌ها و ترمیم خودکار را تماشا کنید!

#### ۵) اجرای تمام تست‌ها و بررسی کیفیت کد
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
PYTHONPATH=python python -m unittest discover -s python/tests -v
```

---

<a id="p9"></a>

### ۹. امنیت، لایسنس و مالکیت معنوی (`AMISEF`)

- **سازنده، توسعه‌دهنده و دارنده حق کپی‌رایت:** **AMISEF** (`amisef.studio@gmail.com`)
- **لایسنس:** منتشر شده تحت **لایسنس MIT** — `Copyright (c) 2026 AMISEF` (فایل [LICENSE](LICENSE))
- **سیاست امنیتی:** در فایل [SECURITY.md](SECURITY.md) جزئیات کامل ایمنی حافظه (`#![forbid(unsafe_code)]`)، محدودسازی اجباری پارامترهای مخابراتی، اعتبارسنجی Digital Twin، ردیابی تغییرناپذیر **`BLAKE3`** و نحوه گزارش آسیب‌پذیری‌ها ثبت شده است.

</div>
