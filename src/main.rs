#![forbid(unsafe_code)]

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use fabric_bridge::{build_router, run_tcp_ipc_server, spawn_tick_loop, BridgeState};
use fabric_engine::{run_ab_benchmark, NetworkEngine};
use fabric_types::{BenchmarkComparison, FaultType, OperatingMode, RadioGeneration};
use tokio::net::TcpListener;
use tracing::info;

#[derive(Debug, Parser)]
#[command(
    name = "agentic-fabric",
    version,
    author = "AMISEF <amisef.studio@gmail.com>",
    about = "AI & Multi-Agent 5G/6G Cross-Layer Optimization, Auto-Debugging & Nominal 100% Uptime Fabric"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum GenArg {
    #[value(name = "5g")]
    FiveG,
    #[value(name = "6g")]
    SixG,
    Both,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ModeArg {
    Baseline,
    Agentic,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Start the live Rust 5G/6G NetworkEngine, Axum Web NOC Dashboard, and Python TCP IPC Bridge.
    Serve {
        #[arg(long, value_enum, default_value_t = GenArg::SixG)]
        gen: GenArg,
        #[arg(long, value_enum, default_value_t = ModeArg::Agentic)]
        mode: ModeArg,
        #[arg(long, default_value = "127.0.0.1:8080")]
        http_addr: String,
        #[arg(long, default_value = "127.0.0.1:9500")]
        ipc_addr: String,
        /// Tick interval in milliseconds (0 disables timer so Python/HTTP drives ticks on demand).
        #[arg(long, default_value_t = 100)]
        tick_ms: u64,
        /// Disable Rust built-in Tier-1 stabilizer when external Python Multi-Agent Swarm drives Tier-1.
        #[arg(long, default_value_t = false)]
        external_ai: bool,
        #[arg(long, default_value_t = 2026)]
        seed: u64,
    },
    /// Run deterministic A/B benchmarks comparing Baseline Siloed vs Agentic Cross-Layer AI.
    Benchmark {
        #[arg(long, value_enum, default_value_t = GenArg::Both)]
        gen: GenArg,
        #[arg(long, default_value_t = 300)]
        ticks: u64,
        #[arg(long, default_value_t = 2026)]
        seed: u64,
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Run a live terminal demonstration across all 8 faults for both 5G NR and 6G Sub-THz.
    Demo,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Serve {
            gen,
            mode,
            http_addr,
            ipc_addr,
            tick_ms,
            external_ai,
            seed,
        } => {
            let radio_gen = match gen {
                GenArg::FiveG => RadioGeneration::FiveG,
                GenArg::SixG | GenArg::Both => RadioGeneration::SixG,
            };
            let op_mode = match mode {
                ModeArg::Baseline => OperatingMode::BaselineSiloed,
                ModeArg::Agentic => OperatingMode::AgenticCrossLayer,
            };

            let engine = NetworkEngine::new(radio_gen, op_mode, seed, !external_ai);
            let state = BridgeState::new(engine);

            let http_listener = TcpListener::bind(&http_addr).await?;
            let actual_http = http_listener.local_addr()?;
            let ipc_listener = TcpListener::bind(&ipc_addr).await?;
            let actual_ipc = ipc_listener.local_addr()?;

            // Emit machine-parseable readiness line on stdout for Python orchestrators.
            println!("READY http={actual_http} ipc={actual_ipc}");
            info!("Web NOC Dashboard: http://{actual_http}");
            info!("Python TCP NDJSON IPC: {actual_ipc} (external_ai={external_ai})");

            if tick_ms > 0 {
                let _ticker = spawn_tick_loop(state.clone(), tick_ms);
            }

            let ipc_state = state.clone();
            tokio::spawn(async move {
                if let Err(err) = run_tcp_ipc_server(ipc_listener, ipc_state).await {
                    tracing::error!("TCP IPC server terminated: {err}");
                }
            });

            let router = build_router(state);
            axum::serve(http_listener, router).await?;
        }
        Commands::Benchmark {
            gen,
            ticks,
            seed,
            json,
        } => {
            let results = collect_benchmarks(gen, ticks, seed);
            if json {
                println!("{}", serde_json::to_string_pretty(&results)?);
            } else {
                for cmp in &results {
                    print_comparison(cmp);
                }
            }
        }
        Commands::Demo => {
            run_terminal_demo()?;
        }
    }

    Ok(())
}

fn collect_benchmarks(gen: GenArg, ticks: u64, seed: u64) -> Vec<BenchmarkComparison> {
    match gen {
        GenArg::FiveG => vec![run_ab_benchmark(RadioGeneration::FiveG, ticks, seed)],
        GenArg::SixG => vec![run_ab_benchmark(RadioGeneration::SixG, ticks, seed)],
        GenArg::Both => vec![
            run_ab_benchmark(RadioGeneration::FiveG, ticks, seed),
            run_ab_benchmark(RadioGeneration::SixG, ticks, seed),
        ],
    }
}

fn print_comparison(cmp: &BenchmarkComparison) {
    println!(
        "\n=== A/B Benchmark: {} ({} ticks) ===",
        cmp.generation, cmp.baseline.ticks
    );
    println!(
        "  Baseline Siloed   | Goodput: {:8.1} Mbps | Avg Lat: {:6.2} ms | P99: {:6.2} ms | Sync: {:5.1}% | Uptime: {:7.3}% ({} outages)",
        cmp.baseline.avg_effective_goodput_mbps,
        cmp.baseline.avg_latency_ms,
        cmp.baseline.p99_latency_ms,
        cmp.baseline.avg_cross_layer_sync_score * 100.0,
        cmp.baseline.nominal_uptime_pct,
        cmp.baseline.outage_ticks,
    );
    println!(
        "  Agentic AI Fabric | Goodput: {:8.1} Mbps | Avg Lat: {:6.2} ms | P99: {:6.2} ms | Sync: {:5.1}% | Uptime: {:7.3}% ({} outages)",
        cmp.agentic.avg_effective_goodput_mbps,
        cmp.agentic.avg_latency_ms,
        cmp.agentic.p99_latency_ms,
        cmp.agentic.avg_cross_layer_sync_score * 100.0,
        cmp.agentic.nominal_uptime_pct,
        cmp.agentic.outage_ticks,
    );
    println!(
        "  Improvements      | Speedup: {:.2}x | Latency Reduction: {:.1}% | Cross-Layer Sync Gain: +{:.1}% | Uptime Gain: +{:.3} pp | Faults Healed: {}/{}",
        cmp.goodput_speedup_factor,
        cmp.latency_reduction_pct,
        cmp.sync_improvement_pct,
        cmp.uptime_gain_pct_points,
        cmp.agentic.faults_healed,
        cmp.agentic.faults_injected,
    );
}

fn run_terminal_demo() -> Result<()> {
    println!("5G/6G AI Agent Cross-Layer Fabric — Live Demo (Copyright (c) 2026 AMISEF)");
    println!("Testing all 8 runtime faults across 5G NR and 6G Sub-THz...\n");
    for gen in [RadioGeneration::FiveG, RadioGeneration::SixG] {
        let mut engine = NetworkEngine::new(gen, OperatingMode::AgenticCrossLayer, 2026, true);
        for ft in FaultType::all() {
            engine.inject_fault(ft, 1.0);
            for _ in 0..4 {
                let frame = engine.step();
                if frame.tier0_reflex_triggered {
                    println!(
                        "[{gen} T{:02}] Tier-0 Reflex Guard protected {ft} -> PDR {:.2}%, Uptime {:.3}%",
                        frame.tick,
                        frame.kpis.packet_delivery_ratio * 100.0,
                        frame.kpis.nominal_uptime_pct,
                    );
                }
            }
        }
        let sum = engine.summarize();
        println!(
            "\nSummary [{gen}]: Avg Goodput {:.1} Mbps | Avg Latency {:.2} ms | Sync {:.1}% | Nominal Uptime {:.3}% | Healed {}/{}\n",
            sum.avg_effective_goodput_mbps,
            sum.avg_latency_ms,
            sum.avg_cross_layer_sync_score * 100.0,
            sum.nominal_uptime_pct,
            sum.faults_healed,
            sum.faults_injected
        );
    }
    Ok(())
}
