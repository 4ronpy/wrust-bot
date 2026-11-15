use serde::Deserialize;
use std::collections::HashSet;
use std::fmt;

/// Centralised, env-var based configuration.
///
/// Secrets are mandatory; there are no fallback credentials. The struct is
/// separate from any bot-specific constants (colours, footer text) which live
/// in `crate::discord::responses`.
#[derive(Clone, Deserialize)]
pub struct BotConfig {
    /// Discord bot token. Must be supplied; the bot refuses to start without it.
    pub discord_token: String,

    /// PostgreSQL connection string.
    #[serde(alias = "DATABASE_URL")]
    pub database_url: String,

    /// Command prefix (default: `w.`).
    #[serde(default = "default_prefix")]
    pub prefix: String,

    /// comma-separated list of Discord user IDs that are bot owners.
    #[serde(default, with = "crate::shared::serde_comma_u64")]
    pub owner_ids: Vec<u64>,

    /// Guild ID where development/guild commands are registered.
    /// If absent, no guild commands are registered automatically.
    #[serde(default)]
    pub dev_guild_id: Option<u64>,

    /// Optional channel used for automatic ban logs.
    #[serde(default)]
    pub ban_log_channel_id: Option<u64>,

    /// Tenor API key. Optional; GIF commands fall back to other providers
    /// when it is missing.
    #[serde(default)]
    pub tenor_api_key: Option<String>,

    /// Spotify OAuth credentials. Required only for the Spotify domain.
    #[serde(default)]
    pub spotify_client_id: Option<String>,
    #[serde(default)]
    pub spotify_client_secret: Option<String>,

    /// Public base URL used for the Spotify OAuth callback.
    #[serde(default)]
    pub public_url: Option<String>,

    /// Exact Spotify redirect URI registered in the Spotify dashboard.
    #[serde(default)]
    pub spotify_redirect_uri: Option<String>,

    /// Privacy policy URL shown by `/privacidad`.
    #[serde(default = "default_privacy_url")]
    pub privacy_policy_url: String,

    /// Log filter directive, e.g. `westbot=debug,info`.
    #[serde(default = "default_log_filter")]
    pub log_filter: String,

    /// Explicitly enable the Axum Spotify callback server.
    #[serde(default)]
    pub spotify_enable_web: bool,

    /// Explicitly synchronise global slash commands during startup.
    #[serde(default)]
    pub register_global_commands: bool,

    /// Explicitly run SQLx migrations during startup.
    #[serde(default)]
    pub run_migrations: bool,
}

impl fmt::Debug for BotConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BotConfig")
            .field("discord_token", &"<redacted>")
            .field("database_url", &"<redacted>")
            .field("prefix", &self.prefix)
            .field("owner_count", &self.owner_ids.len())
            .field("dev_guild_id", &self.dev_guild_id)
            .field("ban_log_channel_id", &self.ban_log_channel_id)
            .field(
                "tenor_api_key",
                &self.tenor_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "spotify_client_id",
                &self.spotify_client_id.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "spotify_client_secret",
                &self.spotify_client_secret.as_ref().map(|_| "<redacted>"),
            )
            .field("public_url", &self.public_url)
            .field("spotify_redirect_uri", &self.spotify_redirect_uri)
            .field("privacy_policy_url", &self.privacy_policy_url)
            .field("log_filter", &self.log_filter)
            .field("spotify_enable_web", &self.spotify_enable_web)
            .field("register_global_commands", &self.register_global_commands)
            .field("run_migrations", &self.run_migrations)
            .finish()
    }
}

fn default_prefix() -> String {
    "w.".to_string()
}

fn default_log_filter() -> String {
    "rustbot=info".to_string()
}

fn default_privacy_url() -> String {
    "https://github.com/4ronpy/westbot-privacy/blob/main/PRIVACY.md".to_string()
}

impl BotConfig {
    /// Load configuration from the environment. Variables may be prefixed with
    /// `RUSTBOT_` to keep this process' credentials separate from WestBot.
    pub fn from_env() -> crate::error::Result<Self> {
        // Build a layered source: .env (optional), then env vars.
        // We intentionally do not embed any secrets here.
        let _ = dotenvy::dotenv();
        let mut builder = config::Config::builder();

        if let Ok(path) = std::env::var("RUSTBOT_CONFIG") {
            builder = builder.add_source(config::File::with_name(&path).required(false));
        }

        builder = builder.add_source(
            config::Environment::with_prefix("RUSTBOT")
                .prefix_separator("_")
                .separator("__")
                .try_parsing(true),
        );

        // Keep the standard Discord token and Heroku PostgreSQL variables as
        // compatibility fallbacks. Spotify/API secrets and owner/channel IDs
        // must use the RustBot-specific prefix to avoid accidental sharing.
        for (field, names) in [
            ("discord_token", &["DISCORD_TOKEN"][..]),
            ("database_url", &["DATABASE_URL"][..]),
            ("privacy_policy_url", &["PRIVACY_POLICY_URL"][..]),
        ] {
            let prefixed = format!("RUSTBOT_{}", field.to_uppercase());
            if std::env::var(&prefixed).is_ok() {
                continue;
            }
            if let Some(value) = names.iter().find_map(|name| std::env::var(name).ok()) {
                builder = builder
                    .set_override(field, value)
                    .map_err(|e| crate::error::BotError::Config(e.to_string()))?;
            }
        }

        let settings = builder
            .build()
            .map_err(|e| crate::error::BotError::Config(e.to_string()))?;

        let mut cfg: BotConfig = settings
            .try_deserialize()
            .map_err(|e| crate::error::BotError::Config(e.to_string()))?;

        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&mut self) -> crate::error::Result<()> {
        if self.discord_token.trim().is_empty() {
            return Err(crate::error::BotError::Config(
                "DISCORD_TOKEN / RUSTBOT_DISCORD_TOKEN is required".into(),
            ));
        }
        if self.database_url.trim().is_empty() {
            return Err(crate::error::BotError::Config(
                "DATABASE_URL / RUSTBOT_DATABASE_URL is required".into(),
            ));
        }

        // Strip accidental whitespace from secrets.
        self.discord_token = self.discord_token.trim().to_string();
        self.database_url = self.database_url.trim().to_string();
        self.prefix = self.prefix.trim().to_string();

        if self.owner_ids.is_empty() {
            tracing::warn!("No owner_ids configured; owner-only commands will be unreachable");
        }

        Ok(())
    }

    /// Returns true if the given Discord user ID is an owner.
    pub fn is_owner(&self, user_id: u64) -> bool {
        self.owner_ids.contains(&user_id)
    }

    /// Returns a set of owner IDs for cheap membership checks.
    pub fn owner_id_set(&self) -> HashSet<u64> {
        self.owner_ids.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::BotConfig;

    #[test]
    fn debug_output_redacts_credentials() {
        let config = BotConfig {
            discord_token: "discord-secret-token".into(),
            database_url: "postgres://user:password@example.invalid/db".into(),
            prefix: "w.".into(),
            owner_ids: vec![1],
            dev_guild_id: None,
            ban_log_channel_id: None,
            tenor_api_key: Some("tenor-secret".into()),
            spotify_client_id: Some("spotify-id".into()),
            spotify_client_secret: Some("spotify-secret".into()),
            public_url: None,
            spotify_redirect_uri: None,
            privacy_policy_url: "https://example.invalid/privacy".into(),
            log_filter: "rustbot=info".into(),
            spotify_enable_web: false,
            register_global_commands: false,
            run_migrations: false,
        };
        let debug = format!("{config:?}");
        for secret in [
            "discord-secret-token",
            "password@example.invalid",
            "tenor-secret",
            "spotify-secret",
        ] {
            assert!(!debug.contains(secret));
        }
        assert!(debug.contains("<redacted>"));
    }
}
