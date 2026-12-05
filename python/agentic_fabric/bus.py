"""Multi-Agent Cross-Layer Message Bus enabling coordinated inter-agent reasoning.

Copyright (c) 2026 AMISEF
"""

from __future__ import annotations

from collections import defaultdict, deque
from typing import Callable

from .models import AgentMessage

Subscriber = Callable[[AgentMessage], None]


class AgentMessageBus:
    """In-memory pub/sub bus linking specialist 5G/6G AI Agents with bounded history."""

    def __init__(self, max_history: int = 256) -> None:
        self._subscribers: dict[str, list[Subscriber]] = defaultdict(list)
        self._history: deque[AgentMessage] = deque(maxlen=max(16, max_history))

    def subscribe(self, topic: str, handler: Subscriber) -> None:
        """Registers a callback handler for a given topic (e.g. 'rca.diagnosis')."""
        self._subscribers[topic].append(handler)

    def publish(self, msg: AgentMessage) -> None:
        """Broadcasts a typed message to exact-topic and wildcard ('*') subscribers."""
        self._history.append(msg)
        for handler in self._subscribers.get(msg.topic, ()):
            handler(msg)
        for handler in self._subscribers.get("*", ()):
            handler(msg)

    def recent(self, topic: str | None = None, limit: int = 20) -> list[AgentMessage]:
        """Returns recent messages optionally filtered by topic."""
        items = list(self._history)
        if topic is not None:
            items = [m for m in items if m.topic == topic]
        return items[-limit:]
