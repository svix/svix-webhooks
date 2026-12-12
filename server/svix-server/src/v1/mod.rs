// SPDX-FileCopyrightText: © 2022 Svix Authors
// SPDX-License-Identifier: MIT

use aide::axum::ApiRouter;
use tower_http::{catch_panic::CatchPanicLayer, trace::TraceLayer};

use crate::{
    AppState,
    cfg::Configuration,
    core::otel_spans::{AxumOtelOnFailure, AxumOtelOnResponse, AxumOtelSpanCreator},
};

pub mod endpoints;
pub mod utils;

pub fn router(cfg: &Configuration) -> ApiRouter<AppState> {
    let ret = with_middlewares(docs_router(), cfg);

    #[cfg(debug_assertions)]
    if cfg!(debug_assertions) {
        let dev_router: ApiRouter<AppState> = development::router().into();
        return ret.merge(dev_router);
    }
    ret
}

/// Router for the Svix Ingest API, served under `/ingest/api/v1`.
pub fn ingest_router(cfg: &Configuration) -> ApiRouter<AppState> {
    with_middlewares(endpoints::ingest::router(), cfg)
}

fn with_middlewares(router: ApiRouter<AppState>, cfg: &Configuration) -> ApiRouter<AppState> {
    router.layer((
        TraceLayer::new_for_http()
            .make_span_with(AxumOtelSpanCreator::new(
                cfg.opentelemetry_address.is_some(),
            ))
            .on_response(AxumOtelOnResponse)
            .on_eos(tower_http::trace::DefaultOnEos::new().level(tracing::Level::TRACE))
            .on_failure(AxumOtelOnFailure),
        CatchPanicLayer::custom(utils::handle_panic),
    ))
}

/// Builds a router containing all routes, but no middlewares, so that the
/// OpenAPI spec can be generated without needing to load configuration.
pub fn docs_router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .merge(endpoints::health::router())
        .merge(endpoints::auth::router())
        .merge(endpoints::application::router())
        .merge(endpoints::endpoint::router())
        .merge(endpoints::event_type::router())
        .merge(endpoints::message::router())
        .merge(endpoints::attempt::router())
        .merge(endpoints::admin::router())
        .merge(endpoints::autoconfig::router())
        .merge(endpoints::background_task::router())
        .merge(endpoints::connector::router())
        .merge(endpoints::destination::router())
        .merge(endpoints::environment::router())
        .merge(endpoints::integration::router())
        .merge(endpoints::operational_webhook::router())
        .merge(endpoints::statistics::router())
        .merge(endpoints::stream::router())
}

#[cfg(debug_assertions)]
mod development {
    use axum::{Json, Router, extract::FromRequestParts, routing::get};
    use http::request::Parts;

    use crate::{
        AppState,
        error::{Error, Result},
        v1::utils::EmptyResponse,
    };

    struct EchoData {
        pub headers: String,
    }

    impl<S> FromRequestParts<S> for EchoData
    where
        S: Send + Sync,
    {
        type Rejection = Error;

        async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
            let headers = format!("{:?}", parts.headers);
            Ok(EchoData { headers })
        }
    }

    async fn echo(data: EchoData, body: String) -> Result<Json<EmptyResponse>> {
        tracing::info!(">>> Echo");
        tracing::info!("{}", data.headers);
        tracing::info!("{}", body);
        tracing::info!("<<< Echo");
        Ok(Json(EmptyResponse {}))
    }

    pub fn router() -> Router<AppState> {
        Router::new().route("/development/echo", get(echo).post(echo))
    }
}
