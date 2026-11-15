use poise::serenity_prelude as serenity;

use crate::app::Data;
use crate::error::BotError;

/// Gateway intents for WestBot.
///
/// Keep `GUILD_MEMBERS` and `MESSAGE_CONTENT` while their confirmed behaviours
/// exist; exclude `GUILD_PRESENCES` and `GUILD_MESSAGE_REACTIONS` until a
/// listener is verified.
pub fn gateway_intents() -> serenity::GatewayIntents {
    serenity::GatewayIntents::GUILDS
        | serenity::GatewayIntents::GUILD_MESSAGES
        | serenity::GatewayIntents::DIRECT_MESSAGES
        | serenity::GatewayIntents::GUILD_MEMBERS
        | serenity::GatewayIntents::MESSAGE_CONTENT
        | serenity::GatewayIntents::GUILD_MODERATION
}

/// Main Poise context type used across the bot.
pub type Context<'a> = poise::Context<'a, Data, BotError>;
