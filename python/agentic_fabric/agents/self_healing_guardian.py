"""SelfHealingGuardianAgent: Enforces hitless redundancy and nominal 100% service uptime.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

from ..bus import AgentMessageBus
from ..models import (
    ActionCommand,
    AgentMessage,
    AgentProposal,
    CrossLayerTelemetry,
    act_set_dual_cast_redundancy,
)


class SelfHealingGuardianAgent:
    """Protects continuous session availability across RF handovers and UPF path shifts."""

    AGENT_ID = "self-healing-guardian"

    def __init__(self, bus: AgentMessageBus) -> None:
        self.bus = bus
        self.total_ticks_observed = 0
        self.outage_ticks_observed = 0

    def step(self, telemetry: CrossLayerTelemetry) -> list[AgentProposal]:
        self.total_ticks_observed += 1
        if telemetry.outage_this_tick:
            self.outage_ticks_observed += 1

        proposals: list[AgentProposal] = []
        if not telemetry.config.dual_cast_redundancy:
            self.bus.publish(
                AgentMessage(
                    tick=telemetry.tick,
                    topic="heal.proposal",
                    sender=self.AGENT_ID,
                    payload={"action": "enable_dual_cast_redundancy"},
                )
            )
            proposals.append(
                AgentProposal(
                    agent_id=self.AGENT_ID,
                    priority=95,
                    domain_key="dual_cast",
                    command=ActionCommand(
                        agent_id=self.AGENT_ID,
                        reason="Maintain active-active dual-cast path diversity for 100% nominal uptime",
                        action=act_set_dual_cast_redundancy(True),
                    ),
                )
            )
        return proposals
