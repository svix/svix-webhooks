// SPDX-FileCopyrightText: © 2026 Svix Authors
// SPDX-License-Identifier: MIT

//! Usage statistics are not available in Svix Server OSS.

use aide::axum::{
    ApiRouter,
    routing::{post, put},
};

use crate::{
    AppState,
    v1::utils::{api_not_available_in_oss, api_not_available_in_oss_docs},
};

pub fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route_with(
            "/stats/usage/app",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stats/usage/event-types",
            put(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}
