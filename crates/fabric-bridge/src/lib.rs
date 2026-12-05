#![forbid(unsafe_code)]

use axum::{
    extract::State,
    http::StatusCode,
    response::{
        sse::{Event, KeepAlive, Sse},
        Html, IntoResponse,
    },
    routing::{get, post},
    Json, Router,
};
use fabric_engine::NetworkEngine;
use fabric_types::{ActionBatch, CrossLayerTelemetry, FaultType, OperatingMode};
use serde::{Deserialize, Serialize};
use std::{convert::Infallible, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::{broadcast, RwLock},
};
use tokio_stream::{wrappers::BroadcastStream, StreamExt};
use tracing::{info, warn};

const DASHBOARD_HTML: &str = include_str!("../assets/dashboard.html");

/// Shared thread-safe state bridging the NetworkEngine, Axum HTTP/SSE UI, and TCP IPC clients.
#[derive(Clone, Debug)]
pub struct BridgeState {
    pub engine: Arc<RwLock<NetworkEngine>>,
    pub tx: broadcast::Sender<CrossLayerTelemetry>,
}

impl BridgeState {
    /// Wraps a `NetworkEngine` into a shareable `BridgeState`.
    #[must_use]
    pub fn new(engine: NetworkEngine) -> Self {
        let (tx, _) = broadcast::channel(256);
        Self {
            engine: Arc::new(RwLock::new(engine)),
            tx,
        }
    }

    /// Advances one simulation tick, broadcasts telemetry, and returns the emitted frame.
    pub async fn step_and_broadcast(&self) -> CrossLayerTelemetry {
        let frame = {
            let mut guard = self.engine.write().await;
            guard.step()
        };
        let _ = self.tx.send(frame.clone());
        frame
    }
}

/// Request body for fault injection endpoint.
#[derive(Debug, Deserialize)]
pub struct InjectFaultRequest {
    pub fault_type: FaultType,
    #[serde(default = "default_severity")]
    pub severity: f64,
}

const fn default_severity() -> f64 {
    1.0
}

/// Request body for mode switching endpoint.
#[derive(Debug, Deserialize)]
pub struct SetModeRequest {
    pub mode: OperatingMode,
}

/// Inbound JSON-Line IPC envelope accepted over TCP from Python AI Agents.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcInboundMessage {
    Actions {
        commands: Vec<fabric_types::ActionCommand>,
    },
    InjectFault {
        fault_type: FaultType,
        #[serde(default = "default_severity")]
        severity: f64,
    },
    ClearFaults,
    SetMode {
        mode: OperatingMode,
    },
    Rollback {
        actor: String,
        reason: String,
    },
    StepOnce,
}

#[derive(Debug, Serialize)]
struct OkStatus {
    status: &'static str,
}

/// Builds the Axum router serving the live NOC dashboard, REST control endpoints, and SSE stream.
pub fn build_router(state: BridgeState) -> Router {
    Router::new()
        .route("/", get(serve_dashboard))
        .route("/health", get(health))
        .route("/api/v1/state", get(get_state))
        .route("/api/v1/history", get(get_history))
        .route("/api/v1/summary", get(get_summary))
        .route("/api/v1/stream", get(stream_telemetry))
        .route("/api/v1/actions", post(post_actions))
        .route("/api/v1/faults/inject", post(post_inject_fault))
        .route("/api/v1/faults/clear", post(post_clear_faults))
        .route("/api/v1/mode", post(post_mode))
        .route("/api/v1/rollback", post(post_rollback))
        .route("/api/v1/tick", post(post_tick))
        .with_state(state)
}

async fn serve_dashboard() -> Html<&'static str> {
    Html(DASHBOARD_HTML)
}

async fn health(State(state): State<BridgeState>) -> impl IntoResponse {
    let guard = state.engine.read().await;
    Json(serde_json::json!({
        "status": "ok",
        "author": "AMISEF",
        "generation": guard.generation(),
        "mode": guard.mode(),
    }))
}

async fn get_state(State(state): State<BridgeState>) -> impl IntoResponse {
    let guard = state.engine.read().await;
    match guard.latest_telemetry() {
        Some(frame) => (StatusCode::OK, Json(serde_json::json!(frame))).into_response(),
        None => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "initializing" })),
        )
            .into_response(),
    }
}

async fn get_history(State(state): State<BridgeState>) -> impl IntoResponse {
    let guard = state.engine.read().await;
    Json(guard.history())
}

async fn get_summary(State(state): State<BridgeState>) -> impl IntoResponse {
    let guard = state.engine.read().await;
    Json(guard.summarize())
}

async fn stream_telemetry(
    State(state): State<BridgeState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|item| match item {
        Ok(frame) => serde_json::to_string(&frame)
            .ok()
            .map(|json| Ok(Event::default().data(json))),
        Err(_) => None,
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

async fn post_actions(
    State(state): State<BridgeState>,
    Json(batch): Json<ActionBatch>,
) -> impl IntoResponse {
    let count = batch.commands.len();
    let mut guard = state.engine.write().await;
    guard.enqueue_commands(batch.commands);
    Json(serde_json::json!({ "queued": count }))
}

async fn post_inject_fault(
    State(state): State<BridgeState>,
    Json(req): Json<InjectFaultRequest>,
) -> impl IntoResponse {
    let mut guard = state.engine.write().await;
    guard.inject_fault(req.fault_type, req.severity);
    Json(OkStatus { status: "injected" })
}

async fn post_clear_faults(State(state): State<BridgeState>) -> impl IntoResponse {
    let mut guard = state.engine.write().await;
    guard.clear_faults();
    Json(OkStatus { status: "cleared" })
}

async fn post_mode(
    State(state): State<BridgeState>,
    Json(req): Json<SetModeRequest>,
) -> impl IntoResponse {
    let mut guard = state.engine.write().await;
    guard.set_mode(req.mode);
    Json(OkStatus { status: "updated" })
}

async fn post_rollback(State(state): State<BridgeState>) -> impl IntoResponse {
    let mut guard = state.engine.write().await;
    match guard.rollback_config("operator", "manual-http-rollback") {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "rolled_back" })),
        ),
        Err(e) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": e.to_string() })),
        ),
    }
}

async fn post_tick(State(state): State<BridgeState>) -> impl IntoResponse {
    let frame = state.step_and_broadcast().await;
    Json(frame)
}

/// Runs the bidirectional TCP NDJSON IPC server used by the Python Multi-Agent Swarm.
pub async fn run_tcp_ipc_server(listener: TcpListener, state: BridgeState) -> std::io::Result<()> {
    let local_addr = listener.local_addr()?;
    info!("Rust-Python TCP NDJSON IPC listening on {local_addr}");
    loop {
        let (stream, peer) = listener.accept().await?;
        let client_state = state.clone();
        tokio::spawn(async move {
            if let Err(err) = handle_ipc_client(stream, client_state).await {
                warn!("IPC client {peer} disconnected: {err}");
            }
        });
    }
}

async fn handle_ipc_client(stream: TcpStream, state: BridgeState) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let (read_half, mut write_half) = stream.into_split();
    let mut rx = state.tx.subscribe();

    // Send latest frame immediately upon connection if one already exists.
    {
        let guard = state.engine.read().await;
        if let Some(latest) = guard.latest_telemetry() {
            if let Ok(line) = serde_json::to_string(latest) {
                write_half.write_all(line.as_bytes()).await?;
                write_half.write_all(b"\n").await?;
                write_half.flush().await?;
            }
        }
    }

    let writer_task = tokio::spawn(async move {
        while let Ok(frame) = rx.recv().await {
            if let Ok(line) = serde_json::to_string(&frame) {
                if write_half.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
                if write_half.write_all(b"\n").await.is_err() {
                    break;
                }
                if write_half.flush().await.is_err() {
                    break;
                }
            }
        }
    });

    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    while reader.read_line(&mut line).await? > 0 {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            match serde_json::from_str::<IpcInboundMessage>(trimmed) {
                Ok(msg) => dispatch_ipc_message(&state, msg).await,
                Err(err) => warn!("Ignored invalid IPC JSON message: {err}"),
            }
        }
        line.clear();
    }

    writer_task.abort();
    Ok(())
}

async fn dispatch_ipc_message(state: &BridgeState, msg: IpcInboundMessage) {
    match msg {
        IpcInboundMessage::Actions { commands } => {
            let mut guard = state.engine.write().await;
            guard.enqueue_commands(commands);
        }
        IpcInboundMessage::InjectFault {
            fault_type,
            severity,
        } => {
            let mut guard = state.engine.write().await;
            guard.inject_fault(fault_type, severity);
        }
        IpcInboundMessage::ClearFaults => {
            let mut guard = state.engine.write().await;
            guard.clear_faults();
        }
        IpcInboundMessage::SetMode { mode } => {
            let mut guard = state.engine.write().await;
            guard.set_mode(mode);
        }
        IpcInboundMessage::Rollback { actor, reason } => {
            let mut guard = state.engine.write().await;
            let _ = guard.rollback_config(&actor, &reason);
        }
        IpcInboundMessage::StepOnce => {
            let _ = state.step_and_broadcast().await;
        }
    }
}

/// Spawns the periodic engine tick loop when `tick_ms > 0`.
pub fn spawn_tick_loop(state: BridgeState, tick_ms: u64) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(tick_ms.max(5)));
        loop {
            interval.tick().await;
            let _ = state.step_and_broadcast().await;
        }
    })
}
