#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use fabric_bridge::{build_router, BridgeState};
use fabric_engine::{run_ab_benchmark, NetworkEngine};
use fabric_types::{
    ActionBatch, ActionCommand, ControlAction, CrossLayerTelemetry, FaultType, OperatingMode,
    RadioGeneration,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[test]
fn deterministic_ab_benchmark_validates_all_gains() {
    let cmp_5g = run_ab_benchmark(RadioGeneration::FiveG, 200, 99);
    let cmp_6g = run_ab_benchmark(RadioGeneration::SixG, 200, 99);

    assert!(cmp_5g.goodput_speedup_factor > 1.35);
    assert!(cmp_5g.latency_reduction_pct > 40.0);
    assert!(cmp_5g.agentic.nominal_uptime_pct >= 99.999);
    assert!(cmp_5g.baseline.outage_ticks > 0);

    assert!(cmp_6g.goodput_speedup_factor > 1.45);
    assert!(cmp_6g.latency_reduction_pct > 45.0);
    assert!(cmp_6g.agentic.nominal_uptime_pct >= 99.999);
    assert!(cmp_6g.agentic.avg_cross_layer_sync_score > 0.85);
}

#[tokio::test]
async fn axum_api_handles_fault_injection_actions_and_rollback() {
    let engine = NetworkEngine::new(
        RadioGeneration::SixG,
        OperatingMode::AgenticCrossLayer,
        42,
        false,
    );
    let state = BridgeState::new(engine);
    let app = build_router(state.clone());

    // Step once via POST /api/v1/tick
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tick")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Inject UPF blackhole fault
    let inject_body = serde_json::json!({
        "fault_type": "upf_tunnel_blackhole",
        "severity": 1.0
    })
    .to_string();
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/faults/inject")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(inject_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step once: Tier-0 ReflexGuard should protect continuity -> 100% nominal uptime!
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tick")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let frame: CrossLayerTelemetry = serde_json::from_slice(&bytes).unwrap();
    assert!(frame.tier0_reflex_triggered);
    assert!(!frame.outage_this_tick);
    assert!((frame.kpis.nominal_uptime_pct - 100.0).abs() < 1e-6);
    assert_eq!(frame.active_faults.len(), 1);
    assert!(frame.active_faults[0].reflex_mitigated);

    // Submit external Tier-1 AI action to snapshot + resolve the fault
    let batch = ActionBatch {
        commands: vec![
            ActionCommand {
                agent_id: "auto-debugger".to_owned(),
                reason: "Snapshot pre-patch".to_owned(),
                action: ControlAction::SnapshotConfig {
                    label: "pre-heal".to_owned(),
                },
            },
            ActionCommand {
                agent_id: "auto-debugger".to_owned(),
                reason: "Causal RCA isolated UPF blackhole".to_owned(),
                action: ControlAction::ResolveFault {
                    fault_type: FaultType::UpfTunnelBlackhole,
                    remediation_note: "primary N3 tunnel repaired".to_owned(),
                },
            },
        ],
    };
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/actions")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(
                    serde_json::to_string(&batch).unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step again and confirm fault is cleared
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tick")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let frame2: CrossLayerTelemetry = serde_json::from_slice(&bytes).unwrap();
    assert!(frame2.active_faults.is_empty());
    assert!(frame2.layers.upf_primary_healthy);

    // Rollback snapshot works
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/rollback")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
