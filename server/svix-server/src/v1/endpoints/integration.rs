// SPDX-FileCopyrightText: © 2026 Svix Authors
// SPDX-License-Identifier: MIT

//! Integrations are not available in Svix Server OSS.

use aide::axum::{
    ApiRouter,
    routing::{get, post},
};

use crate::{
    AppState,
    v1::utils::{api_not_available_in_oss, api_not_available_in_oss_docs},
};

pub fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route_with(
            "/app/{app_id}/integration",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/integration/{integ_id}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/app/{app_id}/integration/{integ_id}/key/rotate",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}
