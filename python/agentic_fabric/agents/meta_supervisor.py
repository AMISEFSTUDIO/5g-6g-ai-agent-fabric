"""MetaSupervisorAgent: Arbitrates proposals, runs Digital Twin guardrails & emits unified actions.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

from ..bus import AgentMessageBus
from ..causal_graph import CrossLayerCausalGraph
from ..models import ActionCommand, AgentMessage, AgentProposal, CrossLayerTelemetry
from .auto_debugger import AutoDebuggerAgent
from .cross_layer_coordinator import CrossLayerCoordinatorAgent
from .phy_mac_optimizer import PhyMacOptimizerAgent
from .self_healing_guardian import SelfHealingGuardianAgent


class MetaSupervisorAgent:
    """Top-level Multi-Agent Orchestrator unifying all 4 specialized 5G/6G AI agents."""

    AGENT_ID = "meta-supervisor"

    def __init__(self, canary_window_ticks: int = 3) -> None:
        self.bus = AgentMessageBus()
        self.causal_graph = CrossLayerCausalGraph()
        self.phy_mac = PhyMacOptimizerAgent(self.bus)
        self.cross_layer = CrossLayerCoordinatorAgent(self.bus)
        self.auto_debugger = AutoDebuggerAgent(
            self.bus, self.causal_graph, canary_window_ticks=canary_window_ticks
        )
        self.guardian = SelfHealingGuardianAgent(self.bus)
        self.total_commands_emitted = 0

    def step(self, telemetry: CrossLayerTelemetry) -> list[ActionCommand]:
        """Runs one full closed-loop multi-agent observation -> reasoning -> arbitration cycle."""
        if telemetry.mode != "agentic_cross_layer":
            return []

        proposals: list[AgentProposal] = []
        proposals.extend(self.guardian.step(telemetry))
        proposals.extend(self.auto_debugger.step(telemetry))
        proposals.extend(self.cross_layer.step(telemetry))
        proposals.extend(self.phy_mac.step(telemetry))

        # Safety-first arbitration: highest priority wins each shared domain_key
        winners: dict[str, AgentProposal] = {}
        for prop in sorted(proposals, key=lambda p: p.priority, reverse=True):
            if prop.domain_key not in winners:
                ok, _ = self.causal_graph.what_if_verify_action(
                    telemetry, prop.command.action
                )
                if ok:
                    winners[prop.domain_key] = prop

        ordered = sorted(winners.values(), key=lambda p: p.priority, reverse=True)
        commands = [p.command for p in ordered]
        if commands:
            self.total_commands_emitted += len(commands)
            self.bus.publish(
                AgentMessage(
                    tick=telemetry.tick,
                    topic="supervisor.verdict",
                    sender=self.AGENT_ID,
                    payload={
                        "commands_emitted": len(commands),
                        "kinds": [c.action.get("kind") for c in commands],
                    },
                )
            )
        return commands
