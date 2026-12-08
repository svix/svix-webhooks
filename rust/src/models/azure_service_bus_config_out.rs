// this file is @generated
use serde::{Deserialize, Serialize};

use super::azure_service_bus_auth_out::AzureServiceBusAuthOut;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AzureServiceBusConfigOut {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,

    #[serde(rename = "queueOrTopic")]
    pub queue_or_topic: String,

    pub auth: AzureServiceBusAuthOut,

    #[serde(rename = "endpointUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_url: Option<String>,
}
