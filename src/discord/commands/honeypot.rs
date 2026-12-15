use poise::serenity_prelude as serenity;
use serde_json::json;

use crate::app::Data;
use crate::discord::honeypot::{
    action_label, ACTION_BAN, ACTION_ROLE, ACTION_SOFTBAN, ACTION_TIMEOUT,
};
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::honeypot as repo;
use crate::persistence::staff as staff_repo;

fn validate_days(days: i64) -> Result<i32> {
    if !(0..=7).contains(&days) {
        return Err(BotError::InvalidInput(
            "Los días deben estar entre 0 y 7.".into(),
        ));
    }
    Ok(days as i32)
}

fn validate_hours(hours: i64) -> Result<i32> {
    if !(1..=672).contains(&hours) {
        return Err(BotError::InvalidInput(
            "Las horas deben estar entre 1 y 672 (28 días).".into(),
        ));
    }
    Ok(hours as i32)
}

fn ensure_text_channel(channel: &serenity::GuildChannel) -> Result<()> {
    if channel.kind != serenity::ChannelType::Text {
        return Err(BotError::InvalidInput(
            "La honeypot debe ser un canal de texto.".into(),
        ));
    }
    Ok(())
}

async fn respond_cfg(ctx: crate::discord::Context<'_>, error: BotError) -> Result<()> {
    responses::reply_ephemeral(ctx, format!("❌ {}", error.public_message())).await
}

fn action_summary(config: &repo::HoneypotChannel) -> String {
    match config.action.as_str() {
        ACTION_SOFTBAN | ACTION_BAN => format!(
            "**{}** · eliminar mensajes: `{}` día(s)",
            action_label(&config.action),
            config.delete_days
        ),
        ACTION_TIMEOUT => format!(
            "**Timeout** · `{}` hora(s) · eliminar mensajes: `{}` día(s)",
            config.timeout_hours, config.delete_days
        ),
        ACTION_ROLE => format!(
            "**Rol** · <@&{}>",
            config.role_id.map(|id| id.to_string()).unwrap_or_default()
        ),
        _ => format!("**{}**", action_label(&config.action)),
    }
}

async fn ensure_schema(ctx: crate::discord::Context<'_>) -> Result<bool> {
    if repo::schema_ready(&ctx.data().pool).await? {
        return Ok(true);
    }
    responses::reply_ephemeral(
        ctx,
        "❌ El módulo Honeypot aún no está migrado en la base de datos. \
         Ejecuta `rustbot migrate` o arranca el worker una vez con `RUN_MIGRATIONS=true`.",
    )
    .await?;
    Ok(false)
}

async fn save_and_reply(
    ctx: crate::discord::Context<'_>,
    guild_id: serenity::GuildId,
    channel_id: serenity::ChannelId,
    action: &str,
    delete_days: i32,
    timeout_hours: i32,
    role_id: Option<i64>,
    title: &str,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    repo::upsert_channel(
        &ctx.data().pool,
        guild_id.get() as i64,
        channel_id.get() as i64,
        action,
        delete_days,
        timeout_hours,
        role_id,
        ctx.author().id.get() as i64,
    )
    .await?;
    let config = repo::HoneypotChannel {
        channel_id: channel_id.get() as i64,
        guild_id: guild_id.get() as i64,
        action: action.to_string(),
        delete_days,
        timeout_hours,
        role_id,
    };
    let embed = responses::success_embed(
        title,
        format!(
            "Canal: <#{}> (`{}`)\nConfiguración: {}\n\nCuando alguien escriba ahí, se tomará una muestra antes de borrar y se enviará el log con el botón **Acciones**.",
            channel_id.get(),
            channel_id.get(),
            action_summary(&config)
        ),
    );
    responses::reply_embed(ctx, embed).await
}

async fn validate_role(
    ctx: crate::discord::Context<'_>,
    guild_id: serenity::GuildId,
    role: &serenity::Role,
) -> Result<()> {
    let Some(author_member) = ctx.author_member().await else {
        return Err(BotError::InvalidInput(
            "No se pudo verificar tu miembro del servidor.".into(),
        ));
    };
    let guild = ctx
        .cache()
        .guild(guild_id)
        .ok_or_else(|| BotError::InvalidInput("Servidor no disponible en caché.".into()))?;
    if !guild.roles.contains_key(&role.id) {
        return Err(BotError::InvalidInput(
            "El rol especificado no pertenece a este servidor.".into(),
        ));
    }
    if role.id.get() == guild_id.get() {
        return Err(BotError::InvalidInput(
            "No puedes usar el rol @everyone como sanción.".into(),
        ));
    }
    let top_position = |roles: &[serenity::RoleId]| {
        roles
            .iter()
            .filter_map(|role_id| guild.roles.get(role_id).map(|item| item.position))
            .max()
            .unwrap_or(0)
    };
    if author_member.user.id != guild.owner_id {
        let author_top = top_position(&author_member.roles);
        if author_top <= role.position {
            return Err(BotError::InvalidInput(
                "No puedes asignar un rol igual o superior al tuyo.".into(),
            ));
        }
    }
    let bot_id = ctx.framework().bot_id();
    if let Some(bot_member) = guild.members.get(&bot_id) {
        let bot_top = top_position(&bot_member.roles);
        if bot_top <= role.position {
            return Err(BotError::InvalidInput(
                "Mi rol más alto debe estar por encima del rol configurado.".into(),
            ));
        }
    }
    Ok(())
}

/// Sistema de canales honeypot anti-spam
#[poise::command(
    slash_command,
    prefix_command,
    subcommands(
        "create",
        "edit",
        "list",
        "info",
        "delete",
        "delete_all",
        "appeal"
    ),
    category = "Honeypot",
    description_localized("es-ES", "Sistema de canales honeypot anti-spam")
)]
pub async fn honeypot(ctx: crate::discord::Context<'_>) -> Result<()> {
    let embed = responses::embed_colored("🍯 Sistema Honeypot", responses::PRIMARY_COLOR)
        .description("Los canales honeypot detectan spammers y aplican una acción automática.")
        .field(
            "Comandos",
            "`/honeypot create <canal> [dias]` - Crear honeypot\n\
             `/honeypot edit ban|softban|timeout|role ...` - Editar configuración\n\
             `/honeypot list` - Listar honeypots\n\
             `/honeypot info <canal>` - Ver configuración\n\
             `/honeypot delete <canal>` - Eliminar una honeypot\n\
             `/honeypot delete_all` - Eliminar todas\n\
             `/honeypot appeal <url>` - Configurar enlace de apelación\n\
             `/logging set channel|role` - Configurar log de honeypot\n\
             `/logging remove channel|role` - Quitar log de honeypot",
            false,
        );
    responses::reply_embed(ctx, embed).await
}

/// Crea una honeypot (softban por defecto)
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Crea una honeypot (softban por defecto)")
)]
pub async fn create(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal que será honeypot"] #[description_localized("es-ES", "Canal que será honeypot")] canal: serenity::GuildChannel,
    #[description = "Días de mensajes a eliminar (0-7, por defecto 1)"] #[description_localized("es-ES", "Días de mensajes a eliminar (0-7, por defecto 1)")]
    dias: Option<i64>,
) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    if let Err(error) = ensure_text_channel(&canal) {
        return respond_cfg(ctx, error).await;
    }
    let days = match validate_days(dias.unwrap_or(1)) {
        Ok(value) => value,
        Err(error) => return respond_cfg(ctx, error).await,
    };
    save_and_reply(
        ctx,
        guild_id,
        canal.id,
        ACTION_SOFTBAN,
        days,
        24,
        None,
        "Honeypot creada",
    )
    .await
}

/// Edita la acción de una honeypot
#[poise::command(
    slash_command,
    prefix_command,
    subcommands("ban", "softban", "timeout", "role"),
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Edita la acción de una honeypot")
)]
pub async fn edit(ctx: crate::discord::Context<'_>) -> Result<()> {
    responses::reply_ephemeral(
        ctx,
        "Usa `/honeypot edit ban|softban|timeout|role <canal>`.",
    )
    .await
}

/// Configura la honeypot como Ban
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura la honeypot como Ban")
)]
pub async fn ban(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal honeypot"] #[description_localized("es-ES", "Canal honeypot")] canal: serenity::GuildChannel,
    #[description = "Días de mensajes a eliminar (0-7)"] #[description_localized("es-ES", "Días de mensajes a eliminar (0-7)")] dias: Option<i64>,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    let Some(existing) =
        repo::get_channel(&ctx.data().pool, guild_id.get() as i64, canal.id.get() as i64).await?
    else {
        return responses::reply_ephemeral(ctx, "❌ Ese canal no tiene una honeypot configurada.")
            .await;
    };
    let days = match validate_days(dias.unwrap_or(i64::from(existing.delete_days))) {
        Ok(value) => value,
        Err(error) => return respond_cfg(ctx, error).await,
    };
    save_and_reply(
        ctx,
        guild_id,
        canal.id,
        ACTION_BAN,
        days,
        24,
        None,
        "Honeypot actualizada a Ban",
    )
    .await
}

/// Configura la honeypot como Softban
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura la honeypot como Softban")
)]
pub async fn softban(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal honeypot"] #[description_localized("es-ES", "Canal honeypot")] canal: serenity::GuildChannel,
    #[description = "Días de mensajes a eliminar (0-7)"] #[description_localized("es-ES", "Días de mensajes a eliminar (0-7)")] dias: Option<i64>,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    let Some(existing) =
        repo::get_channel(&ctx.data().pool, guild_id.get() as i64, canal.id.get() as i64).await?
    else {
        return responses::reply_ephemeral(ctx, "❌ Ese canal no tiene una honeypot configurada.")
            .await;
    };
    let days = match validate_days(dias.unwrap_or(i64::from(existing.delete_days))) {
        Ok(value) => value,
        Err(error) => return respond_cfg(ctx, error).await,
    };
    save_and_reply(
        ctx,
        guild_id,
        canal.id,
        ACTION_SOFTBAN,
        days,
        24,
        None,
        "Honeypot actualizada a Softban",
    )
    .await
}

/// Configura la honeypot como Timeout con limpieza de mensajes
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura la honeypot como Timeout con limpieza de mensajes")
)]
pub async fn timeout(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal honeypot"] #[description_localized("es-ES", "Canal honeypot")] canal: serenity::GuildChannel,
    #[description = "Duración en horas (1-672, por defecto 24)"] #[description_localized("es-ES", "Duración en horas (1-672, por defecto 24)")]
    horas: Option<i64>,
    #[description = "Días de mensajes a eliminar en todos los canales (0-7)"] #[description_localized("es-ES", "Días de mensajes a eliminar en todos los canales (0-7)")]
    dias: Option<i64>,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    let Some(existing) =
        repo::get_channel(&ctx.data().pool, guild_id.get() as i64, canal.id.get() as i64).await?
    else {
        return responses::reply_ephemeral(ctx, "❌ Ese canal no tiene una honeypot configurada.")
            .await;
    };
    let hours = match validate_hours(horas.unwrap_or(24)) {
        Ok(value) => value,
        Err(error) => return respond_cfg(ctx, error).await,
    };
    let days = match validate_days(dias.unwrap_or(i64::from(existing.delete_days.max(1)))) {
        Ok(value) => value,
        Err(error) => return respond_cfg(ctx, error).await,
    };
    save_and_reply(
        ctx,
        guild_id,
        canal.id,
        ACTION_TIMEOUT,
        days,
        hours,
        None,
        "Honeypot actualizada a Timeout",
    )
    .await
}

/// Configura la honeypot para asignar un rol
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura la honeypot para asignar un rol")
)]
pub async fn role(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal honeypot"] #[description_localized("es-ES", "Canal honeypot")] canal: serenity::GuildChannel,
    #[description = "Rol que se asignará al infractor"] #[description_localized("es-ES", "Rol que se asignará al infractor")] rol: serenity::Role,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    if repo::get_channel(&ctx.data().pool, guild_id.get() as i64, canal.id.get() as i64)
        .await?
        .is_none()
    {
        return responses::reply_ephemeral(ctx, "❌ Ese canal no tiene una honeypot configurada.")
            .await;
    }
    if let Err(error) = validate_role(ctx, guild_id, &rol).await {
        return respond_cfg(ctx, error).await;
    }
    save_and_reply(
        ctx,
        guild_id,
        canal.id,
        ACTION_ROLE,
        0,
        24,
        Some(rol.id.get() as i64),
        "Honeypot actualizada a Rol",
    )
    .await
}

/// Lista las honeypots del servidor
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Lista las honeypots del servidor")
)]
pub async fn list(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let channels = repo::list_channels(&ctx.data().pool, guild_id.get() as i64).await?;
    if channels.is_empty() {
        return responses::reply_ephemeral(ctx, "No hay honeypots configuradas en este servidor.")
            .await;
    }
    let lines = channels
        .iter()
        .map(|config| {
            format!(
                "• <#{}> (`{}`) — {}",
                config.channel_id,
                config.channel_id,
                action_summary(config)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let embed = responses::embed_colored(
        "🍯 Honeypots configuradas",
        responses::PRIMARY_COLOR,
    )
    .description(lines);
    responses::reply_embed(ctx, embed).await
}

/// Muestra la configuración de una honeypot
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Muestra la configuración de una honeypot")
)]
pub async fn info(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal honeypot"] #[description_localized("es-ES", "Canal honeypot")] canal: serenity::GuildChannel,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    let Some(config) =
        repo::get_channel(&ctx.data().pool, guild_id.get() as i64, canal.id.get() as i64).await?
    else {
        return responses::reply_ephemeral(ctx, "❌ Ese canal no tiene una honeypot configurada.")
            .await;
    };
    let embed = responses::embed_colored("🍯 Información de la Honeypot", responses::PRIMARY_COLOR)
        .field("📍 Canal", format!("<#{}> (`{}`)", canal.id, canal.id), true)
        .field("⚙️ Acción", action_label(&config.action), true)
        .field("🗑️ Días de limpieza", format!("`{}`", config.delete_days), true)
        .field(
            "⏱️ Timeout",
            format!("`{}` hora(s)", config.timeout_hours),
            true,
        );
    let embed = if let Some(role_id) = config.role_id {
        embed.field("🎭 Rol", format!("<@&{role_id}>"), true)
    } else {
        embed
    };
    responses::reply_embed(ctx, embed).await
}

/// Elimina una honeypot
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Elimina una honeypot")
)]
pub async fn delete(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal honeypot"] #[description_localized("es-ES", "Canal honeypot")] canal: serenity::GuildChannel,
) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    if repo::delete_channel(&ctx.data().pool, guild_id.get() as i64, canal.id.get() as i64).await? {
        responses::reply_embed(
            ctx,
            responses::success_embed(
                "Honeypot eliminada",
                format!("Se eliminó la honeypot de <#{}>.", canal.id),
            ),
        )
        .await
    } else {
        responses::reply_ephemeral(ctx, "❌ Ese canal no tiene una honeypot configurada.").await
    }
}

/// Elimina todas las honeypots del servidor
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Elimina todas las honeypots del servidor")
)]
pub async fn delete_all(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !ensure_schema(ctx).await? {
        return Ok(());
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let removed = repo::delete_all_channels(&ctx.data().pool, guild_id.get() as i64).await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Honeypots eliminadas",
            format!("Se eliminaron **{removed}** honeypot(s) del servidor."),
        ),
    )
    .await
}

/// Configura el enlace de apelación incluido en los DMs de sanción
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura el enlace de apelación de sanciones")
)]
pub async fn appeal(
    ctx: crate::discord::Context<'_>,
    #[description = "URL de apelación (o 'off' para quitarlo)"]
    #[description_localized("es-ES", "URL de apelación (o 'off' para quitarlo)")]
    #[rest]
    url: Option<String>,
) -> Result<()> {
    let current = staff_repo::get_config_json(&ctx.data().pool, "honeypot_appeal_url")
        .await?
        .and_then(|value| value.as_str().map(str::trim).map(str::to_string))
        .filter(|value| !value.is_empty());
    let Some(url) = url else {
        let message = match current {
            Some(url) => format!(
                "Enlace de apelación actual: {url}\nUsa `/honeypot appeal <url>` para cambiarlo o `/honeypot appeal off` para quitarlo."
            ),
            None => "No hay enlace de apelación configurado. Usa `/honeypot appeal <url>` para configurarlo."
                .to_string(),
        };
        return responses::reply_ephemeral(ctx, message).await;
    };
    let trimmed = url.trim();
    if matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "off" | "none" | "ninguno" | "quitar" | "delete"
    ) {
        staff_repo::set_config_json(&ctx.data().pool, "honeypot_appeal_url", &json!(null)).await?;
        return responses::reply_embed(
            ctx,
            responses::success_embed(
                "Enlace de apelación removido",
                "Los DMs de sanción indicarán que se apele contactando con el staff.",
            ),
        )
        .await;
    }
    if crate::shared::validation::validate_public_url(trimmed).is_err() {
        return responses::reply_ephemeral(
            ctx,
            "❌ Enlace inválido. Debe ser una URL http(s) pública válida.",
        )
        .await;
    }
    staff_repo::set_config_json(&ctx.data().pool, "honeypot_appeal_url", &json!(trimmed)).await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Enlace de apelación configurado",
            format!("Las sanciones de Honeypot incluirán este enlace de apelación: {trimmed}"),
        ),
    )
    .await
}

/// Configura el logging del módulo honeypot
#[poise::command(
    slash_command,
    prefix_command,
    subcommands("set", "remove"),
    category = "Honeypot",
    description_localized("es-ES", "Configura el logging del módulo honeypot")
)]
pub async fn logging(ctx: crate::discord::Context<'_>) -> Result<()> {
    responses::reply_ephemeral(
        ctx,
        "Usa `/logging set channel|role` o `/logging remove channel|role`.",
    )
    .await
}

/// Configura canal o rol de logs de honeypot
#[poise::command(
    slash_command,
    prefix_command,
    subcommands("set_channel", "set_role"),
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura canal o rol de logs de honeypot")
)]
pub async fn set(ctx: crate::discord::Context<'_>) -> Result<()> {
    responses::reply_ephemeral(ctx, "Usa `/logging set channel|role`.").await
}

/// Quita canal o rol de logs de honeypot
#[poise::command(
    slash_command,
    prefix_command,
    subcommands("remove_channel", "remove_role"),
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Quita canal o rol de logs de honeypot")
)]
pub async fn remove(ctx: crate::discord::Context<'_>) -> Result<()> {
    responses::reply_ephemeral(ctx, "Usa `/logging remove channel|role`.").await
}

/// Configura el canal de logs de honeypot
#[poise::command(
    slash_command,
    prefix_command,
    rename = "channel",
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura el canal de logs de honeypot")
)]
pub async fn set_channel(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal de logs"] #[description_localized("es-ES", "Canal de logs")] canal: serenity::GuildChannel,
) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    if canal.guild_id != guild_id {
        return responses::reply_ephemeral(ctx, "❌ El canal debe pertenecer a este servidor.")
            .await;
    }
    if let Err(error) = ensure_text_channel(&canal) {
        return respond_cfg(ctx, error).await;
    }
    staff_repo::set_config_json(
        &ctx.data().pool,
        "honeypot_log_channel",
        &json!(canal.id.get()),
    )
    .await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Canal de logs configurado",
            format!(
                "Los logs de honeypot se enviarán a <#{}> y usarán el canal de reportes configurado en `/staff config_channel`.",
                canal.id
            ),
        ),
    )
    .await
}

/// Configura el rol mencionado en logs de honeypot
#[poise::command(
    slash_command,
    prefix_command,
    rename = "role",
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Configura el rol mencionado en logs de honeypot")
)]
pub async fn set_role(
    ctx: crate::discord::Context<'_>,
    #[description = "Rol a mencionar"] #[description_localized("es-ES", "Rol a mencionar")] rol: serenity::Role,
) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let valid = ctx
        .cache()
        .guild(guild_id)
        .map(|guild| guild.roles.contains_key(&rol.id))
        .unwrap_or(false);
    if !valid {
        return responses::reply_ephemeral(ctx, "❌ El rol no pertenece a este servidor.").await;
    }
    staff_repo::set_config_json(
        &ctx.data().pool,
        "honeypot_log_role",
        &json!(rol.id.get()),
    )
    .await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Rol de logs configurado",
            format!("Se mencionará <@&{}> en cada log de honeypot.", rol.id),
        ),
    )
    .await
}

/// Quita el canal de logs de honeypot
#[poise::command(
    slash_command,
    prefix_command,
    rename = "channel",
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Quita el canal de logs de honeypot")
)]
pub async fn remove_channel(ctx: crate::discord::Context<'_>) -> Result<()> {
    staff_repo::set_config_json(&ctx.data().pool, "honeypot_log_channel", &json!(null)).await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Canal de logs removido",
            "Ya no se enviarán logs al canal de honeypot configurado.",
        ),
    )
    .await
}

/// Quita el rol mencionado en logs de honeypot
#[poise::command(
    slash_command,
    prefix_command,
    rename = "role",
    required_permissions = "MANAGE_GUILD",
    category = "Honeypot",
    description_localized("es-ES", "Quita el rol mencionado en logs de honeypot")
)]
pub async fn remove_role(ctx: crate::discord::Context<'_>) -> Result<()> {
    staff_repo::set_config_json(&ctx.data().pool, "honeypot_log_role", &json!(null)).await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Rol de logs removido",
            "Ya no se mencionará ningún rol en los logs de honeypot.",
        ),
    )
    .await
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![honeypot(), logging()]
}
