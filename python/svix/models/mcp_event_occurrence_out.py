# this file is @generated
import typing as t
from datetime import datetime

from .common import BaseModel


class McpEventOccurrenceOut(BaseModel):
    """An event, in the format of an MCP Events `EventOccurrence`."""

    event_id: str
    """The `eventId` of the message, or the message's ID if it has none."""

    name: str
    """The event type's name"""

    timestamp: datetime

    data: t.Dict[str, t.Any]
    """The payload of the message."""
