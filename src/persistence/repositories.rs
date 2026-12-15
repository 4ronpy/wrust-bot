use crate::error::Result;
use crate::persistence::pool::DbPool;
use serde_json::Value;

/// Repository for channel-level configuration.
#[derive(Debug, Clone)]
pub struct ChannelConfigRepository;

impl ChannelConfigRepository {
    pub async fn get(pool: &DbPool, channel_id: i64) -> Result<Option<ChannelConfig>> {
        let row = sqlx::query_as::<_, ChannelConfigRow>(
            "SELECT channel_id, enabled, limits, disabled_commands \
             FROM public.channel_configs WHERE channel_id = $1",
        )
        .bind(channel_id)
        .fetch_optional(pool.as_ref())
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn set_enabled(pool: &DbPool, channel_id: i64, enabled: bool) -> Result<()> {
        sqlx::query(
            "INSERT INTO public.channel_configs (channel_id, enabled) VALUES ($1,$2) \
             ON CONFLICT (channel_id) DO UPDATE SET enabled = EXCLUDED.enabled",
        )
        .bind(channel_id)
        .bind(enabled)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn set_limits(pool: &DbPool, channel_id: i64, limits: &Value) -> Result<()> {
        let raw = limits.to_string();
        sqlx::query(
            "INSERT INTO public.channel_configs (channel_id, enabled, limits, disabled_commands) \
             VALUES ($1, TRUE, $2, '[]') \
             ON CONFLICT (channel_id) DO UPDATE SET limits = EXCLUDED.limits",
        )
        .bind(channel_id)
        .bind(raw)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn set_disabled_commands(
        pool: &DbPool,
        channel_id: i64,
        commands: &[String],
    ) -> Result<()> {
        let raw = serde_json::to_string(commands).unwrap_or_else(|_| "[]".into());
        sqlx::query(
            "INSERT INTO public.channel_configs (channel_id, enabled, limits, disabled_commands) \
             VALUES ($1, TRUE, '{}', $2) \
             ON CONFLICT (channel_id) DO UPDATE SET disabled_commands = EXCLUDED.disabled_commands",
        )
        .bind(channel_id)
        .bind(raw)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    /// Check whether a command may run in a channel and record usage when
    /// allowed. Mirrors the Python channel config behaviour.
    pub async fn check_allowed(
        pool: &DbPool,
        channel_id: i64,
        channel_type: &str,
        command_name: &str,
        user_id: i64,
    ) -> Result<std::result::Result<(), String>> {
        let cfg = match Self::get(pool, channel_id).await? {
            Some(c) => c,
            None => {
                CommandUsageRepository::record(
                    pool,
                    channel_id,
                    channel_type,
                    command_name,
                    user_id,
                )
                .await?;
                return Ok(Ok(()));
            }
        };

        if !cfg.enabled {
            return Ok(Err(format!(
                "Los comandos de {channel_type} están deshabilitados en este canal."
            )));
        }
        if cfg
            .disabled_commands
            .iter()
            .any(|c| c.eq_ignore_ascii_case(command_name))
        {
            return Ok(Err(format!(
                "El comando `{command_name}` está deshabilitado en este canal."
            )));
        }

        if let Some(limit) = cfg.limits.get(channel_type) {
            let max_uses = limit.get("max_uses").and_then(Value::as_i64).unwrap_or(0);
            let window = limit
                .get("time_window")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            if max_uses > 0 && window > 0 {
                let since = chrono::Utc::now() - chrono::Duration::minutes(window);
                let used = CommandUsageRepository::count_type_in_window(
                    pool,
                    channel_id,
                    channel_type,
                    since,
                )
                .await?;
                if used >= max_uses {
                    return Ok(Err(format!(
                        "Se ha alcanzado el límite de {max_uses} comandos de {channel_type} cada {window} minutos."
                    )));
                }
            }
        }

        CommandUsageRepository::record(pool, channel_id, channel_type, command_name, user_id)
            .await?;
        Ok(Ok(()))
    }
}

#[derive(Debug, Clone)]
pub struct ChannelConfig {
    pub channel_id: i64,
    pub enabled: bool,
    pub limits: Value,
    pub disabled_commands: Vec<String>,
}

#[derive(sqlx::FromRow)]
struct ChannelConfigRow {
    channel_id: i64,
    enabled: Option<bool>,
    limits: Option<String>,
    disabled_commands: Option<String>,
}

impl From<ChannelConfigRow> for ChannelConfig {
    fn from(row: ChannelConfigRow) -> Self {
        Self {
            channel_id: row.channel_id,
            enabled: row.enabled.unwrap_or(true),
            limits: row
                .limits
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_else(|| Value::Object(Default::default())),
            disabled_commands: row
                .disabled_commands
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default(),
        }
    }
}

/// Repository for command usage metrics.
#[derive(Debug, Clone)]
pub struct CommandUsageRepository;

impl CommandUsageRepository {
    pub async fn record(
        pool: &DbPool,
        channel_id: i64,
        command_type: &str,
        command_name: &str,
        user_id: i64,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO public.command_usage (channel_id, command_type, command_name, user_id) \
             VALUES ($1,$2,$3,$4)",
        )
        .bind(channel_id)
        .bind(command_type)
        .bind(command_name)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn count_type_in_window(
        pool: &DbPool,
        channel_id: i64,
        command_type: &str,
        since: chrono::DateTime<chrono::Utc>,
    ) -> Result<i64> {
        let row = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM public.command_usage \
             WHERE channel_id=$1 AND command_type=$2 AND used_at > $3",
        )
        .bind(channel_id)
        .bind(command_type)
        .bind(since.naive_utc())
        .fetch_one(pool.as_ref())
        .await?;
        Ok(row)
    }

    pub async fn count_in_window(
        pool: &DbPool,
        channel_id: i64,
        command_name: &str,
        since: chrono::DateTime<chrono::Utc>,
    ) -> Result<i64> {
        let row = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM public.command_usage \
             WHERE channel_id=$1 AND command_name=$2 AND used_at >= $3",
        )
        .bind(channel_id)
        .bind(command_name)
        .bind(since.naive_utc())
        .fetch_one(pool.as_ref())
        .await?;
        Ok(row)
    }
}

/// Repository for key/value staff configuration.
#[derive(Debug, Clone)]
pub struct StaffConfigRepository;

impl StaffConfigRepository {
    pub async fn get(pool: &DbPool, key: &str) -> Result<Option<String>> {
        let value =
            sqlx::query_scalar::<_, String>("SELECT value FROM public.staff_config WHERE key = $1")
                .bind(key)
                .fetch_optional(pool.as_ref())
                .await?;
        Ok(value)
    }

    pub async fn set(pool: &DbPool, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO public.staff_config (key, value) VALUES ($1,$2) \
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = CURRENT_TIMESTAMP",
        )
        .bind(key)
        .bind(value)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }
}

/// Repository for Spotify OAuth state. Consumes atomically with
/// `DELETE ... RETURNING`.
#[derive(Debug, Clone)]
pub struct SpotifyStateRepository;

impl SpotifyStateRepository {
    pub async fn create(pool: &DbPool, state: &str, user_id: i64, expires_at: i64) -> Result<()> {
        sqlx::query(
            "INSERT INTO public.spotify_oauth_state (state, user_id, expires_at) VALUES ($1,$2,$3)",
        )
        .bind(state)
        .bind(user_id)
        .bind(expires_at)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    /// Consume a state row atomically. Returns the user_id only if the row
    /// existed and has not expired.
    pub async fn consume(pool: &DbPool, state: &str, now: i64) -> Result<Option<i64>> {
        let row = sqlx::query_scalar::<_, i64>(
            "DELETE FROM public.spotify_oauth_state \
             WHERE state = $1 AND expires_at >= $2 RETURNING user_id",
        )
        .bind(state)
        .bind(now)
        .fetch_optional(pool.as_ref())
        .await?;
        Ok(row)
    }
}

#[derive(Clone)]
pub struct SpotifyToken {
    pub user_id: i64,
    pub access_token: String,
    pub refresh_token: String,
    pub scope: Option<String>,
    pub expires_at: i64,
}

impl std::fmt::Debug for SpotifyToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpotifyToken")
            .field("user_id", &self.user_id)
            .field("access_token", &"<redacted>")
            .field("refresh_token", &"<redacted>")
            .field("scope", &self.scope)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Repository for Spotify tokens.
#[derive(Debug, Clone)]
pub struct SpotifyTokenRepository;

impl SpotifyTokenRepository {
    pub async fn upsert(pool: &DbPool, token: &SpotifyToken) -> Result<()> {
        sqlx::query(
            "INSERT INTO public.spotify_tokens (user_id, access_token, refresh_token, scope, expires_at) \
             VALUES ($1,$2,$3,$4,$5) \
             ON CONFLICT (user_id) DO UPDATE SET \
               access_token = EXCLUDED.access_token, \
               refresh_token = EXCLUDED.refresh_token, \
               scope = EXCLUDED.scope, \
               expires_at = EXCLUDED.expires_at, \
               updated_at = CURRENT_TIMESTAMP",
        )
        .bind(token.user_id)
        .bind(&token.access_token)
        .bind(&token.refresh_token)
        .bind(&token.scope)
        .bind(token.expires_at)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn get(pool: &DbPool, user_id: i64) -> Result<Option<SpotifyToken>> {
        let row = sqlx::query_as::<_, SpotifyTokenRow>(
            "SELECT user_id, access_token, refresh_token, scope, expires_at \
             FROM public.spotify_tokens WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool.as_ref())
        .await?;

        Ok(row.map(|r| SpotifyToken {
            user_id: r.user_id,
            access_token: r.access_token,
            refresh_token: r.refresh_token,
            scope: r.scope,
            expires_at: r.expires_at,
        }))
    }

    pub async fn delete(pool: &DbPool, user_id: i64) -> Result<()> {
        sqlx::query("DELETE FROM public.spotify_tokens WHERE user_id = $1")
            .bind(user_id)
            .execute(pool.as_ref())
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SpotifyToken;

    #[test]
    fn spotify_token_debug_redacts_token_values() {
        let token = SpotifyToken {
            user_id: 1,
            access_token: "access-secret".into(),
            refresh_token: "refresh-secret".into(),
            scope: Some("user-read-playback-state".into()),
            expires_at: 123,
        };
        let debug = format!("{token:?}");
        assert!(!debug.contains("access-secret"));
        assert!(!debug.contains("refresh-secret"));
        assert!(debug.contains("<redacted>"));
    }
}

#[derive(sqlx::FromRow)]
struct SpotifyTokenRow {
    user_id: i64,
    access_token: String,
    refresh_token: String,
    scope: Option<String>,
    expires_at: i64,
}

#[derive(Debug, Clone)]
pub struct SpotifyWhitelistRepository;

impl SpotifyWhitelistRepository {
    pub async fn add(pool: &DbPool, user_id: i64) -> Result<()> {
        sqlx::query(
            "INSERT INTO public.spotify_whitelist (user_id) VALUES ($1) ON CONFLICT (user_id) DO NOTHING",
        )
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn remove(pool: &DbPool, user_id: i64) -> Result<()> {
        sqlx::query("DELETE FROM public.spotify_whitelist WHERE user_id=$1")
            .bind(user_id)
            .execute(pool.as_ref())
            .await?;
        Ok(())
    }

    pub async fn list(pool: &DbPool) -> Result<Vec<i64>> {
        let rows = sqlx::query_scalar::<_, i64>(
            "SELECT user_id FROM public.spotify_whitelist ORDER BY added_at DESC",
        )
        .fetch_all(pool.as_ref())
        .await?;
        Ok(rows)
    }

    pub async fn is_allowed(pool: &DbPool, user_id: i64) -> Result<bool> {
        let users = Self::list(pool).await?;
        Ok(users.is_empty() || users.contains(&user_id))
    }
}
