use poise::serenity_prelude as serenity;

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::repositories::ChannelConfigRepository;

pub async fn config_embed(
    data: &Data,
    channel_id: i64,
    channel_name: &str,
) -> Result<serenity::CreateEmbed> {
    let cfg = ChannelConfigRepository::get(&data.pool, channel_id).await?;
    let (enabled, limits, disabled) = match cfg {
        Some(cfg) => (cfg.enabled, cfg.limits, cfg.disabled_commands),
        None => (true, serde_json::json!({}), Vec::<String>::new()),
    };

    let status = if enabled {
        "🟢 Habilitados"
    } else {
        "🔴 Deshabilitados"
    };
    let mut limits_text = String::new();
    if let Some(map) = limits.as_object() {
        for (kind, limit) in map {
            let max = limit.get("max_uses").and_then(|v| v.as_i64()).unwrap_or(0);
            let window = limit
                .get("time_window")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            limits_text.push_str(&format!("**{}**: {max} usos cada {window}min\n", kind));
        }
    }
    if limits_text.is_empty() {
        limits_text = "Sin límites configurados".into();
    }

    let mut embed = responses::embed_colored(
        format!("⚙️ Configuración del Canal #{channel_name}"),
        responses::PRIMARY_COLOR,
    )
    .description("Configuración actual para comandos de interacción y diversión")
    .field("📊 Estado General", status, true)
    .field("⏱️ Límites de Uso", limits_text, false);

    if !disabled.is_empty() {
        embed = embed.field("🚫 Comandos Deshabilitados", disabled.join(", "), false);
    }
    Ok(embed.footer(serenity::CreateEmbedFooter::new(
        "Usa los botones para modificar la configuración",
    )))
}

fn config_components(channel_id: u64, requester_id: u64) -> Vec<serenity::CreateActionRow> {
    vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(format!("channelcfg:enable:{channel_id}:{requester_id}"))
            .label("Habilitar")
            .emoji(serenity::ReactionType::Unicode("🟢".into()))
            .style(serenity::ButtonStyle::Success),
        serenity::CreateButton::new(format!("channelcfg:disable:{channel_id}:{requester_id}"))
            .label("Deshabilitar")
            .emoji(serenity::ReactionType::Unicode("🔴".into()))
            .style(serenity::ButtonStyle::Danger),
        serenity::CreateButton::new(format!("channelcfg:limits:{channel_id}:{requester_id}"))
            .label("Configurar Límites")
            .emoji(serenity::ReactionType::Unicode("⏱️".into()))
            .style(serenity::ButtonStyle::Primary),
        serenity::CreateButton::new(format!("channelcfg:specific:{channel_id}:{requester_id}"))
            .label("Comandos Específicos")
            .emoji(serenity::ReactionType::Unicode("🚫".into()))
            .style(serenity::ButtonStyle::Secondary),
    ])]
}

/// Configurar comandos por canal
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_CHANNELS",
    category = "Configuración",
    description_localized("es-ES", "Configurar comandos por canal")
)]
pub async fn channel_config(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal a configurar (por defecto el actual)"] #[description_localized("es-ES", "Canal a configurar (por defecto el actual)")] canal: Option<
        serenity::GuildChannel,
    >,
) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let channel = match canal {
        Some(channel) => channel,
        None => ctx
            .channel_id()
            .to_channel(ctx.serenity_context())
            .await
            .map_err(BotError::Discord)?
            .guild()
            .ok_or_else(|| BotError::InvalidInput("Canal inválido".into()))?,
    };
    if channel.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    if channel.kind != serenity::ChannelType::Text {
        return responses::reply_ephemeral(
            ctx,
            "❌ Este comando solo funciona en canales de texto.",
        )
        .await;
    }
    let embed = config_embed(ctx.data(), channel.id.get() as i64, &channel.name).await?;
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(config_components(channel.id.get(), ctx.author().id.get()))
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![channel_config()]
}
