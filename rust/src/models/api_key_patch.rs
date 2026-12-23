// this file is @generated
#[allow(unused_imports)]
use js_option::JsOption;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ApiKeyPatch {
    /// The API key's name. Omit to leave the current name unchanged.
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub name: JsOption<String>,

    /// Limits what the API key can do. Each entry is a `resource:Action` scope,
    /// such as `message:Read`. Set to null to make the key unrestricted. Omit
    /// to leave the current scopes unchanged.
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub scopes: JsOption<Vec<String>>,
}

impl ApiKeyPatch {
    pub fn new() -> Self {
        Self {
            name: JsOption::Undefined,
            scopes: JsOption::Undefined,
        }
    }
}

impl Default for ApiKeyPatch {
    fn default() -> Self {
        Self::new()
    }
}
