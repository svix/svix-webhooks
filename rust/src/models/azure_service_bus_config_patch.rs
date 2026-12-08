// this file is @generated
#[allow(unused_imports)]
use js_option::JsOption;
use serde::{Deserialize, Serialize};

use super::azure_service_bus_auth_in::AzureServiceBusAuthIn;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AzureServiceBusConfigPatch {
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub namespace: JsOption<String>,

    #[serde(rename = "queueOrTopic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_or_topic: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<AzureServiceBusAuthIn>,

    #[serde(rename = "endpointUrl")]
    #[serde(default, skip_serializing_if = "JsOption::is_undefined")]
    pub endpoint_url: JsOption<String>,
}

impl AzureServiceBusConfigPatch {
    pub fn new() -> Self {
        Self {
            namespace: JsOption::Undefined,
            queue_or_topic: None,
            auth: None,
            endpoint_url: JsOption::Undefined,
        }
    }
}

impl Default for AzureServiceBusConfigPatch {
    fn default() -> Self {
        Self::new()
    }
}
