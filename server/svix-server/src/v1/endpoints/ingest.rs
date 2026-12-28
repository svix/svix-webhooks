// SPDX-FileCopyrightText: © 2026 Svix Authors
// SPDX-License-Identifier: MIT

//! Svix Ingest is not available in Svix Server OSS.
//!
//! Unlike the other routers, this one is served under `/ingest/api/v1`.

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
            "/source",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/token/rotate",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/dashboard",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/endpoint",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/endpoint/{endpoint_id}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/endpoint/{endpoint_id}/secret",
            get(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/endpoint/{endpoint_id}/secret/rotate",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/endpoint/{endpoint_id}/headers",
            get(api_not_available_in_oss).put(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/source/{source_id}/endpoint/{endpoint_id}/transformation",
            get(api_not_available_in_oss).patch(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}
