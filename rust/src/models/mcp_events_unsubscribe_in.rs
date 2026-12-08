// this file is @generated
use serde::{Deserialize, Serialize};

use super::{
    mcp_events_error_in::McpEventsErrorIn,
    mcp_events_unsubscribe_delivery_in::McpEventsUnsubscribeDeliveryIn,
};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventsUnsubscribeIn {
    /// The event the subscription was made for.
    pub name: String,

    /// The filter arguments the subscription was made with, as given to
    /// `events/subscribe`. See [Stop a subscription](https://developers.openai.com/plugins/build/mcp-events#stop-a-subscription)
    /// in OpenAI's MCP Events docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,

    pub delivery: McpEventsUnsubscribeDeliveryIn,

    /// Tells the subscriber that its subscription ended, for subscriptions
    /// that end on the server's side, e.g. because a user removed it or its
    /// access was revoked. Omit it when forwarding an `events/unsubscribe`
    /// request, since the subscriber ended the subscription itself.
    ///
    /// The subscription is deleted, then a signed `{"type": "terminated",
    /// "error": ...}` envelope with this error is sent to its callback URL.
    /// See [Subscription termination](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/3415-events-extension.md#subscription-termination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminate: Option<McpEventsErrorIn>,
}

impl McpEventsUnsubscribeIn {
    pub fn new(name: String, delivery: McpEventsUnsubscribeDeliveryIn) -> Self {
        Self {
            name,
            arguments: None,
            delivery,
            terminate: None,
        }
    }
}
