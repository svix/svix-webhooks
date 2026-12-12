use anyhow::{Context as _, Result};
use clap::Args;

use crate::{
    config::{get_config_file_path, Config},
    utils::generate_play_token,
};

#[derive(Args)]
pub struct ListenArgs {
    /// The local URL to forward webhooks to
    url: url::Url,
    /// Connect to an existing Play token instead of creating a new one
    #[arg(long, short)]
    token: Option<String>,
    /// Disable TLS certificate verification when connecting to the local URL
    #[arg(long)]
    disable_tls_verification: bool,
}

impl ListenArgs {
    pub async fn exec(self, cfg: &Config) -> Result<()> {
        let (token, allow_token_rotation) = match self.token {
            Some(token) => (token, false),
            None => {
                let token = match cfg.relay_token.as_ref() {
                    Some(token) => token.clone(),
                    None => {
                        let token = generate_play_token()?;
                        save_relay_token(cfg, &token);
                        token
                    }
                };
                (format!("c_{token}"), true)
            }
        };
        crate::relay::listen(
            self.url,
            token,
            allow_token_rotation,
            cfg.relay_debug_hostname.as_deref(),
            cfg.relay_disable_security.unwrap_or_default(),
            self.disable_tls_verification,
        )
        .await?;
        Ok(())
    }
}

/// Persists a newly generated relay token to the config file so that subsequent
/// `listen` invocations reuse the same Play URL. Failures are reported but not fatal.
fn save_relay_token(cfg: &Config, token: &str) {
    let res = get_config_file_path().and_then(|cfg_path| {
        let mut updated_cfg = cfg.clone();
        updated_cfg.relay_token = Some(token.to_owned());
        updated_cfg.save_to_disk(&cfg_path).with_context(|| {
            format!(
                "failed to save relay token to config file at `{}`",
                cfg_path.display()
            )
        })
    });
    if let Err(e) = res {
        eprintln!("{e:#}");
    }
}
