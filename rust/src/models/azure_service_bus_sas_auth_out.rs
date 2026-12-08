// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AzureServiceBusSasAuthOut {
    #[serde(rename = "sharedAccessKeyName")]
    pub shared_access_key_name: String,
}
