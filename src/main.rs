pub mod app;
pub mod discord;
pub mod error;
pub mod http;
pub mod integrations;
pub mod jobs;
pub mod persistence;
pub mod shared;

use crate::app::Data;
use crate::error::BotError;
use crate::integrations::spotify::SpotifyClient;
use crate::persistence::pool::{migrate, DbPool};
use crate::shared::config::BotConfig;
use crate::shared::http::http_client;
use anyhow::Context as _;
use poise::serenity_prelude as serenity;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let args: Vec<String> = std::env::args().collect();
    let cli_migrate = matches!(
        args.get(1).map(String::as_str),
        Some("migrate") | Some("--migrate")
    );

    if cli_migrate {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("rustbot=info")),
            )
            .init();
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| BotError::Config("DATABASE_URL is required for migrations".into()))
            .context("migration database configuration")?;
        let pool = DbPool::connect(&database_url).await?;
        migrate(pool.inner()).await?;
        tracing::info!("migrations applied");
        return Ok(());
    }

    let config = BotConfig::from_env().context("loading RustBot configuration")?;

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&config.log_filter)),
        )
        .init();

    tracing::info!(
        owners = config.owner_ids.len(),
        token_configured = true,
        "starting rustbot"
    );

    let pool = DbPool::connect(&config.database_url)
        .await
        .context("connecting to the configured PostgreSQL database")?;
    tracing::info!("database pool created");

    let env_migrate = std::env::var("RUN_MIGRATIONS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if env_migrate || config.run_migrations {
        tracing::warn!("running SQLx migrations because they were explicitly requested");
        migrate(pool.inner()).await?;
    } else {
        tracing::info!("SQLx migrations not run; use `rustbot migrate` or RUN_MIGRATIONS=1");
    }

    let http = http_client()?;
    let spotify = match (
        &config.spotify_client_id,
        &config.spotify_client_secret,
        spotify_redirect_uri(&config),
    ) {
        (Some(client_id), Some(secret), Some(redirect_uri)) => Some(SpotifyClient::new(
            http.clone(),
            client_id.clone(),
            secret.clone(),
            redirect_uri,
        )),
        _ => {
            tracing::warn!("Spotify no configurado; comandos de Spotify deshabilitados");
            None
        }
    };

    let discord_http = std::sync::Arc::new(serenity::Http::new(&config.discord_token));
    let data = Data::new(
        config.clone(),
        pool.clone(),
        http.clone(),
        discord_http,
        spotify.clone(),
    );
    let commands = crate::discord::commands::command_tree();
    let framework = crate::app::framework(data.clone(), commands);

    let intents = crate::discord::gateway_intents();
    let mut client = serenity::Client::builder(&config.discord_token, intents)
        .framework(framework)
        .event_handler_arc(Arc::new(crate::discord::events::WestbotEventHandler))
        .await
        .map_err(BotError::Discord)?;

    // Serenity only learns the application ID when the gateway READY event
    // arrives, but command registration happens before client.start(). Resolve
    // it explicitly first; otherwise every command PUT fails with
    // ApplicationIdMissing and Discord keeps the old/stale command set.
    let app_info = client
        .http
        .get_current_application_info()
        .await
        .map_err(BotError::Discord)?;
    client.http.set_application_id(app_info.id);
    data.discord_http.set_application_id(app_info.id);
    tracing::info!(application_id = %app_info.id, "discord application id resolved");

    let dev_guild_id = config.dev_guild_id.map(serenity::GuildId::new);
    let http_ref = client.http.clone();
    match crate::discord::registration::sync_commands(
        &http_ref,
        &crate::discord::commands::command_tree(),
        dev_guild_id,
        config.register_global_commands,
    )
    .await
    {
        Ok(()) => tracing::info!(
            guild = ?dev_guild_id,
            global = config.register_global_commands,
            "slash commands synchronized"
        ),
        Err(e) => tracing::error!(error = %e, "failed to synchronize slash commands"),
    }

    if let Some(spotify) = spotify {
        let enabled = config.spotify_enable_web;
        if enabled {
            let path = spotify_callback_path(&config);
            spawn_spotify_callback(pool.clone(), spotify, path);
        } else {
            tracing::info!("Spotify callback server disabled (set SPOTIFY_ENABLE_WEB=true)");
        }
    }
    tokio::spawn(crate::discord::events::kiss_reminder_loop(data.clone()));
    tokio::spawn(crate::jobs::reminders::ignored_reminders_loop(data.clone()));

    let shard_manager = client.shard_manager.clone();
    tokio::spawn(async move {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for ctrl-c");
        shard_manager.shutdown_all().await;
    });

    if let Err(e) = client.start().await {
        tracing::error!(error = %e, "client error");
        return Err(BotError::Discord(e).into());
    }

    Ok(())
}

fn spotify_redirect_uri(config: &BotConfig) -> Option<String> {
    config.spotify_redirect_uri.clone().or_else(|| {
        config
            .public_url
            .as_ref()
            .map(|url| format!("{}/callback", url.trim_end_matches('/')))
    })
}

fn spotify_callback_path(config: &BotConfig) -> String {
    spotify_redirect_uri(config)
        .and_then(|uri| url::Url::parse(&uri).ok())
        .map(|url| url.path().to_string())
        .filter(|path| !path.is_empty() && path != "/")
        .unwrap_or_else(|| "/callback".to_string())
}

fn spawn_spotify_callback(pool: DbPool, spotify: SpotifyClient, path: String) {
    let state = Arc::new(crate::http::spotify_callback::CallbackState { pool, spotify });
    let router = crate::http::spotify_callback::router(state, &path);
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(8080);
    tokio::spawn(async move {
        let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => {
                tracing::info!(port, path = %path, "Spotify callback listening");
                if let Err(e) = axum::serve(listener, router).await {
                    tracing::error!(error = %e, "Spotify callback server failed");
                }
            }
            Err(e) => tracing::error!(error = %e, port, "failed to bind Spotify callback"),
        }
    });
}
