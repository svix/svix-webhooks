// this file is @generated
use serde::{Deserialize, Serialize};

use super::mcp_event_occurrence_out::McpEventOccurrenceOut;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventsPollOut {
    /// The subscription's ID, which is also the UID of its polling endpoint.
    pub id: String,

    pub events: Vec<McpEventOccurrenceOut>,

    /// Send this as `cursor` in the next poll. It can be different from the
    /// request's cursor, also if the response has no events.
    pub cursor: String,

    /// Whether Svix skipped events after the request's cursor. The causes are:
    /// `maxAgeMs`, an expired or deleted subscription, an event whose payload
    /// was deleted, or events that Svix no longer keeps. If Svix can't know
    /// whether it skipped events, this is also `true`.
    pub truncated: bool,

    /// Whether more events are available now. If `true`, poll again at once.
    #[serde(rename = "hasMore")]
    pub has_more: bool,

    /// How long to wait before the next poll, in milliseconds, if `hasMore`
    /// is `false`.
    #[serde(rename = "nextPollMs")]
    pub next_poll_ms: u64,
}
