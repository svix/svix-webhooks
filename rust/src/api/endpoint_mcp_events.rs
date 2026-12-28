// this file is @generated
use crate::{error::Result, models::*, Configuration};

#[derive(Default)]
pub struct EndpointMcpEventsSubscribeOptions {
    pub idempotency_key: Option<String>,
}

#[derive(Default)]
pub struct EndpointMcpEventsUnsubscribeOptions {
    pub idempotency_key: Option<String>,
}

#[derive(Default)]
pub struct EndpointMcpEventsPollUnsubscribeOptions {
    pub idempotency_key: Option<String>,
}

#[derive(Default)]
pub struct EndpointMcpEventsPollOptions {
    pub idempotency_key: Option<String>,
}

pub struct EndpointMcpEvents<'a> {
    cfg: &'a Configuration,
}

impl<'a> EndpointMcpEvents<'a> {
    pub(super) fn new(cfg: &'a Configuration) -> Self {
        Self { cfg }
    }

    /// Create or refresh an MCP Events subscription.
    pub async fn subscribe(
        &self,
        app_id: String,
        mcp_events_subscribe_in: McpEventsSubscribeIn,
        options: Option<EndpointMcpEventsSubscribeOptions>,
    ) -> Result<McpEventsSubscribeOut> {
        let EndpointMcpEventsSubscribeOptions { idempotency_key } = options.unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v1/app/{app_id}/mcp-events/subscribe",
        )
        .with_path_param("app_id", app_id)
        .with_optional_header_param("idempotency-key", idempotency_key)
        .with_body_param(mcp_events_subscribe_in)
        .execute(self.cfg)
        .await
    }

    /// Stop an MCP Events subscription.
    ///
    /// Forward an MCP server's `events/unsubscribe` requests here. The
    /// subscription's endpoint is deleted. Unsubscribing from a subscription
    /// that doesn't exist succeeds, so this can be repeated.
    ///
    /// To end a subscription on the server's side, e.g. when a user removes it,
    /// set `terminate` to also tell the subscriber that it ended. The
    /// response's `terminatedDelivered` says whether the subscriber
    /// acknowledged it.
    pub async fn unsubscribe(
        &self,
        app_id: String,
        mcp_events_unsubscribe_in: McpEventsUnsubscribeIn,
        options: Option<EndpointMcpEventsUnsubscribeOptions>,
    ) -> Result<McpEventsUnsubscribeOut> {
        let EndpointMcpEventsUnsubscribeOptions { idempotency_key } = options.unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v1/app/{app_id}/mcp-events/unsubscribe",
        )
        .with_path_param("app_id", app_id)
        .with_optional_header_param("idempotency-key", idempotency_key)
        .with_body_param(mcp_events_unsubscribe_in)
        .execute(self.cfg)
        .await
    }

    /// Stop an MCP Events poll subscription.
    ///
    /// The polling endpoint of the subscription is deleted, and Svix no longer
    /// keeps events for it. A later poll with the same `name`, `arguments` and
    /// `subscriber` makes a new subscription.
    ///
    /// The request succeeds if the subscription doesn't exist, so it can be
    /// repeated.
    pub async fn poll_unsubscribe(
        &self,
        app_id: String,
        mcp_events_poll_unsubscribe_in: McpEventsPollUnsubscribeIn,
        options: Option<EndpointMcpEventsPollUnsubscribeOptions>,
    ) -> Result<()> {
        let EndpointMcpEventsPollUnsubscribeOptions { idempotency_key } =
            options.unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v1/app/{app_id}/mcp-events/poll/unsubscribe",
        )
        .with_path_param("app_id", app_id)
        .with_optional_header_param("idempotency-key", idempotency_key)
        .with_body_param(mcp_events_poll_unsubscribe_in)
        .returns_nothing()
        .execute(self.cfg)
        .await
    }

    /// Poll an MCP Events subscription.
    ///
    /// Forward an MCP server's `events/poll` requests here, and return the
    /// response's `events`, `cursor`, `truncated`, `hasMore`, and `nextPollMs`
    /// as the `events/poll` result.
    ///
    /// The first poll makes the subscription, which receives events from then
    /// on. Each poll keeps the subscription for `ttlMs` more. A poll of an
    /// expired subscription makes a new one.
    ///
    /// A poll doesn't enable a subscription whose polling endpoint is disabled.
    /// Such a subscription gets no new events until the polling endpoint is
    /// enabled.
    pub async fn poll(
        &self,
        app_id: String,
        mcp_events_poll_in: McpEventsPollIn,
        options: Option<EndpointMcpEventsPollOptions>,
    ) -> Result<McpEventsPollOut> {
        let EndpointMcpEventsPollOptions { idempotency_key } = options.unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v1/app/{app_id}/mcp-events/poll")
            .with_path_param("app_id", app_id)
            .with_optional_header_param("idempotency-key", idempotency_key)
            .with_body_param(mcp_events_poll_in)
            .execute(self.cfg)
            .await
    }
}
