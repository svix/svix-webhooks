# this file is @generated
import typing as t

from .common import BaseModel


class EndpointUpsertIn(BaseModel):
    url: str

    description: t.Optional[str] = None

    throttle_rate: t.Optional[int] = None
    """Maximum messages per second to send to this endpoint.

    Outgoing messages will be throttled to this rate."""

    uid: t.Optional[str] = None
    """Optional unique identifier for the endpoint."""

    disabled: t.Optional[bool] = None

    event_types: t.Optional[t.List[str]] = None

    channels: t.Optional[t.List[str]] = None
    """List of message channels this endpoint listens to (omit for all).

    Mutually exclusive with `channels_query`."""

    channels_query: t.Optional[str] = None
    """Array value filter for message channels this endpoint listens to.

    Mutually exclusive with `channels`. See [docs] for the filter syntax.

    [docs]: https://docs.svix.com/array-value-filters"""

    metadata: t.Optional[t.Dict[str, str]] = None
