"""CrossLayerCoordinatorAgent: Eliminates layer silos, bufferbloat, and loop oscillation.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

from collections import deque

import numpy as np

from ..bus import AgentMessageBus
from ..models import (
    ActionCommand,
    AgentMessage,
    AgentProposal,
    CrossLayerTelemetry,
    act_set_cross_layer_damping,
    act_set_pdcp_split_and_mec,
    act_set_rrc_hysteresis,
)


class CrossLayerCoordinatorAgent:
    """Bridges L1 PHY/MAC state directly with PDCP, RRC, Transport/MEC, and Core UPF."""

    AGENT_ID = "cross-layer-coordinator"

    def __init__(self, bus: AgentMessageBus) -> None:
        self.bus = bus
        self._sinr_window: deque[float] = deque(maxlen=8)
        self._phy_fade_alert_tick: int = -100
        bus.subscribe("phy.prediction", self._on_phy_prediction)

    def _on_phy_prediction(self, msg: AgentMessage) -> None:
        self._phy_fade_alert_tick = msg.tick

    def step(self, telemetry: CrossLayerTelemetry) -> list[AgentProposal]:
        l = telemetry.layers
        cfg = telemetry.config
        self._sinr_window.append(l.phy_sinr_db)

        proposals: list[AgentProposal] = []
        recent_phy_alert = (telemetry.tick - self._phy_fade_alert_tick) <= 3

        # 1. Impedance matching across PHY -> PDCP -> Transport/MEC to crush bufferbloat
        queue_high = l.pdcp_queue_depth_pkts > 35.0
        backhaul_tight = l.mec_backhaul_load > 0.65

        target_split = 0.65 if (queue_high or recent_phy_alert) else 0.40
        target_mec = 0.72 if backhaul_tight else 0.50
        target_ecn = 0.36 if queue_high else 0.52

        if (
            abs(cfg.pdcp_split_ratio - target_split) > 0.08
            or abs(cfg.mec_offload_ratio - target_mec) > 0.08
            or abs(cfg.ecn_mark_threshold - target_ecn) > 0.08
        ):
            self.bus.publish(
                AgentMessage(
                    tick=telemetry.tick,
                    topic="crosslayer.impedance",
                    sender=self.AGENT_ID,
                    payload={
                        "pdcp_queue": l.pdcp_queue_depth_pkts,
                        "mec_load": l.mec_backhaul_load,
                        "split": target_split,
                        "mec_offload": target_mec,
                    },
                )
            )
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=62,
                    domain_key="pdcp_mec",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Cross-layer PDCP split-bearer + MEC offload + proactive ECN pacing",
                        action=act_set_pdcp_split_and_mec(
                            target_split, target_mec, target_ecn
                        ),
                    ),
                )
            )

        # 2. Oscillation detection and cross-layer closed-loop damping
        sinr_std = float(np.std(self._sinr_window)) if len(self._sinr_window) >= 4 else 0.0
        target_damping = 0.92 if (sinr_std > 2.8 or l.cross_layer_sync_score < 0.88) else 0.82
        if abs(cfg.cross_layer_damping - target_damping) > 0.05:
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=64,
                    domain_key="cross_layer_damping",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason=f"Stabilizing cross-layer gain damping (SINR std={sinr_std:.2f})",
                        action=act_set_cross_layer_damping(target_damping),
                    ),
                )
            )

        # 3. RRC mobility hysteresis + Make-Before-Break alignment
        target_hyst = 5.0 if (l.rrc_handover_rate > 0.25 or l.rrc_ping_pong_events > 0) else 4.0
        if (
            abs(cfg.rrc_hysteresis_db - target_hyst) > 0.4
            or not cfg.make_before_break_enabled
        ):
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=60,
                    domain_key="rrc_mobility",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Enforce Make-Before-Break & damped RRC handover hysteresis",
                        action=act_set_rrc_hysteresis(target_hyst, True),
                    ),
                )
            )

        return proposals
