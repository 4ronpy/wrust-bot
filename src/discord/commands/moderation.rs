use poise::serenity_prelude::{self as serenity, Mentionable};

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::staff as staff_repo;

/// Borra una cantidad específica de mensajes
#[poise::command(
    slash_command,
    prefix_command,
    aliases("purge", "borrar", "limpiar"),
    required_permissions = "MANAGE_MESSAGES",
    required_bot_permissions = "MANAGE_MESSAGES",
    user_cooldown = 20,
    category = "Moderación",
    description_localized("es-ES", "Borra una cantidad específica de mensajes")
)]
pub async fn clear(
    ctx: crate::discord::Context<'_>,
    #[description = "Cantidad de mensajes a borrar (1-100)"] #[description_localized("es-ES", "Cantidad de mensajes a borrar (1-100)")] cantidad: i64,
) -> Result<()> {
    if !(1..=100).contains(&cantidad) {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Cantidad inválida",
                "La cantidad debe ser un número entero entre 1 y 100.",
            ),
        )
        .await;
    }
    let channel = ctx.channel_id();
    let is_prefix = matches!(ctx, crate::discord::Context::Prefix(_));
    let limit = if is_prefix {
        (cantidad + 1).min(100) as u8
    } else {
        cantidad as u8
    };
    let messages = channel
        .messages(
            ctx.serenity_context(),
            serenity::GetMessages::new().limit(limit),
        )
        .await
        .map_err(BotError::Discord)?;
    let ids: Vec<serenity::MessageId> = messages.iter().map(|m| m.id).collect();
    if ids.is_empty() {
        return responses::reply_ephemeral(ctx, "No hay mensajes para borrar.").await;
    }
    channel
        .delete_messages(ctx.serenity_context(), ids.clone())
        .await
        .map_err(BotError::Discord)?;
    let deleted = if is_prefix {
        ids.len().saturating_sub(1)
    } else {
        ids.len()
    };
    let embed = responses::success_embed(
        "Mensajes borrados",
        format!("🗑️ Se borraron **{deleted}** mensajes"),
    );
    responses::reply_embed(ctx, embed).await
}

/// Silencia a un miembro temporalmente
#[poise::command(
    slash_command,
    prefix_command,
    aliases("mute", "silenciar"),
    required_permissions = "MODERATE_MEMBERS",
    required_bot_permissions = "MODERATE_MEMBERS",
    user_cooldown = 15,
    category = "Moderación",
    description_localized("es-ES", "Silencia a un miembro temporalmente")
)]
pub async fn timeout(
    ctx: crate::discord::Context<'_>,
    #[description = "El miembro a silenciar"] #[description_localized("es-ES", "El miembro a silenciar")] miembro: serenity::Member,
    #[description = "Duración en minutos (1-40320)"] #[description_localized("es-ES", "Duración en minutos (1-40320)")] minutos: i64,
    #[description = "Razón del silencio"] #[description_localized("es-ES", "Razón del silencio")]
    #[rest]
    razon: Option<String>,
) -> Result<()> {
    let razon = razon.unwrap_or_else(|| "No especificada".into());
    if !(1..=40320).contains(&minutos) {
        return responses::reply_ephemeral(
            ctx,
            "❌ La duración debe ser entre 1 y 40320 minutos (28 días).",
        )
        .await;
    }
    if razon.chars().count() > 500 {
        return responses::reply_ephemeral(
            ctx,
            "❌ La razón no puede tener más de 500 caracteres.",
        )
        .await;
    }
    let lower = razon.to_lowercase();
    if ["@everyone", "@here", "discord.gg/", "http://", "https://"]
        .iter()
        .any(|w| lower.contains(w))
    {
        return responses::reply_ephemeral(
            ctx,
            "❌ No se permiten menciones masivas o enlaces en la razón.",
        )
        .await;
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if miembro.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ No puedes silenciarte a ti mismo.").await;
    }
    if miembro.user.id
        == guild_id
            .to_partial_guild(ctx.serenity_context())
            .await?
            .owner_id
    {
        return responses::reply_ephemeral(ctx, "❌ No puedo silenciar al dueño del servidor.")
            .await;
    }

    let until =
        serenity::Timestamp::from_unix_timestamp(chrono::Utc::now().timestamp() + minutos * 60)
            .unwrap_or_else(|_| serenity::Timestamp::now());
    let reason = format!("Timeout por {} - {razon}", ctx.author().name);
    let builder = serenity::EditMember::new()
        .disable_communication_until_datetime(until)
        .audit_log_reason(&reason);
    guild_id
        .edit_member(ctx.serenity_context(), miembro.user.id, builder)
        .await
        .map_err(BotError::Discord)?;

    let embed = responses::embed_colored("Usuario silenciado", responses::colors::WARNING)
        .description(format!(
            "🔇 **{}** ha sido silenciado",
            miembro.display_name()
        ))
        .field("🕐 Duración", format!("{minutos} minutos"), true)
        .field("⚠️ Razón", razon, false)
        .field("🛡️ Moderador", ctx.author().mention().to_string(), false);
    responses::reply_embed(ctx, embed).await
}

/// Quita el silencio de un miembro
#[poise::command(
    slash_command,
    prefix_command,
    aliases("unmute", "desilenciar"),
    required_permissions = "MODERATE_MEMBERS",
    required_bot_permissions = "MODERATE_MEMBERS",
    user_cooldown = 10,
    category = "Moderación",
    description_localized("es-ES", "Quita el silencio de un miembro")
)]
pub async fn untimeout(
    ctx: crate::discord::Context<'_>,
    #[description = "El miembro al que quitar el silencio"] #[description_localized("es-ES", "El miembro al que quitar el silencio")]
    miembro: serenity::Member,
) -> Result<()> {
    if miembro.communication_disabled_until.is_none() {
        return responses::reply_ephemeral(
            ctx,
            format!("❌ {} no tiene un timeout activo.", miembro.display_name()),
        )
        .await;
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let reason = format!("Timeout removido por {}", ctx.author().name);
    let builder = serenity::EditMember::new()
        .enable_communication()
        .audit_log_reason(&reason);
    guild_id
        .edit_member(ctx.serenity_context(), miembro.user.id, builder)
        .await
        .map_err(BotError::Discord)?;

    let embed = responses::success_embed(
        "Silencio removido",
        format!("🔊 Se removió el timeout de **{}**", miembro.display_name()),
    )
    .field("🛡️ Moderador", ctx.author().mention().to_string(), false);
    responses::reply_embed(ctx, embed).await
}

/// Advierte a un usuario que está cerca de ser baneado
#[poise::command(
    slash_command,
    prefix_command,
    category = "Moderación",
    description_localized("es-ES", "Advierte a un usuario que está cerca de ser baneado")
)]
pub async fn adwarn(
    ctx: crate::discord::Context<'_>,
    #[description = "El usuario a advertir"] #[description_localized("es-ES", "El usuario a advertir")] usuario: serenity::Member,
    #[description = "Razón de la advertencia"] #[description_localized("es-ES", "Razón de la advertencia")]
    #[rest]
    razon: Option<String>,
) -> Result<()> {
    let razon = razon.unwrap_or_else(|| "Advertencia por comportamiento inapropiado".into());
    let author_member = ctx.author_member().await;
    let roles: Vec<u64> = author_member
        .as_ref()
        .map(|m| m.roles.iter().map(|r| r.get()).collect())
        .unwrap_or_default();
    if !staff_repo::is_staff(&ctx.data().pool, &roles).await? {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Sin permisos",
                "Solo los miembros del staff pueden usar este comando.",
            ),
        )
        .await;
    }
    if usuario.user.bot {
        return responses::reply_ephemeral(ctx, "❌ No puedes advertir a un bot.").await;
    }
    if usuario.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ No puedes advertirte a ti mismo.").await;
    }
    if razon.chars().count() > 500 {
        return responses::reply_ephemeral(
            ctx,
            "❌ La razón no puede tener más de 500 caracteres.",
        )
        .await;
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let Some(author_member) = author_member else {
        return responses::reply_ephemeral(ctx, "❌ No se pudo verificar tu jerarquía de roles.")
            .await;
    };
    let (owner_id, author_top, target_top, guild_name, guild_icon) = {
        let Some(guild) = ctx.cache().guild(guild_id) else {
            return responses::reply_ephemeral(ctx, "❌ Servidor no disponible.").await;
        };
        let top_position = |member_roles: &[serenity::RoleId]| {
            member_roles
                .iter()
                .filter_map(|role_id| guild.roles.get(role_id).map(|role| role.position))
                .max()
                .unwrap_or(0)
        };
        (
            guild.owner_id,
            top_position(&author_member.roles),
            top_position(&usuario.roles),
            guild.name.clone(),
            guild.icon_url(),
        )
    };
    if usuario.user.id == owner_id {
        return responses::reply_ephemeral(ctx, "❌ No puedes advertir al dueño del servidor.")
            .await;
    }
    if ctx.author().id != owner_id && target_top >= author_top {
        return responses::reply_ephemeral(
            ctx,
            "❌ No puedes advertir a un miembro con un rol igual o superior al tuyo.",
        )
        .await;
    }

    let mut footer = serenity::CreateEmbedFooter::new(guild_name);
    if let Some(icon) = guild_icon {
        footer = footer.icon_url(icon);
    }
    let embed = responses::embed_colored("Advertencia de Baneo", 0xFFA500)
        .description(format!(
            "**{}** está cerca de ser baneado",
            usuario.user.name
        ))
        .thumbnail(usuario.user.face())
        .field("⚠️ Razón", razon, false)
        .field(
            "📜 Recordatorio",
            "Recuerda leer las reglas del servidor.",
            false,
        )
        .field(
            "⚡ Advertencia",
            "Si continúas violando las reglas, serás baneado del servidor.",
            false,
        )
        .footer(footer);

    let Some(log_channel_id) = ctx.data().config.ban_log_channel_id else {
        return responses::reply_embed_ephemeral(
            ctx,
            responses::error_embed(
                "Canal no configurado",
                "Falta BAN_LOG_CHANNEL_ID; no se envió la advertencia.",
            ),
        )
        .await;
    };
    let log_channel = serenity::ChannelId::new(log_channel_id);
    match log_channel
        .send_message(
            ctx.serenity_context(),
            serenity::CreateMessage::new()
                .content(usuario.mention().to_string())
                .embed(embed),
        )
        .await
    {
        Ok(_) => {
            let confirm = responses::success_embed(
                "Advertencia enviada",
                format!(
                    "Se ha enviado una advertencia a {} en {}.",
                    usuario.mention(),
                    log_channel.mention()
                ),
            );
            responses::reply_embed_ephemeral(ctx, confirm).await
        }
        Err(_) => {
            responses::reply_embed_ephemeral(
                ctx,
                responses::error_embed("Error", "No se pudo enviar la advertencia."),
            )
            .await
        }
    }
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![clear(), timeout(), untimeout(), adwarn()]
}
