// this file is @generated
#[allow(unused_imports)]
use js_option::JsOption;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct EndpointPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Maximum messages per second to send to this endpoint.
    ///
    /// Outgoing messages will be throttled to this rate.
    #[serde(rename = "throttleRate")]
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub throttle_rate: JsOption<u16>,

    /// The Endpoint's UID.
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub uid: JsOption<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,

    #[serde(rename = "eventTypes")]
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub event_types: JsOption<std::collections::BTreeSet<String>>,

    /// List of message channels this endpoint listens to (omit for all).
    ///
    /// Mutually exclusive with `channels_query`.
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub channels: JsOption<std::collections::BTreeSet<String>>,

    /// Array value filter for message channels this endpoint listens to.
    ///
    /// Mutually exclusive with `channels`. See [docs] for the filter syntax.
    ///
    /// [docs]: https://docs.svix.com/array-value-filters
    #[serde(rename = "channelsQuery")]
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub channels_query: JsOption<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, String>>,
}

impl EndpointPatch {
    pub fn new() -> Self {
        Self {
            description: None,
            throttle_rate: JsOption::Undefined,
            uid: JsOption::Undefined,
            url: None,
            disabled: None,
            event_types: JsOption::Undefined,
            channels: JsOption::Undefined,
            channels_query: JsOption::Undefined,
            metadata: None,
        }
    }
}

impl Default for EndpointPatch {
    fn default() -> Self {
        Self::new()
    }
}
