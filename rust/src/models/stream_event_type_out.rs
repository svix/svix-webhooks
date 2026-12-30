// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct StreamEventTypeOut {
    /// The event type's name
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(rename = "createdAt")]
    pub created_at: chrono::DateTime<chrono::Utc>,

    #[serde(rename = "updatedAt")]
    pub updated_at: chrono::DateTime<chrono::Utc>,

    pub deprecated: bool,

    pub archived: bool,

    #[serde(rename = "featureFlags")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_flags: Option<std::collections::BTreeSet<String>>,

    /// Array value filter for feature flags.
    ///
    /// Mutually exclusive with `feature_flags`. See [docs] for the filter
    /// syntax.
    ///
    /// [docs]: https://docs.svix.com/array-value-filters
    #[serde(rename = "featureFlagsQuery")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_flags_query: Option<String>,
}
