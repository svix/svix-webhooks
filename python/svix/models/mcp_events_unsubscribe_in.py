# this file is @generated
import typing as t

from .common import BaseModel
from .mcp_events_error_in import McpEventsErrorIn
from .mcp_events_unsubscribe_delivery_in import McpEventsUnsubscribeDeliveryIn


class McpEventsUnsubscribeIn(BaseModel):
    name: str
    """The event the subscription was made for."""

    arguments: t.Optional[t.Dict[str, t.Any]] = None
    """The filter arguments the subscription was made with, as given to
    `events/subscribe`. See [Stop a subscription](https://developers.openai.com/plugins/build/mcp-events#stop-a-subscription)
    in OpenAI's MCP Events docs."""

    delivery: McpEventsUnsubscribeDeliveryIn

    terminate: t.Optional[McpEventsErrorIn] = None
    """Tells the subscriber that its subscription ended, for subscriptions
    that end on the server's side, e.g. because a user removed it or its
    access was revoked. Omit it when forwarding an `events/unsubscribe`
    request, since the subscriber ended the subscription itself.

    The subscription is deleted, then a signed `{"type": "terminated",
    "error": ...}` envelope with this error is sent to its callback URL.
    See [Subscription termination](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/3415-events-extension.md#subscription-termination)"""
