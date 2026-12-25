// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

use super::operational_webhook_endpoint::OperationalWebhookEndpointArgs;

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct OperationalWebhookArgs {
    #[command(subcommand)]
    pub command: OperationalWebhookCommands,
}

#[derive(Subcommand)]
pub enum OperationalWebhookCommands {
    Endpoint(Box<OperationalWebhookEndpointArgs>),
}

impl OperationalWebhookCommands {
    pub async fn exec(
        self,
        client: &Svix,
        color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::Endpoint(args) => {
                args.command.exec(client, color_mode).await?;
            }
        }

        Ok(())
    }
}
