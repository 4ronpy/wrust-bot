use chrono::Utc;
use futures::StreamExt;
use poise::serenity_prelude::{self as serenity};

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::honeypot as repo;
use crate::persistence::staff as staff_repo;

pub const ACTION_SOFTBAN: &str = "softban";
pub const ACTION_BAN: &str = "ban";
pub const ACTION_TIMEOUT: &str = "timeout";
pub const ACTION_ROLE: &str = "role";

const HONEYPOT_DM_REASON: &str =
    "Spam automatizado o actividad no autorizada (posible cuenta comprometida).";

pub fn action_label(action: &str) -> &'static str {
    match action {
        ACTION_SOFTBAN => "Softban",
        ACTION_BAN => "Ban",
        ACTION_TIMEOUT => "Timeout",
        ACTION_ROLE => "Rol",
        _ => "Desconocida",
    }
}

pub fn sanction_label(sanction: &str) -> &'static str {
    match sanction {
        "timeout" => "Timeout (24h + limpieza de mensajes)",
        "kick" => "Kick",
        ACTION_SOFTBAN => "Softban",
        ACTION_BAN => "Ban",
        "none" => "Sin sanción adicional (solo reporte)",
        _ => "Desconocida",
    }
}

pub async fn honeypot_log_channel(pool: &crate::persistence::pool::DbPool) -> Result<Option<i64>> {
    if let Some(channel) = staff_repo::config_i64(pool, "honeypot_log_channel").await? {
        return Ok(Some(channel));
    }
    staff_repo::config_i64(pool, "logs_channel").await
}

struct CapturedEvidence {
    data: Vec<u8>,
    filename: String,
    content_type: Option<String>,
}

fn is_image_attachment(attachment: &serenity::Attachment) -> bool {
    if let Some(content_type) = &attachment.content_type {
        if content_type.to_ascii_lowercase().starts_with("image/") {
            return true;
        }
    }
    let lower = attachment.filename.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(80)
        .collect();
    if cleaned.is_empty() {
        "evidence.png".into()
    } else {
        cleaned
    }
}

fn truncate_chars(input: &str, max: usize) -> String {
    if input.chars().count() <= max {
        input.to_string()
    } else {
        let mut out: String = input.chars().take(max).collect();
        out.push('…');
        out
    }
}

fn sample_text_for_message(message: &serenity::Message) -> String {
    let mut text = message.content.trim().to_string();
    if text.is_empty() {
        if let Some(attachment) = message.attachments.first() {
            text = format!("[Adjunto: {}]", attachment.filename);
        } else if !message.embeds.is_empty() {
            text = "[Embed enviado por el usuario]".into();
        }
    }
    truncate_chars(&text, 850)
}

fn sample_text(messages: &[serenity::Message]) -> String {
    let parts: Vec<String> = messages
        .iter()
        .rev()
        .map(sample_text_for_message)
        .filter(|text| !text.is_empty())
        .collect();
    truncate_chars(&parts.join("\n"), 1800)
}

async fn fetch_recent_user_messages(
    ctx: &serenity::Context,
    message: &serenity::Message,
) -> Vec<serenity::Message> {
    match message
        .channel_id
        .messages(ctx, serenity::GetMessages::new().limit(20))
        .await
    {
        Ok(messages) => messages
            .into_iter()
            .filter(|item| item.author.id == message.author.id)
            .take(2)
            .collect(),
        Err(error) => {
            tracing::debug!(
                error = %error,
                channel = %message.channel_id,
                "could not fetch recent messages for honeypot evidence"
            );
            Vec::new()
        }
    }
}

async fn collect_evidence_messages(
    ctx: &serenity::Context,
    message: &serenity::Message,
) -> Vec<serenity::Message> {
    let mut messages = fetch_recent_user_messages(ctx, message).await;
    // Give a spam burst a brief moment so a leading "." and the following
    // image can both be captured as evidence.
    if messages.len() < 2 {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        let refreshed = fetch_recent_user_messages(ctx, message).await;
        if refreshed.len() >= messages.len() {
            messages = refreshed;
        }
    }
    if !messages.iter().any(|item| item.id == message.id) {
        messages.push(message.clone());
    }
    messages.sort_by_key(|item| std::cmp::Reverse(item.id.get()));
    messages.truncate(2);
    messages
}

async fn capture_evidence(
    data: &Data,
    messages: &[serenity::Message],
) -> Option<CapturedEvidence> {
    for message in messages {
        let Some(attachment) = message
            .attachments
            .iter()
            .find(|attachment| is_image_attachment(attachment))
        else {
            continue;
        };
        match crate::shared::http::fetch_bytes(&data.http, &attachment.url, 8 * 1024 * 1024).await
        {
            Ok(bytes) => {
                return Some(CapturedEvidence {
                    data: bytes,
                    filename: sanitize_filename(&attachment.filename),
                    content_type: attachment.content_type.clone(),
                })
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    attachment = %attachment.id,
                    "failed to download honeypot image evidence"
                );
            }
        }
    }
    None
}

fn actions_row(event_id: i64) -> serenity::CreateActionRow {
    serenity::CreateActionRow::Buttons(vec![serenity::CreateButton::new(format!(
        "honeypot:actions:{event_id}"
    ))
    .label("Acciones")
    .emoji(serenity::ReactionType::Unicode("🛠️".into()))
    .style(serenity::ButtonStyle::Primary)])
}

#[allow(clippy::too_many_arguments)]
fn build_log_embed(
    event_id: i64,
    user_id: u64,
    username: &str,
    channel_id: u64,
    configured_action: &str,
    action_result: &str,
    content: &str,
    image_filename: Option<&str>,
) -> serenity::CreateEmbed {
    let mut embed = responses::embed_colored(
        "🍯 Honeypot activado",
        responses::colors::WARNING,
    )
    .description(format!(
        "**{}** (`{}`) disparó la honeypot en <#{}>.",
        username, user_id, channel_id
    ))
    .field("⚙️ Acción", action_label(configured_action), true)
    .field("📋 Resultado", truncate_chars(action_result, 500), true)
    .field(
        "🧾 Muestra (últimos 2 mensajes)",
        if content.is_empty() {
            "Sin texto".to_string()
        } else {
            truncate_chars(content, 900)
        },
        false,
    );
    if let Some(filename) = image_filename {
        embed = embed.image(format!("attachment://{filename}"));
    }
    embed.footer(serenity::CreateEmbedFooter::new(format!(
        "Honeypot Event ID: {event_id} · Usa Acciones para sancionar y generar el reporte."
    )))
}

fn build_report_embed(
    event: &repo::HoneypotEvent,
    sanction: &str,
    reason: &str,
    staff_id: u64,
    staff_name: &str,
    sanction_result: &str,
    image_ref: Option<&str>,
) -> serenity::CreateEmbed {
    let target = format!("<@{}> (`{}`)", event.user_id, event.username);
    let mut embed = responses::embed_colored(
        "📝 Reporte de Acción de Moderación — Honeypot",
        responses::colors::INFO,
    )
    .description(format!(
        "Reporte completado por <@{staff_id}> (`{staff_name}`)"
    ))
    .field(
        "👮 Staff",
        format!("<@{staff_id}>\n`ID: {staff_id}`"),
        true,
    )
    .field(
        "🛡️ Sanción",
        format!(
            "{}\nResultado: {}",
            sanction_label(sanction),
            truncate_chars(sanction_result, 400)
        ),
        true,
    )
    .field(
        "📍 Canal honeypot",
        format!("<#{}>\n#{}", event.channel_id, event.channel_name),
        true,
    )
    .field("👤 Usuario reportado", target, true)
    .field(
        "⚙️ Acción automática",
        action_label(&event.action),
        true,
    )
    .field("🆔 Evento", format!("`{}`", event.id), true)
    .field("📝 Motivo", truncate_chars(reason, 1000), false)
    .field(
        "🧾 Muestra (últimos 2 mensajes)",
        event
            .message_content
            .as_deref()
            .map(|content| truncate_chars(content, 900))
            .unwrap_or_else(|| "Sin texto".into()),
        false,
    )
    .field(
        "📅 Fecha del evento",
        event
            .created_at
            .map(|value| value.to_string())
            .unwrap_or_else(|| "Desconocida".into()),
        true,
    );
    if let Some(image) = image_ref {
        embed = embed.image(image.to_string());
    }
    embed.footer(serenity::CreateEmbedFooter::new(format!(
        "Honeypot Event ID: {}",
        event.id
    )))
}

fn member_bypasses_honeypot(
    ctx: &serenity::Context,
    guild_id: serenity::GuildId,
    channel_id: serenity::ChannelId,
    member: Option<&serenity::Member>,
) -> bool {
    let Some(member) = member else {
        return false;
    };
    let Some(guild) = ctx.cache.guild(guild_id) else {
        return false;
    };
    let Some(channel) = guild.channels.get(&channel_id) else {
        return false;
    };
    let permissions = guild.user_permissions_in(channel, member);
    permissions.administrator()
        || permissions.manage_guild()
        || permissions.manage_messages()
}

/// Trigger honeypot handling for a guild message. Returns true when the message
/// belongs to a honeypot channel and was consumed by this module.
pub async fn handle_honeypot_message(
    ctx: &serenity::Context,
    data: &Data,
    message: &serenity::Message,
) -> Result<bool> {
    let Some(guild_id) = message.guild_id else {
        return Ok(false);
    };
    let Some(config) = repo::get_channel(
        &data.pool,
        guild_id.get() as i64,
        message.channel_id.get() as i64,
    )
    .await?
    else {
        return Ok(false);
    };

    if message.author.bot {
        return Ok(true);
    }

    let member = message.member(ctx).await.ok();
    if member_bypasses_honeypot(
        ctx,
        guild_id,
        message.channel_id,
        member.as_ref(),
    ) {
        return Ok(true);
    }

    // Spam floods can emit several message events before the first action
    // finishes. Ignore duplicates for the same user/guild in a short window,
    // but leave the message available so the active handler can include the
    // burst (for example "." followed by an image) in the evidence sample.
    if repo::recent_event_exists(
        &data.pool,
        guild_id.get() as i64,
        message.author.id.get() as i64,
        15,
    )
    .await?
    {
        return Ok(true);
    }

    let channel_name = ctx
        .cache
        .guild(guild_id)
        .and_then(|guild| {
            guild
                .channels
                .get(&message.channel_id)
                .map(|channel| channel.name.clone())
        })
        .unwrap_or_else(|| message.channel_id.to_string());

    // Capture the last two messages as evidence BEFORE executing the action
    // or deleting messages.
    let evidence_messages = collect_evidence_messages(ctx, message).await;
    let evidence = capture_evidence(data, &evidence_messages).await;
    let content = sample_text(&evidence_messages);

    let event_id = repo::create_event(
        &data.pool,
        &repo::NewHoneypotEvent {
            guild_id: guild_id.get() as i64,
            channel_id: message.channel_id.get() as i64,
            channel_name: &channel_name,
            message_id: message.id.get() as i64,
            user_id: message.author.id.get() as i64,
            username: &message.author.name,
            action: &config.action,
            message_content: if content.is_empty() {
                None
            } else {
                Some(content.as_str())
            },
            image_data: evidence.as_ref().map(|item| item.data.as_slice()),
            image_filename: evidence.as_ref().map(|item| item.filename.as_str()),
            image_content_type: evidence
                .as_ref()
                .and_then(|item| item.content_type.as_deref()),
        },
    )
    .await?;

    let action_result = match apply_configured_action(
        ctx,
        &data.pool,
        guild_id,
        message.author.id,
        message.channel_id,
        &config,
    )
    .await
    {
        Ok(result) => result,
        Err(error) => {
            tracing::error!(
                error = %error.log_detail(),
                event_id,
                "honeypot automatic action failed"
            );
            format!("❌ {}", error.public_message())
        }
    };
    repo::set_event_action_result(&data.pool, event_id, &action_result).await?;

    if let Some(log_channel_id) = honeypot_log_channel(&data.pool).await? {
        let embed = build_log_embed(
            event_id,
            message.author.id.get(),
            &message.author.name,
            message.channel_id.get(),
            &config.action,
            &action_result,
            &content,
            evidence.as_ref().map(|item| item.filename.as_str()),
        );
        let mut log_message = serenity::CreateMessage::new()
            .embed(embed)
            .components(vec![actions_row(event_id)]);
        if let Some(item) = &evidence {
            log_message = log_message.add_file(serenity::CreateAttachment::bytes(
                item.data.clone(),
                item.filename.clone(),
            ));
        }
        if let Some(role_id) = staff_repo::config_i64(&data.pool, "honeypot_log_role").await? {
            log_message = log_message.content(format!("<@&{role_id}>"));
        }

        let log_channel = serenity::ChannelId::new(log_channel_id as u64);
        match log_channel.send_message(ctx, log_message).await {
            Ok(sent) => {
                let evidence_url = sent.attachments.first().map(|item| item.url.clone());
                repo::update_event_log(
                    &data.pool,
                    event_id,
                    log_channel_id,
                    sent.id.get() as i64,
                    &action_result,
                    evidence_url.as_deref(),
                )
                .await?;
                // Discord now owns the uploaded attachment; delete our DB copy.
                if evidence.is_some() && evidence_url.is_some() {
                    repo::clear_event_image(&data.pool, event_id).await?;
                }
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    event_id,
                    "failed to send honeypot log"
                );
            }
        }
    } else {
        tracing::warn!(event_id, "no honeypot log channel configured");
    }

    Ok(true)
}

async fn apply_configured_action(
    ctx: &serenity::Context,
    pool: &crate::persistence::pool::DbPool,
    guild_id: serenity::GuildId,
    user_id: serenity::UserId,
    trigger_channel: serenity::ChannelId,
    config: &repo::HoneypotChannel,
) -> Result<String> {
    let reason = format!("Honeypot: {}", action_label(&config.action));
    match config.action.as_str() {
        ACTION_SOFTBAN => {
            let days = config.delete_days.clamp(0, 7) as u8;
            send_appeal_dm(ctx, pool, guild_id, user_id, ACTION_SOFTBAN).await;
            guild_id
                .ban_with_reason(&ctx.http, user_id, days, &reason)
                .await?;
            guild_id.unban(&ctx.http, user_id).await?;
            Ok(format!(
                "Softban aplicado correctamente · mensajes eliminados: {days} día(s)"
            ))
        }
        ACTION_BAN => {
            let days = config.delete_days.clamp(0, 7) as u8;
            send_appeal_dm(ctx, pool, guild_id, user_id, ACTION_BAN).await;
            guild_id
                .ban_with_reason(&ctx.http, user_id, days, &reason)
                .await?;
            Ok(format!(
                "Ban aplicado correctamente · mensajes eliminados: {days} día(s)"
            ))
        }
        ACTION_TIMEOUT => {
            send_appeal_dm(ctx, pool, guild_id, user_id, ACTION_TIMEOUT).await;
            let hours = config.timeout_hours.clamp(1, 672);
            let until = serenity::Timestamp::from_unix_timestamp(
                Utc::now().timestamp() + i64::from(hours) * 3600,
            )
            .unwrap_or_else(|_| serenity::Timestamp::now());
            let builder = serenity::EditMember::new()
                .disable_communication_until_datetime(until)
                .audit_log_reason(&reason);
            guild_id.edit_member(ctx, user_id, builder).await?;
            let deleted = purge_recent_user_messages(
                ctx,
                guild_id,
                user_id,
                config.delete_days,
                trigger_channel,
            )
            .await;
            Ok(format!(
                "Timeout de {hours}h aplicado · {deleted} mensaje(s) eliminados"
            ))
        }
        ACTION_ROLE => {
            let Some(role_id) = config.role_id else {
                return Err(BotError::InvalidInput(
                    "La honeypot no tiene un rol configurado.".into(),
                ));
            };
            let member = guild_id.member(ctx, user_id).await?;
            member
                .add_role(&ctx.http, serenity::RoleId::new(role_id as u64))
                .await?;
            Ok(format!("Rol <@&{role_id}> asignado correctamente"))
        }
        other => Err(BotError::InvalidInput(format!(
            "Acción de honeypot desconocida: {other}"
        ))),
    }
}

async fn apply_manual_sanction(
    ctx: &serenity::Context,
    pool: &crate::persistence::pool::DbPool,
    guild_id: serenity::GuildId,
    user_id: serenity::UserId,
    trigger_channel: serenity::ChannelId,
    sanction: &str,
    reason: &str,
) -> Result<String> {
    let audit_reason = truncate_chars(&format!("Honeypot: {reason}"), 450);
    match sanction {
        "timeout" => {
            send_appeal_dm(ctx, pool, guild_id, user_id, ACTION_TIMEOUT).await;
            let until = serenity::Timestamp::from_unix_timestamp(
                Utc::now().timestamp() + 24 * 3600,
            )
            .unwrap_or_else(|_| serenity::Timestamp::now());
            let builder = serenity::EditMember::new()
                .disable_communication_until_datetime(until)
                .audit_log_reason(&audit_reason);
            guild_id.edit_member(ctx, user_id, builder).await?;
            let deleted = purge_recent_user_messages(
                ctx,
                guild_id,
                user_id,
                1,
                trigger_channel,
            )
            .await;
            Ok(format!(
                "Timeout de 24h aplicado · {deleted} mensaje(s) eliminados"
            ))
        }
        "kick" => {
            send_appeal_dm(ctx, pool, guild_id, user_id, "kick").await;
            guild_id
                .kick_with_reason(&ctx.http, user_id, &audit_reason)
                .await?;
            Ok("Kick aplicado correctamente".into())
        }
        ACTION_SOFTBAN => {
            send_appeal_dm(ctx, pool, guild_id, user_id, ACTION_SOFTBAN).await;
            guild_id
                .ban_with_reason(&ctx.http, user_id, 1, &audit_reason)
                .await?;
            guild_id.unban(&ctx.http, user_id).await?;
            Ok("Softban aplicado correctamente · mensajes de 1 día eliminados".into())
        }
        ACTION_BAN => {
            send_appeal_dm(ctx, pool, guild_id, user_id, ACTION_BAN).await;
            guild_id
                .ban_with_reason(&ctx.http, user_id, 1, &audit_reason)
                .await?;
            Ok("Ban aplicado correctamente · mensajes de 1 día eliminados".into())
        }
        "none" => Ok("Sin sanción adicional; solo se generó el reporte".into()),
        other => Err(BotError::InvalidInput(format!(
            "Sanción desconocida: {other}"
        ))),
    }
}

async fn send_appeal_dm(
    ctx: &serenity::Context,
    pool: &crate::persistence::pool::DbPool,
    guild_id: serenity::GuildId,
    user_id: serenity::UserId,
    action: &str,
) {
    let action_text = match action {
        ACTION_BAN => "baneado",
        ACTION_SOFTBAN => "expulsado mediante softban",
        "kick" => "expulsado",
        ACTION_TIMEOUT => "silenciado temporalmente (timeout)",
        _ => return,
    };
    let is_timeout = action == ACTION_TIMEOUT;
    let guild_name = ctx
        .cache
        .guild(guild_id)
        .map(|guild| guild.name.clone())
        .unwrap_or_else(|| "el servidor".to_string());
    let appeal_url = staff_repo::get_config_json(pool, "honeypot_appeal_url")
        .await
        .ok()
        .flatten()
        .and_then(|value| value.as_str().map(str::trim).map(str::to_string))
        .filter(|url| !url.is_empty());
    let appeal_action = if is_timeout {
        "apelar el muteo/timeout"
    } else {
        "apelar esta sanción"
    };
    let appeal_line = match &appeal_url {
        Some(url) => format!(
            "Puedes **{appeal_action}** mediante el siguiente enlace: {url}"
        ),
        None => format!(
            "Puedes **{appeal_action}** contactando con el equipo de staff del servidor."
        ),
    };
    let review_note = if is_timeout {
        "**Estado de revisión:** este silenciamiento (timeout) es una medida temporal; \
         tu cuenta **no ha sido baneada permanentemente** del servidor.\n\n"
    } else {
        ""
    };
    let content = format!(
        "Has sido **{action_text}** del servidor **{guild_name}** por el sistema **Honeypot**.\n\n\
         **¿Qué es Honeypot?**\n\
         Es un sistema automático anti-spam que protege el servidor: detecta mensajes \
         no autorizados o actividad sospechosa en canales trampa y aplica sanciones \
         automáticas.\n\n\
         **Motivo:** {HONEYPOT_DM_REASON}\n\n\
         {review_note}{appeal_line}\n\n\
         Si tu cuenta fue comprometida o crees que fue un error, revisa las siguientes \
         recomendaciones de seguridad:\n\n\
         **Recomendaciones de seguridad:**\n\
         • Cambia tu contraseña y cierra sesión en todos los dispositivos.\n\
         • Activa la verificación en dos pasos (2FA).\n\
         • Revisa aplicaciones autorizadas/conexiones y elimina las que no reconozcas.\n\
         • No compartas códigos, tokens ni enlaces sospechosos."
    );
    match user_id.create_dm_channel(&ctx.http).await {
        Ok(dm) => {
            if let Err(error) = dm.id.say(&ctx.http, content).await {
                tracing::warn!(
                    error = %error,
                    user = %user_id,
                    "failed to send honeypot appeal DM"
                );
            }
        }
        Err(error) => {
            tracing::warn!(
                error = %error,
                user = %user_id,
                "failed to open honeypot appeal DM channel"
            );
        }
    }
}

async fn purge_channel_messages(
    ctx: &serenity::Context,
    channel_id: serenity::ChannelId,
    user_id: serenity::UserId,
    cutoff: i64,
) -> u64 {
    let mut deleted = 0u64;
    let mut before: Option<serenity::MessageId> = None;
    for _page in 0..20 {
        let mut request = serenity::GetMessages::new().limit(100);
        if let Some(before_id) = before {
            request = request.before(before_id);
        }
        let messages = match channel_id.messages(ctx, request).await {
            Ok(messages) => messages,
            Err(error) => {
                tracing::debug!(
                    error = %error,
                    channel = %channel_id,
                    "honeypot purge could not read channel"
                );
                break;
            }
        };
        if messages.is_empty() {
            break;
        }
        let oldest = messages.last().map(|message| message.id);
        let mut matched = Vec::new();
        let mut passed_cutoff = false;
        for message in &messages {
            let timestamp = message.timestamp.unix_timestamp();
            if timestamp < cutoff {
                passed_cutoff = true;
            }
            if message.author.id == user_id && timestamp >= cutoff {
                matched.push(message.id);
            }
        }
        for chunk in matched.chunks(100) {
            let ids: Vec<serenity::MessageId> = chunk.to_vec();
            match channel_id.delete_messages(ctx, ids.clone()).await {
                Ok(()) => deleted += ids.len() as u64,
                Err(error) => {
                    tracing::debug!(
                        error = %error,
                        channel = %channel_id,
                        "honeypot bulk delete failed; trying individual deletes"
                    );
                    for id in ids {
                        if channel_id.delete_message(ctx, id).await.is_ok() {
                            deleted += 1;
                        }
                    }
                }
            }
        }
        if passed_cutoff || messages.len() < 100 {
            break;
        }
        before = oldest;
    }
    deleted
}

/// Deletes the user's messages within the configured day window across all
/// cached guild text channels. Used by timeout honeypots because Discord only
/// offers bulk message deletion through ban, and timeout must not ban.
async fn purge_recent_user_messages(
    ctx: &serenity::Context,
    guild_id: serenity::GuildId,
    user_id: serenity::UserId,
    days: i32,
    trigger_channel: serenity::ChannelId,
) -> u64 {
    if days <= 0 {
        return 0;
    }
    let channels = {
        let Some(guild) = ctx.cache.guild(guild_id) else {
            return 0;
        };
        let mut channels: Vec<serenity::ChannelId> = guild
            .channels
            .values()
            .filter(|channel| {
                matches!(
                    channel.kind,
                    serenity::ChannelType::Text | serenity::ChannelType::News
                )
            })
            .map(|channel| channel.id)
            .collect();
        if !channels.contains(&trigger_channel) {
            channels.push(trigger_channel);
        }
        channels
    };

    let cutoff = (Utc::now() - chrono::Duration::days(i64::from(days))).timestamp();
    let mut stream = futures::stream::iter(channels.into_iter().map(|channel_id| {
        purge_channel_messages(ctx, channel_id, user_id, cutoff)
    }))
    .buffer_unordered(8);
    let mut deleted = 0u64;
    while let Some(count) = stream.next().await {
        deleted += count;
    }
    deleted
}

async fn is_authorized(
    ctx: &serenity::Context,
    data: &Data,
    member: Option<&serenity::Member>,
    guild_id: Option<serenity::GuildId>,
    channel_id: serenity::ChannelId,
) -> bool {
    let roles: Vec<u64> = member
        .map(|member| member.roles.iter().map(|role| role.get()).collect())
        .unwrap_or_default();
    if staff_repo::is_staff(&data.pool, &roles)
        .await
        .unwrap_or(false)
    {
        return true;
    }
    let Some(guild_id) = guild_id else {
        return false;
    };
    let Some(member) = member else {
        return false;
    };
    let Some(guild) = ctx.cache.guild(guild_id) else {
        return false;
    };
    let Some(channel) = guild.channels.get(&channel_id) else {
        return false;
    };
    let permissions = guild.user_permissions_in(channel, member);
    permissions.administrator() || permissions.manage_guild()
}

async fn reply_component_ephemeral(
    ctx: &serenity::Context,
    interaction: &serenity::ComponentInteraction,
    content: impl Into<String>,
) {
    let _ = interaction
        .create_response(
            &ctx.http,
            serenity::CreateInteractionResponse::Message(
                serenity::CreateInteractionResponseMessage::new()
                    .content(content)
                    .ephemeral(true),
            ),
        )
        .await;
}

async fn reply_modal_ephemeral(
    ctx: &serenity::Context,
    interaction: &serenity::ModalInteraction,
    content: impl Into<String>,
) {
    let _ = interaction
        .create_response(
            &ctx.http,
            serenity::CreateInteractionResponse::Message(
                serenity::CreateInteractionResponseMessage::new()
                    .content(content)
                    .ephemeral(true),
            ),
        )
        .await;
}

async fn followup_modal_ephemeral(
    ctx: &serenity::Context,
    interaction: &serenity::ModalInteraction,
    content: impl Into<String>,
) {
    let builder = serenity::CreateInteractionResponseFollowup::new()
        .content(content)
        .ephemeral(true);
    let _ = interaction.create_followup(&ctx.http, builder).await;
}

fn event_matches_guild(
    event: &repo::HoneypotEvent,
    guild_id: Option<serenity::GuildId>,
) -> bool {
    guild_id.map(|id| id.get() as i64) == Some(event.guild_id)
}

pub async fn handle_honeypot_component(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ComponentInteraction,
    custom_id: &str,
) -> Result<bool> {
    let Some(rest) = custom_id.strip_prefix("honeypot:") else {
        return Ok(false);
    };
    let mut fields = rest.splitn(3, ':');
    let kind = fields.next().unwrap_or_default();
    match kind {
        "actions" => {
            let event_id = fields
                .next()
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(0);
            if !is_authorized(
                ctx,
                data,
                interaction.member.as_ref(),
                interaction.guild_id,
                interaction.channel_id,
            )
            .await
            {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Solo el staff puede usar las acciones de honeypot.",
                )
                .await;
                return Ok(true);
            }
            let Some(event) = repo::get_event(&data.pool, event_id).await? else {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Este evento de honeypot ya expiró o no existe.",
                )
                .await;
                return Ok(true);
            };
            if !event_matches_guild(&event, interaction.guild_id) {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Este evento no pertenece a este servidor.",
                )
                .await;
                return Ok(true);
            }
            if event.reported_at.is_some() {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "✅ Este evento ya fue procesado y reportado.",
                )
                .await;
                return Ok(true);
            }
            let options = vec![
                serenity::CreateSelectMenuOption::new(
                    "Timeout (24h + eliminar mensajes recientes)",
                    "timeout",
                ),
                serenity::CreateSelectMenuOption::new("Kick", "kick"),
                serenity::CreateSelectMenuOption::new("Softban (1 día)", ACTION_SOFTBAN),
                serenity::CreateSelectMenuOption::new("Ban (1 día)", ACTION_BAN),
                serenity::CreateSelectMenuOption::new(
                    "Sin sanción adicional (solo reporte)",
                    "none",
                ),
            ];
            let select = serenity::CreateSelectMenu::new(
                format!("honeypot:sanction_select:{event_id}"),
                serenity::CreateSelectMenuKind::String { options },
            )
            .placeholder("Selecciona la sanción");
            let response = serenity::CreateInteractionResponseMessage::new()
                .content(format!(
                    "Selecciona la sanción para **{}** (`{}`).",
                    event.username, event.user_id
                ))
                .components(vec![serenity::CreateActionRow::SelectMenu(select)])
                .ephemeral(true);
            if let Err(error) = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(response),
                )
                .await
            {
                tracing::warn!(
                    error = %error,
                    event_id,
                    "failed to open honeypot actions menu"
                );
            }
            Ok(true)
        }
        "sanction_select" => {
            let event_id = fields
                .next()
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(0);
            if !is_authorized(
                ctx,
                data,
                interaction.member.as_ref(),
                interaction.guild_id,
                interaction.channel_id,
            )
            .await
            {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Solo el staff puede usar las acciones de honeypot.",
                )
                .await;
                return Ok(true);
            }
            let selected = match &interaction.data.kind {
                serenity::ComponentInteractionDataKind::StringSelect { values } => {
                    values.first().cloned().unwrap_or_default()
                }
                _ => String::new(),
            };
            if !matches!(
                selected.as_str(),
                "timeout" | "kick" | ACTION_SOFTBAN | ACTION_BAN | "none"
            ) {
                reply_component_ephemeral(ctx, interaction, "❌ Sanción no válida.")
                    .await;
                return Ok(true);
            }
            let Some(event) = repo::get_event(&data.pool, event_id).await? else {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Este evento de honeypot ya expiró o no existe.",
                )
                .await;
                return Ok(true);
            };
            if !event_matches_guild(&event, interaction.guild_id) {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Este evento no pertenece a este servidor.",
                )
                .await;
                return Ok(true);
            }
            if event.reported_at.is_some() {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "✅ Este evento ya fue procesado y reportado.",
                )
                .await;
                return Ok(true);
            }
            let reason_button = serenity::CreateButton::new(format!(
                "honeypot:reason:{event_id}:{selected}"
            ))
            .label("Escribir motivo")
            .emoji(serenity::ReactionType::Unicode("📝".into()))
            .style(serenity::ButtonStyle::Primary);
            let response = serenity::CreateInteractionResponseMessage::new()
                .content(format!(
                    "Sanción seleccionada: **{}**\nPulsa el botón para escribir el motivo y confirmar.",
                    sanction_label(&selected)
                ))
                .components(vec![serenity::CreateActionRow::Buttons(vec![
                    reason_button,
                ])])
                .ephemeral(true);
            if let Err(error) = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::UpdateMessage(response),
                )
                .await
            {
                tracing::warn!(
                    error = %error,
                    event_id,
                    selected = %selected,
                    "failed to update honeypot sanction selection"
                );
            }
            Ok(true)
        }
        "reason" => {
            let event_id = fields
                .next()
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(0);
            let sanction = fields.next().unwrap_or_default().to_string();
            if !is_authorized(
                ctx,
                data,
                interaction.member.as_ref(),
                interaction.guild_id,
                interaction.channel_id,
            )
            .await
            {
                reply_component_ephemeral(
                    ctx,
                    interaction,
                    "❌ Solo el staff puede usar las acciones de honeypot.",
                )
                .await;
                return Ok(true);
            }
            if !matches!(
                sanction.as_str(),
                "timeout" | "kick" | ACTION_SOFTBAN | ACTION_BAN | "none"
            ) {
                reply_component_ephemeral(ctx, interaction, "❌ Sanción no válida.")
                    .await;
                return Ok(true);
            }
            let modal = serenity::CreateModal::new(
                format!("honeypot:modal:{event_id}:{sanction}"),
                format!("Motivo — {}", sanction_label(&sanction)),
            )
            .components(vec![serenity::CreateActionRow::InputText(
                serenity::CreateInputText::new(
                    serenity::InputTextStyle::Paragraph,
                    "Motivo",
                    "reason",
                )
                .placeholder("Escribe el motivo del reporte")
                .max_length(500)
                .required(true),
            )]);
            if let Err(error) = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Modal(modal),
                )
                .await
            {
                tracing::warn!(
                    error = %error,
                    event_id,
                    sanction = %sanction,
                    "failed to open honeypot reason modal"
                );
            }
            Ok(true)
        }
        "modal" => Ok(false),
        _ => Ok(false),
    }
}

fn actor_outranks_target(
    ctx: &serenity::Context,
    actor: Option<&serenity::Member>,
    guild_id: serenity::GuildId,
    target_id: u64,
) -> bool {
    let Some(actor) = actor else {
        return false;
    };
    let Some(guild) = ctx.cache.guild(guild_id) else {
        return true;
    };
    if guild.owner_id == actor.user.id {
        return true;
    }
    let top_position = |roles: &[serenity::RoleId]| {
        roles
            .iter()
            .filter_map(|role_id| guild.roles.get(role_id).map(|role| role.position))
            .max()
            .unwrap_or(0)
    };
    let actor_top = top_position(&actor.roles);
    let target_top = guild
        .members
        .get(&serenity::UserId::new(target_id))
        .map(|member| top_position(&member.roles))
        .unwrap_or(0);
    actor_top > target_top
}

pub async fn handle_honeypot_modal(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ModalInteraction,
    custom_id: &str,
) -> Result<bool> {
    let Some(rest) = custom_id.strip_prefix("honeypot:modal:") else {
        return Ok(false);
    };
    let mut fields = rest.splitn(2, ':');
    let event_id = fields
        .next()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let sanction = fields.next().unwrap_or_default().to_string();
    if !matches!(
        sanction.as_str(),
        "timeout" | "kick" | ACTION_SOFTBAN | ACTION_BAN | "none"
    ) {
        reply_modal_ephemeral(ctx, interaction, "❌ Sanción no válida.").await;
        return Ok(true);
    }
    if !is_authorized(
        ctx,
        data,
        interaction.member.as_ref(),
        interaction.guild_id,
        interaction.channel_id,
    )
    .await
    {
        reply_modal_ephemeral(
            ctx,
            interaction,
            "❌ Solo el staff puede usar las acciones de honeypot.",
        )
        .await;
        return Ok(true);
    }

    let reason = interaction
        .data
        .components
        .iter()
        .flat_map(|row| row.components.iter())
        .find_map(|component| match component {
            serenity::ActionRowComponent::InputText(input) if input.custom_id == "reason" => {
                input.value.clone()
            }
            _ => None,
        })
        .unwrap_or_default()
        .trim()
        .to_string();
    if reason.is_empty() || reason.chars().count() > 500 {
        reply_modal_ephemeral(
            ctx,
            interaction,
            "❌ El motivo es obligatorio y no puede superar 500 caracteres.",
        )
        .await;
        return Ok(true);
    }

    let Some(event) = repo::get_event(&data.pool, event_id).await? else {
        reply_modal_ephemeral(
            ctx,
            interaction,
            "❌ Este evento de honeypot ya expiró o no existe.",
        )
        .await;
        return Ok(true);
    };
    if !event_matches_guild(&event, interaction.guild_id) {
        reply_modal_ephemeral(
            ctx,
            interaction,
            "❌ Este evento no pertenece a este servidor.",
        )
        .await;
        return Ok(true);
    }
    if event.reported_at.is_some() {
        reply_modal_ephemeral(
            ctx,
            interaction,
            "✅ Este evento ya fue procesado y reportado.",
        )
        .await;
        return Ok(true);
    }

    let guild_id = serenity::GuildId::new(event.guild_id as u64);
    let target_id = serenity::UserId::new(event.user_id as u64);
    if sanction != "none"
        && !actor_outranks_target(
            ctx,
            interaction.member.as_ref(),
            guild_id,
            event.user_id as u64,
        )
    {
        reply_modal_ephemeral(
            ctx,
            interaction,
            "❌ No puedes sancionar a un miembro con un rol igual o superior al tuyo.",
        )
        .await;
        return Ok(true);
    }

    // Acknowledge the modal immediately so long sanctions/purges do not expire
    // the interaction before the report response is sent.
    let _ = interaction.defer_ephemeral(&ctx.http).await;

    let trigger_channel = serenity::ChannelId::new(event.channel_id as u64);
    let sanction_result = match apply_manual_sanction(
        ctx,
        &data.pool,
        guild_id,
        target_id,
        trigger_channel,
        &sanction,
        &reason,
    )
    .await
    {
        Ok(result) => result,
        Err(error) => {
            tracing::warn!(
                error = %error.log_detail(),
                event_id,
                sanction = %sanction,
                "failed to apply manual honeypot sanction"
            );
            followup_modal_ephemeral(
                ctx,
                interaction,
                format!(
                    "❌ No se pudo aplicar la sanción: {}",
                    error.public_message()
                ),
            )
            .await;
            return Ok(true);
        }
    };

    let Some(report_channel_id) = staff_repo::config_i64(&data.pool, "support_channel").await?
    else {
        followup_modal_ephemeral(
            ctx,
            interaction,
            "❌ No tienes un canal de reportes aún configurado.\n\n\
             Usa `/staff config_channel <canal>` para configurarlo.\n\
             Puedes revisar los comandos de configuración con `/help` → **Staff**.",
        )
        .await;
        return Ok(true);
    };

    let attachment = if event.evidence_url.is_none() {
        event.image_data.as_ref().map(|bytes| {
            serenity::CreateAttachment::bytes(
                bytes.clone(),
                event
                    .image_filename
                    .clone()
                    .unwrap_or_else(|| "evidence.png".into()),
            )
        })
    } else {
        None
    };
    let image_ref = if let Some(url) = &event.evidence_url {
        Some(url.clone())
    } else {
        event
            .image_filename
            .as_ref()
            .filter(|_| event.image_data.is_some())
            .map(|filename| format!("attachment://{filename}"))
    };

    let embed = build_report_embed(
        &event,
        &sanction,
        &reason,
        interaction.user.id.get(),
        &interaction.user.name,
        &sanction_result,
        image_ref.as_deref(),
    );
    let mut report_message = serenity::CreateMessage::new().embed(embed);
    if let Some(attachment) = attachment {
        report_message = report_message.add_file(attachment);
    }
    let report_channel = serenity::ChannelId::new(report_channel_id as u64);
    let sent = match report_channel.send_message(ctx, report_message).await {
        Ok(message) => message,
        Err(error) => {
            tracing::error!(error = %error, event_id, "failed to send honeypot report");
            followup_modal_ephemeral(
                ctx,
                interaction,
                "❌ No se pudo enviar el reporte al canal configurado.",
            )
            .await;
            return Ok(true);
        }
    };

    let staff_id = interaction.user.id.get() as i64;
    let target_label = format!("{} (ID: {})", event.username, event.user_id);
    let command_name = if sanction == "none" {
        "honeypot"
    } else {
        sanction.as_str()
    };
    let command_id = match staff_repo::log_dyno_command(
        &data.pool,
        staff_id,
        &interaction.user.name,
        command_name,
        event.channel_id,
        &event.channel_name,
        Some(event.message_id),
        Some(target_label.as_str()),
        Some(reason.as_str()),
    )
    .await
    {
        Ok(id) => id,
        Err(error) => {
            tracing::error!(
                error = %error.log_detail(),
                event_id,
                "failed to log honeypot staff command"
            );
            followup_modal_ephemeral(
                ctx,
                interaction,
                "❌ El reporte se envió, pero no se pudo registrar en la base de datos.",
            )
            .await;
            return Ok(true);
        }
    };
    let evidence_ref = if let Some(url) = &event.evidence_url {
        Some(url.clone())
    } else {
        event
            .image_filename
            .as_ref()
            .filter(|_| event.image_data.is_some())
            .map(|filename| format!("attachment://{filename}"))
    };
    if let Err(error) = staff_repo::create_report(
        &data.pool,
        staff_id,
        &interaction.user.name,
        command_id,
        "honeypot",
        Some(target_label.as_str()),
        &reason,
        evidence_ref.as_deref(),
        Some(sent.id.get() as i64),
        Some(report_channel_id),
    )
    .await
    {
        tracing::error!(
            error = %error.log_detail(),
            event_id,
            "failed to persist honeypot report"
        );
        followup_modal_ephemeral(
            ctx,
            interaction,
            "❌ El reporte se envió, pero no se pudo guardar en la base de datos.",
        )
        .await;
        return Ok(true);
    }

    repo::record_event_report(
        &data.pool,
        event_id,
        &sanction,
        &reason,
        staff_id,
    )
    .await?;
    // Evidence bytes are no longer needed after the report is sent.
    repo::clear_event_image(&data.pool, event_id).await?;

    if let (Some(log_channel), Some(log_message)) =
        (event.log_channel_id, event.log_message_id)
    {
        let edit = serenity::EditMessage::new().components(vec![]);
        let _ = ctx
            .http
            .edit_message(
                serenity::ChannelId::new(log_channel as u64),
                serenity::MessageId::new(log_message as u64),
                &edit,
                Vec::new(),
            )
            .await;
    }

    followup_modal_ephemeral(
        ctx,
        interaction,
        format!(
            "✅ Reporte enviado a <#{}>. Sanción: {}.",
            report_channel_id,
            sanction_label(&sanction)
        ),
    )
    .await;
    Ok(true)
}
