// this file is @generated
use serde::{Deserialize, Serialize};

use super::azure_service_bus_auth_in::AzureServiceBusAuthIn;

/// Configuration for an Azure Service Bus sink.
///
/// Messages are sent with the Service Bus REST API.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AzureServiceBusConfigIn {
    /// The Service Bus namespace name, e.g. `my-namespace` for
    /// `my-namespace.servicebus.windows.net`.
    ///
    /// Exactly one of `namespace` and `endpointUrl` must be set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,

    /// The name of the queue or topic to send messages to, without a trailing
    /// `/messages`.
    #[serde(rename = "queueOrTopic")]
    pub queue_or_topic: String,

    /// How to authenticate with Service Bus.
    pub auth: AzureServiceBusAuthIn,

    /// The URL of the namespace, for namespaces not at
    /// `https://{namespace}.servicebus.windows.net`, e.g. in national clouds.
    ///
    /// Exactly one of `namespace` and `endpointUrl` must be set.
    #[serde(rename = "endpointUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_url: Option<String>,
}

impl AzureServiceBusConfigIn {
    pub fn new(queue_or_topic: String, auth: AzureServiceBusAuthIn) -> Self {
        Self {
            namespace: None,
            queue_or_topic,
            auth,
            endpoint_url: None,
        }
    }
}
