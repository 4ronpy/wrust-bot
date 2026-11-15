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
    tracing::info!(guild = %guild_id, "registering guild commands");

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
    tracing::warn!("registering global slash commands");

    poise::builtins::register_globally(http, commands)
        .await
        .map_err(BotError::Discord)?;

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
