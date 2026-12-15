use crate::app::Data;
use crate::error::{BotError, Result};
use poise::serenity_prelude as serenity;
use std::sync::Arc;

/// Register guild commands when a development guild is configured.
/// Global registration is intentionally left for an explicit release action.
pub async fn register_guild_commands(
    http: &Arc<serenity::Http>,
    commands: &[poise::Command<Data, BotError>],
    guild_id: serenity::GuildId,
) -> Result<()> {
    tracing::info!(
        guild = %guild_id,
        commands = commands.len(),
        "registering guild commands"
    );

    poise::builtins::register_in_guild(http, commands, guild_id)
        .await
        .map_err(BotError::Discord)?;

    Ok(())
}

/// Register global commands. Must be called explicitly; never as part of
/// routine startup.
pub async fn register_global_commands(
    http: &Arc<serenity::Http>,
    commands: &[poise::Command<Data, BotError>],
) -> Result<()> {
    tracing::warn!(
        commands = commands.len(),
        "registering global slash commands"
    );

    poise::builtins::register_globally(http, commands)
        .await
        .map_err(BotError::Discord)?;

    Ok(())
}

/// Remove every command registered in a guild scope.
pub async fn clear_guild_commands(
    http: &Arc<serenity::Http>,
    guild_id: serenity::GuildId,
) -> Result<()> {
    let empty: &[poise::Command<Data, BotError>] = &[];
    poise::builtins::register_in_guild(http, empty, guild_id)
        .await
        .map_err(BotError::Discord)?;
    Ok(())
}

/// Remove every globally registered command.
pub async fn clear_global_commands(http: &Arc<serenity::Http>) -> Result<()> {
    let empty: &[poise::Command<Data, BotError>] = &[];
    poise::builtins::register_globally(http, empty)
        .await
        .map_err(BotError::Discord)?;
    Ok(())
}

/// Synchronise slash commands in exactly one scope.
///
/// Discord keeps global and guild command registrations independently. If a
/// bot changes scope (or registers in both at once), old entries survive and
/// the same command can appear twice in the client. This function registers
/// the active scope and clears the other one so stale commands cannot linger.
pub async fn sync_commands(
    http: &Arc<serenity::Http>,
    commands: &[poise::Command<Data, BotError>],
    dev_guild_id: Option<serenity::GuildId>,
    register_global: bool,
) -> Result<()> {
    match (dev_guild_id, register_global) {
        (Some(guild_id), false) => {
            register_guild_commands(http, commands, guild_id).await?;
            tracing::info!("clearing global slash commands (guild-only mode)");
            if let Err(error) = clear_global_commands(http).await {
                tracing::warn!(
                    error = %error,
                    "guild commands registered, but stale global commands could not be cleared"
                );
            }
        }
        (Some(guild_id), true) => {
            register_global_commands(http, commands).await?;
            tracing::info!(
                guild = %guild_id,
                "clearing guild slash commands to avoid duplicates"
            );
            if let Err(error) = clear_guild_commands(http, guild_id).await {
                tracing::warn!(
                    error = %error,
                    "global commands registered, but stale guild commands could not be cleared"
                );
            }
        }
        (None, true) => {
            register_global_commands(http, commands).await?;
        }
        (None, false) => {
            tracing::warn!(
                "no slash command scope configured (set DEV_GUILD_ID or REGISTER_GLOBAL_COMMANDS=true); slash commands were NOT updated"
            );
        }
    }
    Ok(())
}

/// Build a serialisable snapshot of the command tree for review before any
/// remote sync.
pub fn command_snapshot(commands: &[poise::Command<Data, BotError>]) -> serde_json::Value {
    use serde_json::json;

    fn command_value(command: &poise::Command<Data, BotError>) -> serde_json::Value {
        let subcommands: Vec<_> = command.subcommands.iter().map(command_value).collect();
        json!({
            "name": command.name.as_ref(),
            "qualified_name": command.qualified_name.as_ref(),
            "description": command.description.as_deref().unwrap_or(""),
            "aliases_prefix_only": command.aliases.iter().map(|alias| alias.as_ref()).collect::<Vec<_>>(),
            "prefix": command.prefix_action.is_some(),
            "slash": command.slash_action.is_some(),
            "hidden_in_help": command.hide_in_help,
            "required_permissions_bits": command.required_permissions.bits(),
            "required_bot_permissions_bits": command.required_bot_permissions.bits(),
            "subcommands": subcommands,
        })
    }

    let roots: Vec<_> = commands.iter().map(command_value).collect();

    json!({ "commands": roots, "top_level_count": roots.len() })
}
