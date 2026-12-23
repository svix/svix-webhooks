# this file is @generated
import typing as t
from datetime import datetime

from .common import BaseModel
from .message_status import MessageStatus
from .message_status_text import MessageStatusText


class MessageEndpointOut(BaseModel):
    id: str
    """The Endpoint's ID."""

    status: MessageStatus

    status_text: MessageStatusText

    next_attempt: t.Optional[datetime] = None

    url: str

    description: str

    throttle_rate: t.Optional[int] = None
    """Maximum messages per second to send to this endpoint.

    Outgoing messages will be throttled to this rate."""

    uid: t.Optional[str] = None
    """Optional unique identifier for the endpoint."""

    disabled: t.Optional[bool] = None

    event_types: t.Optional[t.List[str]] = None

    channels: t.Optional[t.List[str]] = None
    """List of message channels this endpoint listens to (omit for all)."""

    channels_query: t.Optional[str] = None
    """Array value filter for message channels this endpoint listens to.

    Mutually exclusive with `channels`. See [docs] for the filter syntax.

    [docs]: https://docs.svix.com/array-value-filters"""

    created_at: datetime

    updated_at: datetime

    expiry: t.Optional[datetime] = None
    """When the endpoint expires, if ever.

    No messages are sent to the endpoint after this time."""
