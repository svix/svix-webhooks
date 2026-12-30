// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ApiKeyCensoredOut {
    /// A censored copy of the API key.
    #[serde(rename = "censoredToken")]
    pub censored_token: String,

    /// The API key's ID.
    pub id: String,

    /// The API key's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// When the API key was created.
    #[serde(rename = "createdAt")]
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// When the API key expires. Null means it does not expire.
    #[serde(rename = "expiresAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The scopes assigned to this API key. Each scope is a `resource:Action`
    /// pair, such as `message:Read`. Null means the key is unrestricted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}
