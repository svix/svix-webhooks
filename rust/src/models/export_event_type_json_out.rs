// this file is @generated
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ExportEventTypeJsonOut {
    /// The OpenAPI 3.x schema
    #[serde(rename = "openapiSchema")]
    pub openapi_schema: serde_json::Value,

    /// Was this result truncated due to the limit
    pub truncated: bool,
}
