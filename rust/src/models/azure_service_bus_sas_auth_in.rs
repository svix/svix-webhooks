// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AzureServiceBusSasAuthIn {
    /// The name of the Shared Access policy. The policy must have the `Send`
    /// claim.
    #[serde(rename = "sharedAccessKeyName")]
    pub shared_access_key_name: String,

    /// The primary or secondary key of the Shared Access policy.
    #[serde(rename = "sharedAccessKey")]
    pub shared_access_key: String,
}

impl AzureServiceBusSasAuthIn {
    pub fn new(shared_access_key_name: String, shared_access_key: String) -> Self {
        Self {
            shared_access_key_name,
            shared_access_key,
        }
    }
}
