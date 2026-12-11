// this file is @generated
use serde::{Deserialize, Serialize};

use super::azure_service_bus_sas_auth_in::AzureServiceBusSasAuthIn;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", content = "config")]
pub enum AzureServiceBusAuthIn {
    #[serde(rename = "sas")]
    Sas(AzureServiceBusSasAuthIn),
}
