// this file is @generated
use serde::{Deserialize, Serialize};

use super::api_key_censored_out::ApiKeyCensoredOut;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ListResponseApiKeyCensoredOut {
    pub data: Vec<ApiKeyCensoredOut>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub iterator: Option<String>,

    #[serde(rename = "prevIterator")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_iterator: Option<String>,

    pub done: bool,
}

impl ListResponseApiKeyCensoredOut {
    pub fn new(data: Vec<ApiKeyCensoredOut>, done: bool) -> Self {
        Self {
            data,
            iterator: None,
            prev_iterator: None,
            done,
        }
    }
}
