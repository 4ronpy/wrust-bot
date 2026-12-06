use std::collections::HashSet;
use std::fmt;

/// Centralised, env-var based configuration.
///
/// Secrets are mandatory; there are no fallback credentials. The struct is
/// separate from any bot-specific constants (colours, footer text) which live
/// in `crate::discord::responses`.
#[derive(Clone)]
pub struct BotConfig {
    /// Discord bot token. Must be supplied; the bot refuses to start without it.
    pub discord_token: String,

    /// PostgreSQL connection string.
    pub database_url: String,

    /// Command prefix (default: `w.`).
    pub prefix: String,

    /// comma-separated list of Discord user IDs that are bot owners.
    pub owner_ids: Vec<u64>,

    /// Guild ID where development/guild commands are registered.
    /// If absent, no guild commands are registered automatically.
    pub dev_guild_id: Option<u64>,

    /// Optional channel used for automatic ban logs.
    pub ban_log_channel_id: Option<u64>,

    /// Tenor API key. Optional; GIF commands fall back to other providers
    /// when it is missing.
    pub tenor_api_key: Option<String>,

    /// Spotify OAuth credentials. Required only for the Spotify domain.
    pub spotify_client_id: Option<String>,
    pub spotify_client_secret: Option<String>,

    /// Public base URL used for the Spotify OAuth callback.
    pub public_url: Option<String>,

    /// Exact Spotify redirect URI registered in the Spotify dashboard.
    pub spotify_redirect_uri: Option<String>,

    /// Privacy policy URL shown by `/privacidad`.
    pub privacy_policy_url: String,

    /// Log filter directive, e.g. `westbot=debug,info`.
    pub log_filter: String,

    /// Explicitly enable the Axum Spotify callback server.
    pub spotify_enable_web: bool,

    /// Explicitly synchronise global slash commands during startup.
    pub register_global_commands: bool,

    /// Explicitly run SQLx migrations during startup.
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

fn env_string(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn env_optional_u64(name: &str) -> crate::error::Result<Option<u64>> {
    match env_string(name) {
        Some(value) => value.parse::<u64>().map(Some).map_err(|_| {
            crate::error::BotError::Config(format!("{name} must be a valid Discord snowflake"))
        }),
        None => Ok(None),
    }
}

fn env_u64_list(name: &str) -> crate::error::Result<Vec<u64>> {
    match env_string(name) {
        Some(value) => value
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(|part| {
                part.parse::<u64>().map_err(|_| {
                    crate::error::BotError::Config(format!(
                        "{name} must contain comma-separated Discord IDs"
                    ))
                })
            })
            .collect(),
        None => Ok(Vec::new()),
    }
}

fn env_bool(name: &str) -> bool {
    env_string(name)
        .map(|value| {
            matches!(
                value.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

impl BotConfig {
    /// Load configuration from the environment using standard variable names.
    pub fn from_env() -> crate::error::Result<Self> {
        let _ = dotenvy::dotenv();

        let mut cfg = BotConfig {
            discord_token: env_string("DISCORD_TOKEN").unwrap_or_default(),
            database_url: env_string("DATABASE_URL").unwrap_or_default(),
            prefix: env_string("PREFIX").unwrap_or_else(default_prefix),
            owner_ids: env_u64_list("OWNER_IDS")?,
            dev_guild_id: env_optional_u64("DEV_GUILD_ID")?,
            ban_log_channel_id: env_optional_u64("BAN_LOG_CHANNEL_ID")?,
            tenor_api_key: env_string("TENOR_API_KEY"),
            spotify_client_id: env_string("SPOTIFY_CLIENT_ID"),
            spotify_client_secret: env_string("SPOTIFY_CLIENT_SECRET"),
            public_url: env_string("PUBLIC_URL"),
            spotify_redirect_uri: env_string("SPOTIFY_REDIRECT_URI"),
            privacy_policy_url: env_string("PRIVACY_POLICY_URL")
                .unwrap_or_else(default_privacy_url),
            log_filter: env_string("LOG_FILTER").unwrap_or_else(default_log_filter),
            spotify_enable_web: env_bool("SPOTIFY_ENABLE_WEB"),
            register_global_commands: env_bool("REGISTER_GLOBAL_COMMANDS"),
            run_migrations: env_bool("RUN_MIGRATIONS"),
        };

        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&mut self) -> crate::error::Result<()> {
        if self.discord_token.trim().is_empty() {
            return Err(crate::error::BotError::Config(
                "DISCORD_TOKEN is required".into(),
            ));
        }
        if self.database_url.trim().is_empty() {
            return Err(crate::error::BotError::Config(
                "DATABASE_URL is required".into(),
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
