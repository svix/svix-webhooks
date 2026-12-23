// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ApiKeyUpdate {
    /// The API key's name.
    pub name: String,
}

impl ApiKeyUpdate {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}
