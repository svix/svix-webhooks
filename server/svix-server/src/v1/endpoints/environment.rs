// SPDX-FileCopyrightText: © 2026 Svix Authors
// SPDX-License-Identifier: MIT

//! Environment management is not available in Svix Server OSS.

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
            "/environment/export",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/environment/import",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/management/environment",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/management/environment/{env_id}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/management/environment-settings",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .patch(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/management/environment-settings/customer-otel",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}
