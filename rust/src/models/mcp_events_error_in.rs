// this file is @generated
use serde::{Deserialize, Serialize};

/// A JSON-RPC error, as sent in MCP Events' `terminated` envelope.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventsErrorIn {
    /// The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's
    /// access was revoked.
    pub code: i64,

    /// The error's message, e.g. `Forbidden`.
    pub message: String,

    /// More information about the error, e.g.
    /// `{"reason": "Access revoked"}`. Its JSON serialization must not be
    /// larger than 4096 bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl McpEventsErrorIn {
    pub fn new(code: i64, message: String) -> Self {
        Self {
            code,
            message,
            data: None,
        }
    }
}
