// SPDX-FileCopyrightText: © 2026 Svix Authors
// SPDX-License-Identifier: MIT

//! AutoConfig is not available in Svix Server OSS.

use aide::axum::{
    ApiRouter,
    routing::{get, post, put},
};

use crate::{
    AppState,
    v1::utils::{api_not_available_in_oss, api_not_available_in_oss_docs},
};

pub fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route_with(
            "/app/{app_id}/autoconfig",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/autoconfig/{autoconfig_id}",
            get(api_not_available_in_oss).delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/autoconfig/{autoconfig_id}/rotate",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/autoconfig/{autoconfig_id}/endpoint",
            put(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/autoconfig/{autoconfig_id}/destination",
            put(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/endpoint/{endpoint_id}/auto-config",
            put(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}
