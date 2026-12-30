// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventsPollIn {
    /// The event to poll. It must be an existing event type.
    pub name: String,

    /// The filter arguments of the `events/poll` request, as described by the
    /// event's `inputSchema`. Together with `name` and `subscriber` they
    /// identify the subscription.
    ///
    /// They're stored in the polling endpoint's `mcpEventArguments` metadata,
    /// but aren't used to filter messages; use `channels` for that.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,

    /// The `cursor` of the previous poll's response. Omit it or set it to
    /// `null` on the first poll.
    ///
    /// Without a cursor, the poll returns no events. The cursor of its response
    /// starts with the next event. Send the cursor of each response in the next
    /// poll. If a response is lost, poll again with the previous cursor to
    /// get the same events.
    ///
    /// If Svix didn't return the cursor for this subscription, the poll starts
    /// with the next event and sets `truncated` in the response. Such a cursor
    /// is, for example, a cursor of a deleted subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,

    /// Only return events that are at most this old, in milliseconds. The age
    /// of a scheduled message starts at its `deliverAt`. This has no effect
    /// without a cursor.
    #[serde(rename = "maxAgeMs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age_ms: Option<u64>,

    /// The maximum number of events to return. The default is 50.
    #[serde(rename = "maxEvents")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_events: Option<u16>,

    /// Identifies the subscriber, for example the principal of the MCP client.
    /// Subscribers that poll the same event with the same arguments each get
    /// all events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber: Option<String>,

    /// How long the subscription lasts after the last poll, in milliseconds.
    /// Omit for the default of 7 days, or set to `null` for a subscription that
    /// never expires. Svix doesn't keep events for a subscription that
    /// expired.
    ///
    /// A poll never makes the lifetime of a subscription shorter. If polls send
    /// different values, the subscription lasts until the latest expiry. After
    /// a poll sends `null`, only an unsubscribe ends the subscription.
    #[serde(rename = "ttlMs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_ms: Option<u64>,

    /// Only return messages with one of these channels, for example ones
    /// derived from `arguments`. Omit to return all messages of the event
    /// type.
    ///
    /// The channels of a subscription can't change. Each poll of a
    /// subscription must send the channels of its first poll.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<std::collections::BTreeSet<String>>,
}

impl McpEventsPollIn {
    pub fn new(name: String) -> Self {
        Self {
            name,
            arguments: None,
            cursor: None,
            max_age_ms: None,
            max_events: None,
            subscriber: None,
            ttl_ms: None,
            channels: None,
        }
    }
}
