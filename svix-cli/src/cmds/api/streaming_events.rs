// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

#[derive(Args, Clone)]
pub struct StreamingEventsGetOptions {
    /// Limit the number of returned items
    #[arg(long)]
    pub limit: Option<u64>,

    /// The iterator returned from a prior invocation
    #[arg(long)]
    pub iterator: Option<String>,
    #[arg(long)]
    pub after: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<StreamingEventsGetOptions> for svix::api::StreamingEventsGetOptions {
    fn from(value: StreamingEventsGetOptions) -> Self {
        let StreamingEventsGetOptions {
            limit,
            iterator,
            after,
        } = value;
        Self {
            limit,
            iterator,
            after,
        }
    }
}

#[derive(Args, Clone)]
pub struct StreamingEventsCreateOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<StreamingEventsCreateOptions> for svix::api::StreamingEventsCreateOptions {
    fn from(value: StreamingEventsCreateOptions) -> Self {
        let StreamingEventsCreateOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct StreamingEventsArgs {
    #[command(subcommand)]
    pub command: StreamingEventsCommands,
}

#[derive(Subcommand)]
pub enum StreamingEventsCommands {
    /// Iterate over a stream of events.
    ///
    /// The sink must be of type `poller` to use the poller endpoint.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming events get strm_abc000000000000000000 sink_abc000000000000000000\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example response:
{
  \"data\": [{
    \"eventType\": \"user.signup\",
    \"payload\": \"...\",
    \"timestamp\": \"2030-01-01T00:00:00Z\"
  }],
  \"iterator\": \"...\",
  \"done\": true
}\n")]
    Get {
        stream_id: String,
        sink_id: String,
        #[clap(flatten)]
        options: Box<StreamingEventsGetOptions>,
    },
    /// Creates events on the Stream.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming events create strm_abc000000000000000000 {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"events\": [{\"eventType\":\"user.signup\",\"payload\":\"{\\\"email\\\":\\\"test@example.com\\\",\\\"username\\\":\\\"test_user\\\"}\"}],
  \"stream\": {
    \"name\": \"...\",
    \"uid\": \"unique-identifier\",
    \"metadata\": {\"key\": \"...\"}
  }
}\n\nExample response:
{
}\n")]
    Create {
        stream_id: String,
        create_stream_events_in: crate::json::JsonOf<CreateStreamEventsIn>,
        #[clap(flatten)]
        options: Box<StreamingEventsCreateOptions>,
    },
}

impl StreamingEventsCommands {
    pub async fn exec(
        self,
        client: &Svix,
        color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::Get {
                stream_id,
                sink_id,
                options,
            } => {
                let resp = client
                    .streaming()
                    .events()
                    .get(stream_id, sink_id, Some((*options).into()))
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Create {
                stream_id,
                create_stream_events_in,
                options,
            } => {
                let resp = client
                    .streaming()
                    .events()
                    .create(
                        stream_id,
                        create_stream_events_in.into_inner(),
                        Some((*options).into()),
                    )
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
        }

        Ok(())
    }
}
