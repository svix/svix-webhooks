// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventsPollUnsubscribeIn {
    /// The event that the polls were made for.
    pub name: String,

    /// The filter arguments that the polls were made with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,

    /// The `subscriber` that the polls were made with. Omit it if the polls
    /// didn't have one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber: Option<String>,
}

impl McpEventsPollUnsubscribeIn {
    pub fn new(name: String) -> Self {
        Self {
            name,
            arguments: None,
            subscriber: None,
        }
    }
}
