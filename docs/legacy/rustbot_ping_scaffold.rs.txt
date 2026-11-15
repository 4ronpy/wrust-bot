use std::{env, time::Duration};

use anyhow::{Context as _, Result};
use poise::serenity_prelude as serenity;
use sqlx::{postgres::PgPoolOptions, PgPool};
use tracing::info;

type Error = anyhow::Error;
type Context<'a> = poise::Context<'a, Data, Error>;

#[derive(Clone)]
struct Data {
    // The pool is intentionally lazy in this first vertical slice. No query,
    // migration, or production write is performed during startup.
    pool: PgPool,
}

/// Comprueba el bot Rust
#[poise::command(slash_command)]
async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("🏓 Pong — RustBot").await?;
    Ok(())
}

fn required_env(name: &'static str) -> Result<String> {
    env::var(name).with_context(|| format!("falta la variable de entorno requerida: {name}"))
}

fn parse_test_guild_id(value: &str) -> Result<serenity::GuildId> {
    value
        .parse::<u64>()
        .context("RUSTBOT_TEST_GUILD_ID no es un snowflake válido")
        .map(Into::into)
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustbot=info".into()),
        )
        .with_target(false)
        .init();

    let token = required_env("DISCORD_TOKEN")?;
    let database_url = required_env("DATABASE_URL")?;
    let test_guild_id = parse_test_guild_id(&required_env("RUSTBOT_TEST_GUILD_ID")?)?;

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy(&database_url)
        .context("DATABASE_URL no tiene un formato PostgreSQL válido")?;

    let intents = serenity::GatewayIntents::GUILDS;
    let commands = vec![ping()];
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands,
            ..Default::default()
        })
        .setup(move |ctx, ready, framework| {
            let pool = pool.clone();
            Box::pin(async move {
                let commands =
                    poise::builtins::create_application_commands(&framework.options().commands);
                test_guild_id.set_commands(&ctx.http, commands).await?;
                info!(user = %ready.user.name, guild = %test_guild_id, "RustBot ready");
                Ok(Data { pool })
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await
        .context("no se pudo construir el cliente Discord Rust")?;

    client
        .start()
        .await
        .context("el cliente Discord Rust terminó con error")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_test_guild_id;

    #[test]
    fn accepts_a_discord_snowflake() {
        assert!(parse_test_guild_id("123456789012345678").is_ok());
    }

    #[test]
    fn rejects_non_numeric_guild_ids() {
        assert!(parse_test_guild_id("test-guild").is_err());
    }
}
