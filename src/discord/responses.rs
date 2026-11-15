use crate::error::Result;
use poise::serenity_prelude as serenity;

/// Standard colours matching the Python configuration.
pub mod colors {
    pub const PRIMARY: u32 = 0x5865F2;
    pub const SUCCESS: u32 = 0x57F287;
    pub const WARNING: u32 = 0xFEE75C;
    pub const DANGER: u32 = 0xED4245;
    pub const INFO: u32 = 0x00D9FF;
    pub const LOVE: u32 = 0xFF1493;
}

pub use colors::PRIMARY as PRIMARY_COLOR;

pub const FOOTER_TEXT: &str = "WestCol | (by @zFons_ @YvngxSanty)";

/// Build a standard WestBot embed.
pub fn embed(title: impl Into<String>) -> serenity::CreateEmbed {
    serenity::CreateEmbed::new()
        .title(title)
        .color(PRIMARY_COLOR)
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(FOOTER_TEXT))
}

pub fn embed_colored(title: impl Into<String>, color: u32) -> serenity::CreateEmbed {
    serenity::CreateEmbed::new()
        .title(title)
        .color(color)
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(FOOTER_TEXT))
}

pub fn error_embed(
    title: impl Into<String>,
    description: impl Into<String>,
) -> serenity::CreateEmbed {
    serenity::CreateEmbed::new()
        .title(format!("❌ {}", title.into()))
        .description(description)
        .color(colors::DANGER)
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(FOOTER_TEXT))
}

pub fn success_embed(
    title: impl Into<String>,
    description: impl Into<String>,
) -> serenity::CreateEmbed {
    serenity::CreateEmbed::new()
        .title(format!("✅ {}", title.into()))
        .description(description)
        .color(colors::SUCCESS)
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(FOOTER_TEXT))
}

fn map_poise_error(e: serenity::Error) -> crate::error::BotError {
    crate::error::BotError::Discord(e)
}

/// Send a simple reply that works for both prefix and slash contexts.
pub async fn reply(ctx: crate::discord::Context<'_>, content: impl Into<String>) -> Result<()> {
    let reply = poise::CreateReply::default()
        .content(content.into())
        .ephemeral(false);
    ctx.send(reply).await.map_err(map_poise_error)?;
    Ok(())
}

/// Send an ephemeral reply for sensitive or temporary messages.
pub async fn reply_ephemeral(
    ctx: crate::discord::Context<'_>,
    content: impl Into<String>,
) -> Result<()> {
    let reply = poise::CreateReply::default()
        .content(content.into())
        .ephemeral(true);
    ctx.send(reply).await.map_err(map_poise_error)?;
    Ok(())
}

/// Send a reply built from an embed.
pub async fn reply_embed(
    ctx: crate::discord::Context<'_>,
    embed: serenity::CreateEmbed,
) -> Result<()> {
    let reply = poise::CreateReply::default().embed(embed).ephemeral(false);
    ctx.send(reply).await.map_err(map_poise_error)?;
    Ok(())
}

pub async fn reply_embed_ephemeral(
    ctx: crate::discord::Context<'_>,
    embed: serenity::CreateEmbed,
) -> Result<()> {
    let reply = poise::CreateReply::default().embed(embed).ephemeral(true);
    ctx.send(reply).await.map_err(map_poise_error)?;
    Ok(())
}

pub async fn reply_file(
    ctx: crate::discord::Context<'_>,
    embed: serenity::CreateEmbed,
    bytes: Vec<u8>,
    filename: &str,
) -> Result<()> {
    let attachment = serenity::CreateAttachment::bytes(bytes, filename);
    let reply = poise::CreateReply::default()
        .embed(embed)
        .attachment(attachment)
        .ephemeral(false);
    ctx.send(reply).await.map_err(map_poise_error)?;
    Ok(())
}

/// Convert any `BotError` into a safe public response string.
pub fn public_error(error: &crate::error::BotError) -> String {
    error.public_message()
}
