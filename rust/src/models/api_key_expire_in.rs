// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ApiKeyExpireIn {
    /// How many seconds until the API key is expired. Set to 0 to expire it
    /// immediately.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<i32>,
}

impl ApiKeyExpireIn {
    pub fn new() -> Self {
        Self { expiry: None }
    }
}

impl Default for ApiKeyExpireIn {
    fn default() -> Self {
        Self::new()
    }
}
