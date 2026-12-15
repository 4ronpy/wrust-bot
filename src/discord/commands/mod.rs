pub mod basic;
pub mod channel_config;
pub mod fun;
pub mod help;
pub mod honeypot;
pub mod interactions;
pub mod moderation;
pub mod relationships;
pub mod social;
pub mod spotify;
pub mod staff;

use crate::app::Data;
use crate::error::BotError;

pub fn command_tree() -> Vec<poise::Command<Data, BotError>> {
    let mut commands = Vec::new();
    commands.extend(basic::command_tree());
    commands.extend(help::command_tree());
    commands.extend(honeypot::command_tree());
    commands.extend(channel_config::command_tree());
    commands.extend(fun::command_tree());
    commands.extend(interactions::command_tree());
    commands.extend(relationships::command_tree());
    commands.extend(social::command_tree());
    commands.extend(moderation::command_tree());
    commands.extend(staff::command_tree());
    commands.extend(spotify::command_tree());
    commands
}
