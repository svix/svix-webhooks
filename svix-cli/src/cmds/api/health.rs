// this file is @generated

#![allow(unknown_lints)]
#![allow(clippy::large_unopt_stack_frames)]

use clap::{Args, Subcommand};
use svix::api::Svix;
#[allow(unused_imports)]
use svix::models::*;

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, flatten_help = true)]
pub struct HealthArgs {
    #[command(subcommand)]
    pub command: HealthCommands,
}

#[derive(Subcommand)]
pub enum HealthCommands {
    /// Verify the API server is up and running.
    #[command(help_template = concat!(
            "{about-with-newline}\n",
            "{usage-heading} {usage}\n\n",
            "Example: svix health get\n",
            "{after-help}",
            "\n",
            "{all-args}",
        ))]
    Get {},
}

impl HealthCommands {
    pub async fn exec(
        self,
        client: &Svix,
        _color_mode: colored_json::ColorMode,
    ) -> anyhow::Result<()> {
        match self {
            Self::Get {} => {
                client.health().get().await?;
            }
        }

        Ok(())
    }
}
