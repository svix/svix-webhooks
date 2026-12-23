// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct McpEventsUnsubscribeOut {
    /// Whether the subscriber acknowledged the `terminated` envelope with a
    /// 2xx response. Always `false` if `terminate` wasn't set or the
    /// subscription doesn't exist.
    #[serde(rename = "terminatedDelivered")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminated_delivered: Option<bool>,
}
