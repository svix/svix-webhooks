// this file is @generated
use serde::{Deserialize, Serialize};

use super::azure_service_bus_sas_auth_out::AzureServiceBusSasAuthOut;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", content = "config")]
pub enum AzureServiceBusAuthOut {
    #[serde(rename = "sas")]
    Sas(AzureServiceBusSasAuthOut),
}
