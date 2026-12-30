// this file is @generated
use serde::{Deserialize, Serialize};

/// An event, in the format of an MCP Events `EventOccurrence`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventOccurrenceOut {
    /// The `eventId` of the message, or the message's ID if it has none.
    #[serde(rename = "eventId")]
    pub event_id: String,

    /// The event type's name
    pub name: String,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// The payload of the message.
    pub data: serde_json::Value,
}
