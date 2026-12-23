# this file is @generated
import typing as t

from .common import BaseModel


class McpEventsErrorIn(BaseModel):
    """A JSON-RPC error, as sent in MCP Events' `terminated` envelope."""

    code: int
    """The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's
    access was revoked."""

    message: str
    """The error's message, e.g. `Forbidden`."""

    data: t.Optional[t.Dict[str, t.Any]] = None
    """More information about the error, e.g.
    `{"reason": "Access revoked"}`. Its JSON serialization must not be
    larger than 4096 bytes."""
