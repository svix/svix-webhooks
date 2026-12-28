// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

use super::management_authentication_api_key::ManagementAuthenticationApiKeyArgs;

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct ManagementAuthenticationArgs {
    #[command(subcommand)]
    pub command: ManagementAuthenticationCommands,
}

#[derive(Subcommand)]
pub enum ManagementAuthenticationCommands {
    ApiKey(Box<ManagementAuthenticationApiKeyArgs>),
}

impl ManagementAuthenticationCommands {
    pub async fn exec(
        self,
        client: &Svix,
        color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::ApiKey(args) => {
                args.command.exec(client, color_mode).await?;
            }
        }

        Ok(())
    }
}
