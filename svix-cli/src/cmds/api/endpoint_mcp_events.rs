// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

#[derive(Args, Clone)]
pub struct EndpointMcpEventsSubscribeOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<EndpointMcpEventsSubscribeOptions> for svix::api::EndpointMcpEventsSubscribeOptions {
    fn from(value: EndpointMcpEventsSubscribeOptions) -> Self {
        let EndpointMcpEventsSubscribeOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args, Clone)]
pub struct EndpointMcpEventsUnsubscribeOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<EndpointMcpEventsUnsubscribeOptions> for svix::api::EndpointMcpEventsUnsubscribeOptions {
    fn from(value: EndpointMcpEventsUnsubscribeOptions) -> Self {
        let EndpointMcpEventsUnsubscribeOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args, Clone)]
pub struct EndpointMcpEventsPollUnsubscribeOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<EndpointMcpEventsPollUnsubscribeOptions>
    for svix::api::EndpointMcpEventsPollUnsubscribeOptions
{
    fn from(value: EndpointMcpEventsPollUnsubscribeOptions) -> Self {
        let EndpointMcpEventsPollUnsubscribeOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args, Clone)]
pub struct EndpointMcpEventsPollOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<EndpointMcpEventsPollOptions> for svix::api::EndpointMcpEventsPollOptions {
    fn from(value: EndpointMcpEventsPollOptions) -> Self {
        let EndpointMcpEventsPollOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct EndpointMcpEventsArgs {
    #[command(subcommand)]
    pub command: EndpointMcpEventsCommands,
}

#[derive(Subcommand)]
pub enum EndpointMcpEventsCommands {
    /// Create or refresh an MCP Events subscription.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix endpoint mcp-events subscribe app_abc000000000000000000000000 {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"user.signup\",
  \"arguments\": {\"key\": \"...\"},
  \"delivery\": {
    \"mode\": \"webhook\",
    \"url\": \"...\",
    \"secret\": \"whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD\"
  },
  \"ttlMs\": 123,
  \"secretGracePeriodSeconds\": 123,
  \"challengeMode\": \"challenge-response\",
  \"channels\": [\"...\"]
}\n\nExample response:
{
  \"id\": \"unique-identifier\",
  \"endpointId\": \"ep_1srOrx2ZWZBpBUvZwXKQmoEYga2\",
  \"refreshBefore\": \"2030-01-01T00:00:00Z\",
  \"cursor\": \"...\",
  \"truncated\": true
}\n")]
    Subscribe {
        app_id: String,
        mcp_events_subscribe_in: crate::json::JsonOf<McpEventsSubscribeIn>,
        #[clap(flatten)]
        options: Box<EndpointMcpEventsSubscribeOptions>,
    },
    /// Stop an MCP Events subscription.
    ///
    /// Forward an MCP server's `events/unsubscribe` requests here. The
    /// subscription's endpoint is deleted. Unsubscribing from a subscription that
    /// doesn't exist succeeds, so this can be repeated.
    ///
    /// To end a subscription on the server's side, e.g. when a user removes it,
    /// set `terminate` to also tell the subscriber that it ended. The response's
    /// `terminatedDelivered` says whether the subscriber acknowledged it.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix endpoint mcp-events unsubscribe app_abc000000000000000000000000 {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"user.signup\",
  \"arguments\": {\"key\": \"...\"},
  \"delivery\": {
    \"mode\": \"webhook\",
    \"url\": \"...\"
  },
  \"terminate\": {
    \"code\": 123,
    \"message\": \"...\",
    \"data\": {\"key\": \"...\"}
  }
}\n\nExample response:
{
  \"terminatedDelivered\": true
}\n")]
    Unsubscribe {
        app_id: String,
        mcp_events_unsubscribe_in: crate::json::JsonOf<McpEventsUnsubscribeIn>,
        #[clap(flatten)]
        options: Box<EndpointMcpEventsUnsubscribeOptions>,
    },
    /// Stop an MCP Events poll subscription.
    ///
    /// The polling endpoint of the subscription is deleted, and Svix no longer
    /// keeps events for it. A later poll with the same `name`, `arguments` and
    /// `subscriber` makes a new subscription.
    ///
    /// The request succeeds if the subscription doesn't exist, so it can be
    /// repeated.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix endpoint mcp-events poll-unsubscribe app_abc000000000000000000000000 {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"user.signup\",
  \"arguments\": {\"key\": \"...\"},
  \"subscriber\": \"...\"
}\n")]
    PollUnsubscribe {
        app_id: String,
        mcp_events_poll_unsubscribe_in: crate::json::JsonOf<McpEventsPollUnsubscribeIn>,
        #[clap(flatten)]
        options: Box<EndpointMcpEventsPollUnsubscribeOptions>,
    },
    /// Poll an MCP Events subscription.
    ///
    /// Forward an MCP server's `events/poll` requests here, and return the
    /// response's `events`, `cursor`, `truncated`, `hasMore`, and `nextPollMs`
    /// as the `events/poll` result.
    ///
    /// The first poll makes the subscription, which receives events from then
    /// on. Each poll keeps the subscription for `ttlMs` more. A poll of an expired
    /// subscription makes a new one.
    ///
    /// A poll doesn't enable a subscription whose polling endpoint is disabled.
    /// Such a subscription gets no new events until the polling endpoint is
    /// enabled.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix endpoint mcp-events poll app_abc000000000000000000000000 {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"user.signup\",
  \"arguments\": {\"key\": \"...\"},
  \"cursor\": \"...\",
  \"maxAgeMs\": 123,
  \"maxEvents\": 123,
  \"subscriber\": \"...\",
  \"ttlMs\": 123,
  \"channels\": [\"...\"]
}\n\nExample response:
{
  \"id\": \"unique-identifier\",
  \"events\": [{
    \"eventId\": \"...\",
    \"name\": \"user.signup\",
    \"timestamp\": \"2030-01-01T00:00:00Z\",
    \"data\": {\"key\": \"...\"}
  }],
  \"cursor\": \"...\",
  \"truncated\": true,
  \"hasMore\": true,
  \"nextPollMs\": 123
}\n")]
    Poll {
        app_id: String,
        mcp_events_poll_in: crate::json::JsonOf<McpEventsPollIn>,
        #[clap(flatten)]
        options: Box<EndpointMcpEventsPollOptions>,
    },
}

impl EndpointMcpEventsCommands {
    pub async fn exec(
        self,
        client: &Svix,
        color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::Subscribe {
                app_id,
                mcp_events_subscribe_in,
                options,
            } => {
                let resp = client
                    .endpoint()
                    .mcp_events()
                    .subscribe(
                        app_id,
                        mcp_events_subscribe_in.into_inner(),
                        Some((*options).into()),
                    )
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Unsubscribe {
                app_id,
                mcp_events_unsubscribe_in,
                options,
            } => {
                let resp = client
                    .endpoint()
                    .mcp_events()
                    .unsubscribe(
                        app_id,
                        mcp_events_unsubscribe_in.into_inner(),
                        Some((*options).into()),
                    )
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::PollUnsubscribe {
                app_id,
                mcp_events_poll_unsubscribe_in,
                options,
            } => {
                client
                    .endpoint()
                    .mcp_events()
                    .poll_unsubscribe(
                        app_id,
                        mcp_events_poll_unsubscribe_in.into_inner(),
                        Some((*options).into()),
                    )
                    .await?;
            }
            Self::Poll {
                app_id,
                mcp_events_poll_in,
                options,
            } => {
                let resp = client
                    .endpoint()
                    .mcp_events()
                    .poll(
                        app_id,
                        mcp_events_poll_in.into_inner(),
                        Some((*options).into()),
                    )
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
        }

        Ok(())
    }
}
