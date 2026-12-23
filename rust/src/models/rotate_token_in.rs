// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct RotateTokenIn {
    /// How long the old token will be valid for, in seconds.
    ///
    /// Valid values are between 0 (immediate expiry) and 7 days.
    /// The default is 24 hours.
    #[serde(rename = "gracePeriodSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_period_seconds: Option<u32>,
}

impl RotateTokenIn {
    pub fn new() -> Self {
        Self {
            grace_period_seconds: None,
        }
    }
}

impl Default for RotateTokenIn {
    fn default() -> Self {
        Self::new()
    }
}
