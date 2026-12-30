# this file is @generated
import typing as t

from .common import BaseModel
from .mcp_event_occurrence_out import McpEventOccurrenceOut


class McpEventsPollOut(BaseModel):
    id: str
    """The subscription's ID, which is also the UID of its polling endpoint."""

    events: t.List[McpEventOccurrenceOut]

    cursor: str
    """Send this as `cursor` in the next poll. It can be different from the
    request's cursor, also if the response has no events."""

    truncated: bool
    """Whether Svix skipped events after the request's cursor. The causes are:
    `maxAgeMs`, an expired or deleted subscription, an event whose payload
    was deleted, or events that Svix no longer keeps. If Svix can't know
    whether it skipped events, this is also `true`."""

    has_more: bool
    """Whether more events are available now. If `true`, poll again at once."""

    next_poll_ms: int
    """How long to wait before the next poll, in milliseconds, if `hasMore`
    is `false`."""
