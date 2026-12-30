// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

#[derive(Args, Clone)]
pub struct ManagementAuthenticationApiKeyExpireOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<ManagementAuthenticationApiKeyExpireOptions>
    for svix::api::ManagementAuthenticationApiKeyExpireOptions
{
    fn from(value: ManagementAuthenticationApiKeyExpireOptions) -> Self {
        let ManagementAuthenticationApiKeyExpireOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args, Clone)]
pub struct ManagementAuthenticationApiKeyListOptions {
    /// Limit the number of returned items
    #[arg(long)]
    pub limit: Option<u64>,

    /// The iterator returned from a prior invocation
    #[arg(long)]
    pub iterator: Option<String>,

    /// The sorting order of the returned items
    #[arg(long)]
    pub order: Option<Ordering>,
}

impl From<ManagementAuthenticationApiKeyListOptions>
    for svix::api::ManagementAuthenticationApiKeyListOptions
{
    fn from(value: ManagementAuthenticationApiKeyListOptions) -> Self {
        let ManagementAuthenticationApiKeyListOptions {
            limit,
            iterator,
            order,
        } = value;
        Self {
            limit,
            iterator,
            order,
        }
    }
}

#[derive(Args, Clone)]
pub struct ManagementAuthenticationApiKeyCreateOptions {
    #[arg(long)]
    pub idempotency_key: Option<String>,
}

impl From<ManagementAuthenticationApiKeyCreateOptions>
    for svix::api::ManagementAuthenticationApiKeyCreateOptions
{
    fn from(value: ManagementAuthenticationApiKeyCreateOptions) -> Self {
        let ManagementAuthenticationApiKeyCreateOptions { idempotency_key } = value;
        Self { idempotency_key }
    }
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct ManagementAuthenticationApiKeyArgs {
    #[command(subcommand)]
    pub command: ManagementAuthenticationApiKeyCommands,
}

#[derive(Subcommand)]
pub enum ManagementAuthenticationApiKeyCommands {
    /// Expire the selected API key.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix management authentication api-key expire ENV_ID KEY_ID {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"expiry\": 60
}\n")]
    Expire {
        env_id: String,
        key_id: String,
        api_key_expire_in: Option<crate::json::JsonOf<ApiKeyExpireIn>>,
        #[clap(flatten)]
        options: Box<ManagementAuthenticationApiKeyExpireOptions>,
    },
    /// Get an API key.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix management authentication api-key get ENV_ID KEY_ID\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example response:
{
  \"censoredToken\": \"testsk_...QeUa.eu\",
  \"id\": \"key_1srOrx2ZWZBpBUvZwXKQmoEYga2\",
  \"name\": \"Production\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"expiresAt\": \"2030-01-01T00:00:00Z\",
  \"scopes\": [\"message:Read\"]
}\n")]
    Get { env_id: String, key_id: String },
    /// Update an API key.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix management authentication api-key update ENV_ID KEY_ID {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"Production\"
}\n\nExample response:
{
  \"censoredToken\": \"testsk_...QeUa.eu\",
  \"id\": \"key_1srOrx2ZWZBpBUvZwXKQmoEYga2\",
  \"name\": \"Production\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"expiresAt\": \"2030-01-01T00:00:00Z\",
  \"scopes\": [\"message:Read\"]
}\n")]
    Update {
        env_id: String,
        key_id: String,
        api_key_update: crate::json::JsonOf<ApiKeyUpdate>,
    },
    /// Patch an API key.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix management authentication api-key patch ENV_ID KEY_ID {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"Production\",
  \"scopes\": [\"message:Read\"]
}\n\nExample response:
{
  \"censoredToken\": \"testsk_...QeUa.eu\",
  \"id\": \"key_1srOrx2ZWZBpBUvZwXKQmoEYga2\",
  \"name\": \"Production\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"expiresAt\": \"2030-01-01T00:00:00Z\",
  \"scopes\": [\"message:Read\"]
}\n")]
    Patch {
        env_id: String,
        key_id: String,
        api_key_patch: Option<crate::json::JsonOf<ApiKeyPatch>>,
    },
    /// List all API keys.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix management authentication api-key list ENV_ID\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example response:
{
  \"data\": [{
    \"censoredToken\": \"testsk_...QeUa.eu\",
    \"id\": \"key_1srOrx2ZWZBpBUvZwXKQmoEYga2\",
    \"name\": \"Production\",
    \"createdAt\": \"2030-01-01T00:00:00Z\",
    \"expiresAt\": \"2030-01-01T00:00:00Z\",
    \"scopes\": [\"message:Read\"]
  }],
  \"iterator\": \"iterator\",
  \"prevIterator\": \"-iterator\",
  \"done\": true
}\n")]
    List {
        env_id: String,
        #[clap(flatten)]
        options: Box<ManagementAuthenticationApiKeyListOptions>,
    },
    /// Create a new API key.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix management authentication api-key create ENV_ID {...}\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    #[command(after_help = "Example body:
{
  \"name\": \"Production\",
  \"scopes\": [\"message:Read\"]
}\n\nExample response:
{
  \"token\": \"testsk_2Y8qN3vL9pKxR4mT6wHcQeUa.eu\",
  \"id\": \"key_1srOrx2ZWZBpBUvZwXKQmoEYga2\",
  \"name\": \"Production\",
  \"createdAt\": \"2030-01-01T00:00:00Z\",
  \"expiresAt\": \"2030-01-01T00:00:00Z\",
  \"scopes\": [\"message:Read\"]
}\n")]
    Create {
        env_id: String,
        api_key_in: crate::json::JsonOf<ApiKeyIn>,
        #[clap(flatten)]
        options: Box<ManagementAuthenticationApiKeyCreateOptions>,
    },
}

impl ManagementAuthenticationApiKeyCommands {
    pub async fn exec(
        self,
        client: &Svix,
        color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::Expire {
                env_id,
                key_id,
                api_key_expire_in,
                options,
            } => {
                client
                    .management()
                    .authentication()
                    .api_key()
                    .expire(
                        env_id,
                        key_id,
                        api_key_expire_in.unwrap_or_default().into_inner(),
                        Some((*options).into()),
                    )
                    .await?;
            }
            Self::Get { env_id, key_id } => {
                let resp = client
                    .management()
                    .authentication()
                    .api_key()
                    .get(env_id, key_id)
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Update {
                env_id,
                key_id,
                api_key_update,
            } => {
                let resp = client
                    .management()
                    .authentication()
                    .api_key()
                    .update(env_id, key_id, api_key_update.into_inner())
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Patch {
                env_id,
                key_id,
                api_key_patch,
            } => {
                let resp = client
                    .management()
                    .authentication()
                    .api_key()
                    .patch(
                        env_id,
                        key_id,
                        api_key_patch.unwrap_or_default().into_inner(),
                    )
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::List { env_id, options } => {
                let resp = client
                    .management()
                    .authentication()
                    .api_key()
                    .list(env_id, Some((*options).into()))
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
            Self::Create {
                env_id,
                api_key_in,
                options,
            } => {
                let resp = client
                    .management()
                    .authentication()
                    .api_key()
                    .create(env_id, api_key_in.into_inner(), Some((*options).into()))
                    .await?;
                crate::json::print_json_output(&resp, color_mode)?;
            }
        }

        Ok(())
    }
}
