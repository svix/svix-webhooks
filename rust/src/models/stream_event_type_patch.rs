// this file is @generated
#[allow(unused_imports)]
use js_option::JsOption;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct StreamEventTypePatch {
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub description: JsOption<String>,

    #[serde(rename = "featureFlags")]
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub feature_flags: JsOption<std::collections::BTreeSet<String>>,

    /// Array value filter for feature flags.
    ///
    /// Mutually exclusive with `feature_flags`. See [docs] for the filter
    /// syntax.
    ///
    /// [docs]: https://docs.svix.com/array-value-filters
    #[serde(rename = "featureFlagsQuery")]
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub feature_flags_query: JsOption<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

impl StreamEventTypePatch {
    pub fn new() -> Self {
        Self {
            description: JsOption::Undefined,
            feature_flags: JsOption::Undefined,
            feature_flags_query: JsOption::Undefined,
            deprecated: None,
            archived: None,
        }
    }
}

impl Default for StreamEventTypePatch {
    fn default() -> Self {
        Self::new()
    }
}
