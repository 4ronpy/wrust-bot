use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::error::BotError;
use crate::integrations::gifs::GifService;
use crate::integrations::spotify::SpotifyClient;
use crate::persistence::pool::DbPool;
use crate::shared::config::BotConfig;

#[derive(Debug, Clone)]
pub struct AfkEntry {
    pub reason: String,
    pub since: chrono::DateTime<chrono::Utc>,
    pub set_message_id: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct PendingReminder {
    pub user_id: u64,
    pub command_id: i32,
    pub command: String,
    pub target_user: Option<String>,
    pub reason: Option<String>,
    pub channel_id: u64,
    pub original_msg_id: Option<u64>,
    pub guild_id: Option<u64>,
    pub original_channel_id: Option<u64>,
    pub channel_name: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct ReportDraft {
    pub user_id: u64,
    pub command_id: i32,
    pub command: String,
    pub target_user: Option<String>,
    pub reason: Option<String>,
    pub evidence_url: String,
    pub channel_name: String,
    pub support_channel_id: u64,
    pub guild_id: Option<u64>,
    pub original_msg_id: Option<u64>,
}

/// Shared application state passed to Poise commands and event handlers.
pub struct Data {
    pub config: BotConfig,
    pub pool: DbPool,
    pub http: reqwest::Client,
    pub discord_http: Arc<poise::serenity_prelude::Http>,
    pub gifs: GifService,
    pub spotify: Option<SpotifyClient>,
    pub started_at: Instant,
    pub afk: Arc<Mutex<HashMap<u64, AfkEntry>>>,
    pub pending_reminders: Arc<Mutex<HashMap<u64, PendingReminder>>>,
    pub report_drafts: Arc<Mutex<HashMap<i32, ReportDraft>>>,
}

impl std::fmt::Debug for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Data")
            .field("config", &self.config)
            .field("pool", &self.pool)
            .field("started_at", &self.started_at)
            .finish_non_exhaustive()
    }
}

impl Data {
    pub fn new(
        config: BotConfig,
        pool: DbPool,
        http: reqwest::Client,
        discord_http: Arc<poise::serenity_prelude::Http>,
        spotify: Option<SpotifyClient>,
    ) -> Self {
        Self {
            gifs: GifService::new(http.clone()),
            config,
            pool,
            http,
            discord_http,
            spotify,
            started_at: Instant::now(),
            afk: Arc::new(Mutex::new(HashMap::new())),
            pending_reminders: Arc::new(Mutex::new(HashMap::new())),
            report_drafts: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn arc(self) -> Arc<Self> {
        Arc::new(self)
    }
}

impl Clone for Data {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            pool: self.pool.clone(),
            http: self.http.clone(),
            discord_http: self.discord_http.clone(),
            gifs: self.gifs.clone(),
            spotify: self.spotify.clone(),
            started_at: self.started_at,
            afk: self.afk.clone(),
            pending_reminders: self.pending_reminders.clone(),
            report_drafts: self.report_drafts.clone(),
        }
    }
}

/// Central error handler used by Poise for prefix, slash and component errors.
pub async fn on_error(error: poise::FrameworkError<'_, Data, BotError>) {
    match error {
        poise::FrameworkError::Setup { error, .. } => {
            tracing::error!(error = %error, "framework setup failed");
        }
        poise::FrameworkError::Command { error, ctx, .. } => {
            tracing::error!(
                command = %ctx.command().qualified_name,
                user = %ctx.author().id,
                detail = %error.log_detail(),
                "command failed"
            );
            let public = error.public_message();
            if let Err(e) = crate::discord::responses::reply_ephemeral(ctx, public).await {
                tracing::error!(error = %e, "failed to send error reply");
            }
        }
        poise::FrameworkError::CommandCheckFailed { error, ctx, .. } => {
            if let Some(error) = &error {
                tracing::warn!(
                    command = %ctx.command().qualified_name,
                    detail = %error.log_detail(),
                    "command check failed"
                );
            }
            let msg = error
                .map(|e| e.public_message())
                .unwrap_or_else(|| "No puedes usar este comando.".into());
            if let Err(e) = crate::discord::responses::reply_ephemeral(ctx, msg).await {
                tracing::error!(error = %e, "failed to send check-failed reply");
            }
        }
        poise::FrameworkError::ArgumentParse {
            error, input, ctx, ..
        } => {
            tracing::debug!(error = %error, input = ?input, "argument parse failed");
            let _ = crate::discord::responses::reply_ephemeral(
                ctx,
                format!("No entendí uno de los argumentos: {error}"),
            )
            .await;
        }
        poise::FrameworkError::CooldownHit {
            remaining_cooldown,
            ctx,
            ..
        } => {
            let secs = remaining_cooldown.as_secs();
            let _ = crate::discord::responses::reply_ephemeral(
                ctx,
                format!("Espera {secs}s antes de volver a usar este comando."),
            )
            .await;
        }
        poise::FrameworkError::MissingBotPermissions {
            missing_permissions,
            ctx,
            ..
        } => {
            let bits = missing_permissions.bits();
            let _ = crate::discord::responses::reply_ephemeral(
                ctx,
                format!("Me faltan permisos: {bits}"),
            )
            .await;
        }
        poise::FrameworkError::MissingUserPermissions {
            missing_permissions,
            ctx,
            ..
        } => {
            let bits = missing_permissions.map(|p| p.bits()).unwrap_or(0);
            let _ = crate::discord::responses::reply_ephemeral(
                ctx,
                format!("Te faltan permisos: {bits}"),
            )
            .await;
        }
        other => {
            tracing::error!(error = ?other, "unhandled framework error");
            if let Some(ctx) = other.ctx() {
                let _ = crate::discord::responses::reply_ephemeral(
                    ctx,
                    "Ocurrió un error al procesar la interacción. Inténtalo de nuevo.",
                )
                .await;
            }
        }
    }
}

/// Build the Poise framework with a fixed command tree.
pub fn framework(
    data: Data,
    commands: Vec<poise::Command<Data, BotError>>,
) -> poise::Framework<Data, BotError> {
    poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands,
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some(data.config.prefix.clone().into()),
                additional_prefixes: vec![poise::Prefix::Literal("W.")],
                mention_as_prefix: true,
                edit_tracker: None,
                case_insensitive_commands: true,
                ..Default::default()
            },
            on_error: |error| Box::pin(on_error(error)),
            event_handler: crate::discord::events::poise_event_handler,
            pre_command: |ctx| {
                Box::pin(async move {
                    tracing::info!(
                        command = %ctx.command().qualified_name,
                        user = %ctx.author().id,
                        "invoked command"
                    );
                })
            },
            post_command: |ctx| {
                Box::pin(async move {
                    tracing::debug!(
                        command = %ctx.command().qualified_name,
                        "command completed"
                    );
                })
            },
            ..Default::default()
        })
        .setup(move |_ctx, _ready, _framework| {
            let data = data.clone();
            Box::pin(async move { Ok(data) })
        })
        .build()
}
