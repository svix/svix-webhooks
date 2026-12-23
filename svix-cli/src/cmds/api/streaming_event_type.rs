// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

#[derive(Args, Clone)]
pub struct StreamingEventTypeListOptions {
    /// Limit the number of returned items
    #[arg(long)]
    pub limit: Option<u64>,

    /// The iterator returned from a prior invocation
    #[arg(long)]
    pub iterator: Option<String>,

    /// The sorting order of the returned items
    #[arg(long)]
    pub order: Option<Ordering>,

    /// Include archived items in the response.
    ///
    /// Deprecated, use `archive_status` instead. Ignored when `archive_status` is set.
    #[arg(long)]
    pub include_archived: Option<bool>,

    /// Which items to include based on whether they are archived.
    ///
    /// Defaults to `active`.
    #[arg(long)]
    pub archive_status: Option<ArchiveStatus>,
}

impl From<StreamingEventTypeListOptions> for svix::api::StreamingEventTypeListOptions {
    fn from(value: StreamingEventTypeListOptions) -> Self {
        let StreamingEventTypeListOptions {
            limit,
            iterator,
            order,
            include_archived,
            archive_status,
        } = value;
        Self {
            limit,
            iterator,
            order,
            include_archived,
            archive_status,
        }
    }
}

#[derive(Args, Clone)]
pub struct StreamingEventTypeCreateOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<StreamingEventTypeCreateOptions> for svix::api::StreamingEventTypeCreateOptions {
    fn from(value: StreamingEventTypeCreateOptions) -> Self {
        let StreamingEventTypeCreateOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args, Clone)]
pub struct StreamingEventTypeDeleteOptions {
    /// Entirely delete the event type, rather than archiving it.
    #[arg(long)]
    pub expunge: Option<bool>,
}

impl From<StreamingEventTypeDeleteOptions> for svix::api::StreamingEventTypeDeleteOptions {
    fn from(value: StreamingEventTypeDeleteOptions) -> Self {
        let StreamingEventTypeDeleteOptions { expunge } = value;
        Self { expunge }
    }
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct StreamingEventTypeArgs {
    #[command(subcommand)]
    pub command: StreamingEventTypeCommands,
}

#[derive(Subcommand)]
pub enum StreamingEventTypeCommands {
    /// List of all the organization's event types for streaming.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming event-type list\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example response:
{
  \"data\": [{
    \"name\": \"user.signup\",
    \"description\": \"...\",
    \"createdAt\": \"2030-01-01T00:00:00Z\",
    \"updatedAt\": \"2030-01-01T00:00:00Z\",
    \"deprecated\": true,
    \"archived\": true,
    \"featureFlags\": [\"cool-new-feature\"],
    \"featureFlagsQuery\": \"...\"
  }],
  \"iterator\": \"iterator\",
  \"prevIterator\": \"-iterator\",
  \"done\": true
}\n")]
    List {
        #[clap(flatten)]
        options: Box<StreamingEventTypeListOptions>,
    },
    /// Create an event type for Streams.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming event-type create {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"user.signup\",
  \"description\": \"...\",
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\",
  \"deprecated\": true,
  \"archived\": true
}\n\nExample response:
{
  \"name\": \"user.signup\",
  \"description\": \"...\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"updatedAt\": \"2030-01-01T00:00:00Z\",
  \"deprecated\": true,
  \"archived\": true,
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\"
}\n")]
    Create {
        stream_event_type_in: crate::json::JsonOf<StreamEventTypeIn>,
        #[clap(flatten)]
        options: Box<StreamingEventTypeCreateOptions>,
    },
    /// Get an event type.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming event-type get NAME\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example response:
{
  \"name\": \"user.signup\",
  \"description\": \"...\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"updatedAt\": \"2030-01-01T00:00:00Z\",
  \"deprecated\": true,
  \"archived\": true,
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\"
}\n")]
    Get { name: String },
    /// Create or update or create a event type for Streams.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming event-type upsert NAME {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"user.signup\",
  \"description\": \"...\",
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\",
  \"deprecated\": true,
  \"archived\": true
}\n\nExample response:
{
  \"name\": \"user.signup\",
  \"description\": \"...\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"updatedAt\": \"2030-01-01T00:00:00Z\",
  \"deprecated\": true,
  \"archived\": true,
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\"
}\n")]
    Upsert {
        name: String,
        stream_event_type_in: crate::json::JsonOf<StreamEventTypeIn>,
    },
    /// Archive an event type.
    ///
    /// An event type can be unarchived with the
    /// [patch operation](#operation/v1.streaming.event-type.patch) by setting `archived` to `false`.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming event-type delete NAME\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    Delete {
        name: String,
        #[clap(flatten)]
        options: Box<StreamingEventTypeDeleteOptions>,
    },
    /// Patch an event type for Streams.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix streaming event-type patch NAME {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"description\": \"...\",
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\",
  \"deprecated\": true,
  \"archived\": true
}\n\nExample response:
{
  \"name\": \"user.signup\",
  \"description\": \"...\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"updatedAt\": \"2030-01-01T00:00:00Z\",
  \"deprecated\": true,
  \"archived\": true,
  \"featureFlags\": [\"cool-new-feature\"],
  \"featureFlagsQuery\": \"...\"
}\n")]
    Patch {
        name: String,
        stream_event_type_patch: Option<crate::json::JsonOf<StreamEventTypePatch>>,
    },
}

impl StreamingEventTypeCommands {
    pub async fn exec(
        self,
        client: &Svix,
        color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::List { options } => {
                let resp = client
                    .streaming()
                    .event_type()
                    .list(Some((*options).into()))
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Create {
                stream_event_type_in,
                options,
            } => {
                let resp = client
                    .streaming()
                    .event_type()
                    .create(stream_event_type_in.into_inner(), Some((*options).into()))
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Get { name } => {
                let resp = client.streaming().event_type().get(name).await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Upsert {
                name,
                stream_event_type_in,
            } => {
                let resp = client
                    .streaming()
                    .event_type()
                    .upsert(name, stream_event_type_in.into_inner())
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Delete { name, options } => {
                client
                    .streaming()
                    .event_type()
                    .delete(name, Some((*options).into()))
                    .await?;
            }
            Self::Patch {
                name,
                stream_event_type_patch,
            } => {
                let resp = client
                    .streaming()
                    .event_type()
                    .patch(
                        name,
                        stream_event_type_patch.unwrap_or_default().into_inner(),
                    )
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
        }

        Ok(())
    }
}
