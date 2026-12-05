"""PhyMacOptimizerAgent: Online LinUCB Contextual Bandit + EWMA SINR Forecaster.

Dynamically optimizes MCS offset, 6G RIS phase beamforming, URLLC PRB reservations,
and semantic compression to maximize Mbps/Gbps goodput and minimize latency.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

import numpy as np

from ..bus import AgentMessageBus
from ..models import (
    ActionCommand,
    AgentMessage,
    AgentProposal,
    CrossLayerTelemetry,
    act_set_mcs_offset,
    act_set_ris_steering,
    act_set_semantic_compression,
    act_set_urllc_prb_reserve,
)

# Discrete arms: (mcs_offset, target_ris_fraction_of_max, semantic_boost)
_ARMS: list[tuple[int, float, float]] = [
    (-1, 0.55, 1.15),
    (0, 0.65, 1.22),
    (1, 0.78, 1.30),
    (2, 0.88, 1.38),
    (2, 0.96, 1.46),
    (3, 0.98, 1.52),
]


class PhyMacOptimizerAgent:
    """Contextual Bandit (LinUCB) + Predictive SINR agent for L1 PHY and L2 MAC."""

    AGENT_ID = "phy-mac-optimizer"

    def __init__(self, bus: AgentMessageBus, alpha: float = 0.35) -> None:
        self.bus = bus
        self.alpha = alpha
        self.dim = 6
        self.n_arms = len(_ARMS)
        # Per-arm ridge regression matrices A_a and vectors b_a
        self._a = [np.eye(self.dim, dtype=np.float64) for _ in range(self.n_arms)]
        self._b = [np.zeros(self.dim, dtype=np.float64) for _ in range(self.n_arms)]
        self._sinr_ewma: float | None = None
        self._last_ctx: np.ndarray | None = None
        self._last_arm: int | None = None
        self._prev_goodput: float | None = None

    def _build_context(self, telemetry: CrossLayerTelemetry) -> tuple[np.ndarray, float]:
        sinr = telemetry.layers.phy_sinr_db
        if self._sinr_ewma is None:
            self._sinr_ewma = sinr
        slope = sinr - self._sinr_ewma
        self._sinr_ewma = 0.7 * self._sinr_ewma + 0.3 * sinr

        is_6g = 1.0 if telemetry.generation == "six_g" else 0.0
        ctx = np.array(
            [
                1.0,
                np.clip(sinr / 30.0, -0.2, 1.3),
                np.clip(slope / 6.0, -1.0, 1.0),
                np.clip(telemetry.layers.phy_bler * 5.0, 0.0, 1.5),
                np.clip(telemetry.layers.mac_prb_utilization, 0.0, 1.0),
                is_6g,
            ],
            dtype=np.float64,
        )
        return ctx, slope

    def _update_bandit(self, telemetry: CrossLayerTelemetry) -> None:
        if self._last_ctx is None or self._last_arm is None or self._prev_goodput is None:
            return
        scale = 18000.0 if telemetry.generation == "six_g" else 2000.0
        goodput_norm = telemetry.kpis.effective_goodput_mbps / scale
        bler_pen = telemetry.layers.phy_bler * 2.4
        lat_pen = np.clip(telemetry.kpis.e2e_latency_ms / 40.0, 0.0, 1.5)
        reward = float(np.clip(goodput_norm - bler_pen - 0.35 * lat_pen, -1.0, 2.0))

        arm = self._last_arm
        x = self._last_ctx
        self._a[arm] += np.outer(x, x)
        self._b[arm] += reward * x

    def step(self, telemetry: CrossLayerTelemetry) -> list[AgentProposal]:
        self._update_bandit(telemetry)
        ctx, sinr_slope = self._build_context(telemetry)

        # Predict fade precursor and broadcast on multi-agent bus
        if sinr_slope < -2.0 or telemetry.layers.phy_bler > 0.08:
            self.bus.publish(
                AgentMessage(
                    tick=telemetry.tick,
                    topic="phy.prediction",
                    sender=self.AGENT_ID,
                    payload={
                        "sinr_db": telemetry.layers.phy_sinr_db,
                        "sinr_slope": round(sinr_slope, 3),
                        "bler": telemetry.layers.phy_bler,
                    },
                )
            )

        best_arm = 1
        best_ucb = -1e9
        for i in range(self.n_arms):
            a_inv = np.linalg.inv(self._a[i])
            theta = a_inv @ self._b[i]
            exploit = float(theta @ ctx)
            explore = float(self.alpha * np.sqrt(ctx @ a_inv @ ctx))
            ucb = exploit + explore
            if ucb > best_ucb:
                best_ucb = ucb
                best_arm = i

        # Safety guardrail: avoid overly aggressive MCS when SINR is severely degraded
        if telemetry.layers.phy_sinr_db < 13.5 or telemetry.layers.phy_bler > 0.10:
            best_arm = min(best_arm, 1)

        self._last_ctx = ctx
        self._last_arm = best_arm
        self._prev_goodput = telemetry.kpis.effective_goodput_mbps

        mcs_offset, ris_frac, sem_base = _ARMS[best_arm]
        max_ris = 10.5 if telemetry.generation == "six_g" else 4.2
        max_sem = 1.60 if telemetry.generation == "six_g" else 1.24
        target_ris = round(max_ris * ris_frac, 2)
        target_sem = round(min(max_sem, sem_base if telemetry.generation == "six_g" else 1.18), 2)

        proposals: list[AgentProposal] = []

        if abs(telemetry.config.mcs_offset - mcs_offset) >= 1:
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=40,
                    domain_key="phy_mcs",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason=f"LinUCB arm #{best_arm} optimal MCS offset under SINR {telemetry.layers.phy_sinr_db:.1f} dB",
                        action=act_set_mcs_offset(mcs_offset),
                    ),
                )
            )

        if abs(telemetry.config.ris_steering_gain_db - target_ris) > 0.6:
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=45,
                    domain_key="phy_ris",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Adaptive RIS coherent beamforming steering",
                        action=act_set_ris_steering(target_ris),
                    ),
                )
            )

        if abs(telemetry.config.semantic_compression_ratio - target_sem) > 0.04:
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=38,
                    domain_key="phy_semantic",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="AI semantic payload compression boosting effective goodput",
                        action=act_set_semantic_compression(target_sem),
                    ),
                )
            )

        target_urllc = 0.42 if telemetry.layers.mac_prb_utilization > 0.85 else 0.30
        if abs(telemetry.config.urllc_prb_reserve_ratio - target_urllc) > 0.04:
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=50,
                    domain_key="mac_prb",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Dynamic URLLC/6QI PRB isolation reservation",
                        action=act_set_urllc_prb_reserve(target_urllc),
                    ),
                )
            )

        return proposals
