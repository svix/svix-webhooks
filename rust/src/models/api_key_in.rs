// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ApiKeyIn {
    /// The API key's name.
    pub name: String,

    /// Limits what the API key can do. Each entry is a `resource:Action` scope,
    /// such as `message:Read`. Omit this field or set it to null for
    /// unrestricted access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

impl ApiKeyIn {
    pub fn new(name: String) -> Self {
        Self { name, scopes: None }
    }
}
