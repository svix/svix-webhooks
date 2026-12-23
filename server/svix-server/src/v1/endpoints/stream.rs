// SPDX-FileCopyrightText: © 2026 Svix Authors
// SPDX-License-Identifier: MIT

//! Svix Stream is not available in Svix Server OSS.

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
            "/stream",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .patch(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/event-type",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/event-type/{name}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .patch(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/events",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink",
            get(api_not_available_in_oss).post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink/{sink_id}",
            get(api_not_available_in_oss)
                .put(api_not_available_in_oss)
                .patch(api_not_available_in_oss)
                .delete(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink/{sink_id}/events",
            get(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink/{sink_id}/transformation",
            get(api_not_available_in_oss).patch(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink/{sink_id}/secret",
            get(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink/{sink_id}/secret/rotate",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/stream/{stream_id}/sink/{sink_id}/headers",
            get(api_not_available_in_oss).patch(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/auth/stream-portal-access/{stream_id}",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/auth/stream-logout",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/auth/stream/{stream_id}/expire-all",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/auth/stream/{stream_id}/sink/{sink_id}/poller/token",
            get(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/auth/stream/{stream_id}/sink/{sink_id}/poller/token/rotate",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}
