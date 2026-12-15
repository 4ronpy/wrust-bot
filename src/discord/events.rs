use std::time::Duration;

use poise::serenity_prelude::{self as serenity, Mentionable};
use regex::Regex;

use crate::app::{Data, PendingReminder, ReportDraft};
use crate::discord::commands::{
    basic, channel_config, help, interactions, staff as staff_commands,
};
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::relationships as rel;
use crate::persistence::repositories::ChannelConfigRepository;
use crate::persistence::staff as staff_repo;

pub struct WestbotEventHandler;

#[serenity::async_trait]
impl serenity::EventHandler for WestbotEventHandler {
    async fn ready(&self, ctx: serenity::Context, data_about_bot: serenity::Ready) {
        tracing::info!(
            bot = %data_about_bot.user.name,
            id = %data_about_bot.user.id,
            guilds = data_about_bot.guilds.len(),
            "bot ready"
        );
        ctx.set_presence(
            Some(serenity::ActivityData::playing("w.help | WestCol")),
            serenity::OnlineStatus::Online,
        );
    }

    async fn guild_create(
        &self,
        ctx: serenity::Context,
        guild: serenity::Guild,
        is_new: Option<bool>,
    ) {
        tracing::info!(guild = %guild.name, id = %guild.id, is_new = ?is_new, "guild create");
        ctx.set_presence(
            Some(serenity::ActivityData::playing("w.help | WestCol")),
            serenity::OnlineStatus::Online,
        );
    }

    async fn guild_delete(
        &self,
        _ctx: serenity::Context,
        incomplete: serenity::UnavailableGuild,
        _full: Option<serenity::Guild>,
    ) {
        tracing::info!(guild = %incomplete.id, "guild removed");
    }

    async fn guild_member_addition(&self, ctx: serenity::Context, new_member: serenity::Member) {
        send_welcome(&ctx, &new_member).await;
    }

    async fn guild_member_removal(
        &self,
        ctx: serenity::Context,
        guild_id: serenity::GuildId,
        user: serenity::User,
        member_data_if_available: Option<serenity::Member>,
    ) {
        send_goodbye(&ctx, guild_id, &user, member_data_if_available.as_ref()).await;
    }

    async fn message(&self, _ctx: serenity::Context, message: serenity::Message) {
        if message.author.bot {
            return;
        }
        // AFK handling is handled by the Poise event handler with Data access.
        let _ = &message;
    }
}

pub async fn send_welcome(ctx: &serenity::Context, member: &serenity::Member) {
    let (channel_id, guild_name, member_count) = {
        let Some(guild) = ctx.cache.guild(member.guild_id) else {
            return;
        };
        let channel_id = guild
            .channels
            .values()
            .find(|c| c.name == "bienvenida" && c.kind == serenity::ChannelType::Text)
            .or_else(|| {
                guild
                    .channels
                    .values()
                    .find(|c| c.name == "general" && c.kind == serenity::ChannelType::Text)
            })
            .map(|c| c.id);
        (channel_id, guild.name.clone(), guild.member_count)
    };
    let Some(channel_id) = channel_id else {
        return;
    };
    let embed = responses::embed_colored("👋 ¡Nuevo miembro!", 0x00FF00)
        .description(format!(
            "¡Bienvenido {} a **{}**!",
            member.mention(),
            guild_name
        ))
        .thumbnail(member.user.face())
        .field("📊 Miembro número", format!("#{member_count}"), true)
        .field(
            "📅 Cuenta creada",
            member.user.created_at().format("%d/%m/%Y").to_string(),
            true,
        );
    let _ = channel_id
        .send_message(ctx, serenity::CreateMessage::new().embed(embed))
        .await;
}

pub async fn send_goodbye(
    ctx: &serenity::Context,
    guild_id: serenity::GuildId,
    user: &serenity::User,
    member: Option<&serenity::Member>,
) {
    let (channel_id, member_count) = {
        let Some(guild) = ctx.cache.guild(guild_id) else {
            return;
        };
        let channel_id = guild
            .channels
            .values()
            .find(|c| c.name == "despedidas" && c.kind == serenity::ChannelType::Text)
            .or_else(|| {
                guild
                    .channels
                    .values()
                    .find(|c| c.name == "general" && c.kind == serenity::ChannelType::Text)
            })
            .map(|c| c.id);
        (channel_id, guild.member_count)
    };
    let Some(channel_id) = channel_id else {
        return;
    };
    let embed = responses::embed_colored("👋 Miembro salió", 0xFF0000)
        .description(format!("**{}** ha abandonado el servidor", user.name))
        .thumbnail(
            member
                .map(|m| m.user.face())
                .unwrap_or_else(|| user.face()),
        )
        .field("📊 Miembros restantes", member_count.to_string(), true);
    let _ = channel_id
        .send_message(ctx, serenity::CreateMessage::new().embed(embed))
        .await;
}

pub fn poise_event_handler<'a>(
    framework: poise::FrameworkContext<'a, Data, BotError>,
    event: &'a serenity::FullEvent,
) -> futures::future::BoxFuture<'a, Result<()>> {
    Box::pin(poise_event_handler_inner(framework, event))
}

async fn poise_event_handler_inner(
    framework: poise::FrameworkContext<'_, Data, BotError>,
    event: &serenity::FullEvent,
) -> Result<()> {
    let ctx = framework.serenity_context;
    let data = framework.user_data;
    match event {
        serenity::FullEvent::Message { new_message } => {
            handle_message(ctx, data, new_message).await?;
        }
        serenity::FullEvent::GuildBanAddition {
            guild_id,
            banned_user,
        } => {
            if let Some(channel_id) = data.config.ban_log_channel_id {
                let embed = responses::embed_colored("Usuario Baneado", responses::colors::DANGER)
                    .description(format!(
                        "**{}** ha sido baneado del servidor",
                        banned_user.name
                    ))
                    .thumbnail(banned_user.face())
                    .field(
                        "👤 Usuario",
                        format!("{}\n{}", banned_user.mention(), banned_user.name),
                        true,
                    )
                    .field("🆔 ID", format!("`{}`", banned_user.id), true)
                    .field(
                        "📅 Cuenta creada",
                        banned_user.created_at().format("%d/%m/%Y").to_string(),
                        true,
                    )
                    .footer(serenity::CreateEmbedFooter::new(guild_id.to_string()));
                let _ = serenity::ChannelId::new(channel_id)
                    .send_message(ctx, serenity::CreateMessage::new().embed(embed))
                    .await;
            } else {
                tracing::warn!(
                    "GUILD_MODERATION ban event received but BAN_LOG_CHANNEL_ID is unset"
                );
            }
        }
        serenity::FullEvent::InteractionCreate { interaction } => match interaction {
            serenity::Interaction::Component(component) => {
                handle_component(ctx, data, component).await?;
            }
            serenity::Interaction::Modal(modal) => {
                handle_modal(ctx, data, modal).await?;
            }
            _ => {}
        },
        _ => {}
    }
    Ok(())
}

fn elapsed_text(since: chrono::DateTime<chrono::Utc>) -> String {
    let minutes = (chrono::Utc::now() - since).num_minutes();
    if minutes < 1 {
        "hace un momento".into()
    } else if minutes < 120 {
        format!("{minutes} min")
    } else {
        format!("{} h", minutes / 60)
    }
}

async fn handle_message(
    ctx: &serenity::Context,
    data: &Data,
    message: &serenity::Message,
) -> Result<()> {
    if message.author.bot || message.guild_id.is_none() {
        return Ok(());
    }

    if crate::discord::honeypot::handle_honeypot_message(ctx, data, message).await? {
        return Ok(());
    }

    // AFK: remove status on any message and notify when an AFK user is mentioned.
    let afk_entry = {
        data.afk
            .lock()
            .unwrap()
            .get(&message.author.id.get())
            .cloned()
    };
    if let Some(entry) = afk_entry {
        if entry.set_message_id != Some(message.id.get()) {
            data.afk.lock().unwrap().remove(&message.author.id.get());
            let embed =
                responses::embed_colored("👋 Bienvenido de vuelta", responses::colors::SUCCESS)
                    .description(format!(
                        "He quitado tu estado AFK. Estuviste AFK: **{}**",
                        elapsed_text(entry.since)
                    ))
                    .thumbnail(message.author.face());
            if let Ok(sent) = message
                .channel_id
                .send_message(ctx, serenity::CreateMessage::new().embed(embed))
                .await
            {
                let http = ctx.http.clone();
                let channel = sent.channel_id;
                let msg_id = sent.id;
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(12)).await;
                    let _ = channel.delete_message(&http, msg_id).await;
                });
            }
        }
    }

    for user in &message.mentions {
        let entry = { data.afk.lock().unwrap().get(&user.id.get()).cloned() };
        if let Some(entry) = entry {
            let embed = responses::embed_colored("😴 Usuario AFK", responses::colors::WARNING)
                .description(format!(
                    "**{}** está AFK\nMotivo: **{}**\nTiempo: {}",
                    user.display_name(),
                    entry.reason,
                    elapsed_text(entry.since)
                ))
                .thumbnail(user.face());
            if let Ok(sent) = message
                .channel_id
                .send_message(ctx, serenity::CreateMessage::new().embed(embed))
                .await
            {
                let http = ctx.http.clone();
                let channel = sent.channel_id;
                let msg_id = sent.id;
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(15)).await;
                    let _ = channel.delete_message(&http, msg_id).await;
                });
            }
        }
    }

    handle_report_reply(ctx, data, message).await?;
    // Dyno and ticket tracking.
    handle_staff_message(ctx, data, message).await?;
    Ok(())
}

async fn handle_report_reply(
    ctx: &serenity::Context,
    data: &Data,
    message: &serenity::Message,
) -> Result<()> {
    let Some(attachment) = message.attachments.first() else {
        return Ok(());
    };
    let Some(reference) = &message.message_reference else {
        return Ok(());
    };
    let Some(reminder_id) = reference.message_id else {
        return Ok(());
    };
    let support_channel = staff_repo::config_i64(&data.pool, "support_channel").await?;
    if support_channel != Some(message.channel_id.get() as i64) {
        return Ok(());
    }
    let reminder = {
        data.pending_reminders
            .lock()
            .unwrap()
            .get(&reminder_id.get())
            .cloned()
    };
    let Some(reminder) = reminder else {
        return Ok(());
    };
    if reminder.user_id != message.author.id.get() {
        return Ok(());
    }

    let embed = responses::embed_colored("✅ Imagen Recibida y Procesada", 0x00FF00)
        .description(format!(
            "**Comando:** `?{}`\n**Canal:** {}\n**Usuario afectado:** {}\n\n**Siguiente paso:** completa la información adicional con el botón.",
            reminder.command,
            reminder.channel_name,
            reminder.target_user.as_deref().unwrap_or("N/A")
        ))
        .image(attachment.url.clone())
        .footer(serenity::CreateEmbedFooter::new(format!(
            "Command ID: {}",
            reminder.command_id
        )));
    let button = serenity::CreateActionRow::Buttons(vec![serenity::CreateButton::new(format!(
        "report:complete:{}",
        reminder.command_id
    ))
    .label("Completar Reporte")
    .emoji(serenity::ReactionType::Unicode("📝".into()))
    .style(serenity::ButtonStyle::Success)]);
    let _ = message
        .channel_id
        .send_message(
            ctx,
            serenity::CreateMessage::new()
                .embed(embed)
                .components(vec![button]),
        )
        .await;

    data.report_drafts.lock().unwrap().insert(
        reminder.command_id,
        ReportDraft {
            user_id: message.author.id.get(),
            command_id: reminder.command_id,
            command: reminder.command.clone(),
            target_user: reminder.target_user.clone(),
            reason: reminder.reason.clone(),
            evidence_url: attachment.url.clone(),
            channel_name: reminder.channel_name.clone(),
            support_channel_id: message.channel_id.get(),
            guild_id: message.guild_id.map(|g| g.get()),
            original_msg_id: reminder.original_msg_id,
        },
    );
    data.pending_reminders
        .lock()
        .unwrap()
        .remove(&reminder_id.get());
    let _ = message.delete(ctx).await;
    Ok(())
}

async fn handle_staff_message(
    ctx: &serenity::Context,
    data: &Data,
    message: &serenity::Message,
) -> Result<()> {
    let roles: Vec<u64> = message
        .member
        .as_ref()
        .map(|m| m.roles.iter().map(|r| r.get()).collect())
        .unwrap_or_default();
    let is_staff = staff_repo::is_staff(&data.pool, &roles).await?;
    if !is_staff {
        return Ok(());
    }

    let moderation_channel = staff_repo::config_i64(&data.pool, "moderation_channel").await?;
    if moderation_channel == Some(message.channel_id.get() as i64) {
        let dyno_prefix = staff_repo::get_config_json(&data.pool, "dyno_prefix")
            .await?
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "?".into());
        if message.content.starts_with(&dyno_prefix) {
            handle_dyno(ctx, data, message, &dyno_prefix).await?;
            return Ok(());
        }
    }

    let Some(guild_id) = message.guild_id else {
        return Ok(());
    };
    let (channel_id, channel_name, category_id, category_name) = {
        let Some(guild) = ctx.cache.guild(guild_id) else {
            return Ok(());
        };
        let Some(channel) = guild.channels.get(&message.channel_id) else {
            return Ok(());
        };
        let Some(category) = channel.parent_id else {
            return Ok(());
        };
        (
            channel.id,
            channel.name.clone(),
            category,
            guild.channels.get(&category).map(|c| c.name.clone()),
        )
    };
    let categories = staff_repo::config_i64_list(&data.pool, "ticket_categories").await?;
    if !categories.contains(&(category_id.get() as i64)) {
        return Ok(());
    }

    staff_repo::create_ticket(
        &data.pool,
        channel_id.get() as i64,
        channel_id.get() as i64,
        &channel_name,
        0,
        "Unknown",
        category_name.as_deref(),
    )
    .await?;
    if let Some(info) = staff_repo::ticket_info(&data.pool, channel_id.get() as i64).await? {
        if info.responder_id.is_none() {
            staff_repo::update_ticket_responder(
                &data.pool,
                channel_id.get() as i64,
                message.author.id.get() as i64,
                message.author.name.as_str(),
            )
            .await?;
            staff_repo::log_ticket_activity(
                &data.pool,
                channel_id.get() as i64,
                message.author.id.get() as i64,
                message.author.name.as_str(),
                "first_response",
                &format!("Primer staff en atender el ticket **{channel_name}**"),
            )
            .await?;
        }
    }
    staff_repo::add_ticket_participant(
        &data.pool,
        channel_id.get() as i64,
        message.author.id.get() as i64,
        message.author.name.as_str(),
    )
    .await?;
    Ok(())
}

async fn handle_dyno(
    ctx: &serenity::Context,
    data: &Data,
    message: &serenity::Message,
    prefix: &str,
) -> Result<()> {
    let content = message.content.strip_prefix(prefix).unwrap_or("").trim();
    let mut parts = content.split_whitespace();
    let Some(command) = parts.next() else {
        return Ok(());
    };
    let command = command.to_lowercase();
    let moderation = [
        "ban", "kick", "mute", "unmute", "warn", "softban", "tempban", "tempmute", "timeout",
        "slowmode", "purge", "clear", "lock", "unlock",
    ];
    if !moderation.contains(&command.as_str()) {
        return Ok(());
    }

    let mention_re = Regex::new(r"<@!?(\d+)>").expect("regex");
    let target_id = mention_re
        .captures(&message.content)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .or_else(|| parts.next().map(str::to_string));
    let target_name = if let Some(id) = target_id.as_deref().and_then(|s| s.parse::<u64>().ok()) {
        ctx.http
            .get_user(serenity::UserId::new(id))
            .await
            .ok()
            .map(|u| u.name)
    } else {
        target_id.clone()
    };
    let raw_reason = parts.collect::<Vec<_>>().join(" ");
    let reason = mention_re.replace_all(&raw_reason, "").trim().to_string();
    let target_display = target_name.map(|name| {
        if let Some(id) = target_id.as_deref() {
            format!("{name} (ID: {id})")
        } else {
            name
        }
    });

    let channel_name = message
        .guild_id
        .and_then(|g| ctx.cache.guild(g))
        .and_then(|g| g.channels.get(&message.channel_id).map(|c| c.name.clone()))
        .unwrap_or_else(|| "desconocido".into());
    let command_id = staff_repo::log_dyno_command(
        &data.pool,
        message.author.id.get() as i64,
        message.author.name.as_str(),
        &command,
        message.channel_id.get() as i64,
        &channel_name,
        Some(message.id.get() as i64),
        target_display.as_deref(),
        if reason.is_empty() {
            None
        } else {
            Some(&reason)
        },
    )
    .await?;

    if command == "warn" {
        let _ = message
            .channel_id
            .send_message(
                ctx,
                serenity::CreateMessage::new().content(format!(
                    "💡 {} Recuerda revisar si este usuario tiene **4 warns** o está cerca del **ban automático**.\nSi es así, usa `/adwarn` o `w.adwarn @usuario razón`.",
                    message.author.mention()
                )),
            )
            .await;
    }

    let support_channel = staff_repo::config_i64(&data.pool, "support_channel").await?;
    let Some(support_channel) = support_channel else {
        return Ok(());
    };
    let support = serenity::ChannelId::new(support_channel as u64);
    let embed = responses::embed_colored("📸 Recordatorio de Reporte", 0x00D9FF)
        .description(format!(
            "**Comando:** `?{command}`\n**Usuario afectado:** {}\n\n⚠️ **RESPONDE** a este mensaje adjuntando una imagen como evidencia.",
            target_display.as_deref().unwrap_or("N/A")
        ))
        .footer(serenity::CreateEmbedFooter::new(format!("ID: {command_id}")));
    if let Ok(reminder) = support
        .send_message(
            ctx,
            serenity::CreateMessage::new()
                .content(format!(
                    "📸 {} - Recordatorio de Reporte",
                    message.author.mention()
                ))
                .embed(embed),
        )
        .await
    {
        data.pending_reminders.lock().unwrap().insert(
            reminder.id.get(),
            PendingReminder {
                user_id: message.author.id.get(),
                command_id,
                command: command.clone(),
                target_user: target_display,
                reason: if reason.is_empty() {
                    None
                } else {
                    Some(reason)
                },
                channel_id: support.get(),
                original_msg_id: Some(message.id.get()),
                guild_id: message.guild_id.map(|g| g.get()),
                original_channel_id: Some(message.channel_id.get()),
                channel_name: channel_name.clone(),
                created_at: chrono::Utc::now(),
            },
        );
    }
    Ok(())
}

async fn handle_component(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ComponentInteraction,
) -> Result<()> {
    let custom_id = interaction.data.custom_id.as_str();
    if crate::discord::honeypot::handle_honeypot_component(ctx, data, interaction, custom_id)
        .await?
    {
        return Ok(());
    }
    if let Some(requester) = custom_id.strip_prefix("help:category:") {
        let category = match &interaction.data.kind {
            serenity::ComponentInteractionDataKind::StringSelect { values } => {
                values.first().map(String::as_str).unwrap_or("inicio")
            }
            _ => "inicio",
        };
        update_help_component(ctx, data, interaction, requester, category, 0).await?;
        return Ok(());
    }
    if let Some(rest) = custom_id.strip_prefix("help:page:") {
        let mut fields = rest.split(':');
        let action = fields.next().unwrap_or_default();
        let category = fields.next().unwrap_or("interacciones");
        let current = fields
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let requester = fields.next().unwrap_or("0");
        let page_count = help::help_page_count(category);
        let page = match action {
            "prev" => current.saturating_sub(1),
            "next" => (current + 1).min(page_count.saturating_sub(1)),
            _ => current.min(page_count.saturating_sub(1)),
        };
        update_help_component(ctx, data, interaction, requester, category, page).await?;
        return Ok(());
    }

    if let Some(command_id) = custom_id.strip_prefix("report:complete:") {
        let command_id: i32 = command_id.parse().unwrap_or(0);
        let draft = data.report_drafts.lock().unwrap().get(&command_id).cloned();
        let Some(draft) = draft else {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("Este reporte ya fue completado o expiró.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        };
        if interaction.user.id.get() != draft.user_id {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("Solo el staff que respondió puede completar el reporte.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let modal =
            serenity::CreateModal::new(format!("report:modal:{command_id}"), "Completar Reporte")
                .components(vec![serenity::CreateActionRow::InputText(
                    serenity::CreateInputText::new(
                        serenity::InputTextStyle::Paragraph,
                        "Información Adicional",
                        "additional_info",
                    )
                    .placeholder("Describe detalles importantes (requerido)")
                    .max_length(500)
                    .required(true),
                )]);
        let _ = interaction
            .create_response(&ctx.http, serenity::CreateInteractionResponse::Modal(modal))
            .await;
        return Ok(());
    }

    if let Some(rest) = custom_id.strip_prefix("staffreports:") {
        let mut fields = rest.split(':');
        let target_id = fields
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let dias = fields
            .next()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(30);
        let page = fields
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let requester = fields
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        if interaction.user.id.get() != requester {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("Solo quien invocó el comando puede cambiar de página.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let (embed, total) = staff_commands::reports_embed(
            &data.pool,
            target_id,
            &format!("<@{target_id}>"),
            dias,
            page,
        )
        .await?;
        let components =
            staff_commands::reports_components(page, total, target_id, dias, requester);
        let _ = interaction
            .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
            .await;
        let _ = ctx
            .http
            .edit_message(
                interaction.channel_id,
                interaction.message.id,
                &serenity::EditMessage::new()
                    .embed(embed)
                    .components(components),
                Vec::new(),
            )
            .await;
        return Ok(());
    }

    if let Some(rest) = custom_id.strip_prefix("blocklist:") {
        let mut fields = rest.split(':');
        let page = fields
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let owner = fields
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        if interaction.user.id.get() != owner {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("Solo el propietario de la lista puede cambiar de página.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let Some(guild_id) = interaction.guild_id else {
            return Ok(());
        };
        let blocks = rel::list_blocks(&data.pool, guild_id.get() as i64, owner as i64).await?;
        let embed = interactions::blocklist_embed(data, guild_id, owner, page).await?;
        let components = interactions::blocklist_components(page, blocks.len(), owner);
        let _ = interaction
            .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
            .await;
        let _ = ctx
            .http
            .edit_message(
                interaction.channel_id,
                interaction.message.id,
                &serenity::EditMessage::new()
                    .embed(embed)
                    .components(components),
                Vec::new(),
            )
            .await;
        return Ok(());
    }

    let mut parts = custom_id.split(':');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some("avatar"), Some(mode), Some(user_id), Some(requester_id)) => {
            if interaction.user.id.get().to_string() != requester_id {
                let _ = interaction
                    .create_response(
                        &ctx.http,
                        serenity::CreateInteractionResponse::Message(
                            serenity::CreateInteractionResponseMessage::new()
                                .content("Solo quien invocó el comando puede cambiar el avatar.")
                                .ephemeral(true),
                        ),
                    )
                    .await;
                return Ok(());
            }
            let user_id: u64 = user_id.parse().unwrap_or(0);
            let Some(guild_id) = interaction.guild_id else {
                return Ok(());
            };
            let member = guild_id.member(ctx, serenity::UserId::new(user_id)).await?;
            let show_server = mode == "server";
            let embed = basic::avatar_embed(&member, show_server, ctx.cache.as_ref());
            let components =
                basic::avatar_components(user_id, interaction.user.id.get(), show_server);
            let _ = interaction
                .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
                .await;
            let _ = ctx
                .http
                .edit_message(
                    interaction.channel_id,
                    interaction.message.id,
                    &serenity::EditMessage::new()
                        .embed(embed)
                        .components(components),
                    Vec::new(),
                )
                .await;
        }
        (Some("banner"), Some(mode), Some(user_id), Some(requester_id)) => {
            if interaction.user.id.get().to_string() != requester_id {
                let _ = interaction
                    .create_response(
                        &ctx.http,
                        serenity::CreateInteractionResponse::Message(
                            serenity::CreateInteractionResponseMessage::new()
                                .content("Solo quien invocó el comando puede cambiar el banner.")
                                .ephemeral(true),
                        ),
                    )
                    .await;
                return Ok(());
            }
            let user_id: u64 = user_id.parse().unwrap_or(0);
            let Some(guild_id) = interaction.guild_id else {
                return Ok(());
            };
            let member = guild_id.member(ctx, serenity::UserId::new(user_id)).await?;
            let user = ctx.http.get_user(serenity::UserId::new(user_id)).await?;
            let show_server = mode == "server";
            let embed = basic::banner_embed(&member, &user, show_server);
            let components = basic::banner_components(
                user_id,
                interaction.user.id.get(),
                show_server,
                member.banner_url().is_some(),
                user.banner_url().is_some(),
            );
            let _ = interaction
                .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
                .await;
            let _ = ctx
                .http
                .edit_message(
                    interaction.channel_id,
                    interaction.message.id,
                    &serenity::EditMessage::new()
                        .embed(embed)
                        .components(components),
                    Vec::new(),
                )
                .await;
        }
        (Some("hug"), Some(action), Some(sender), Some(target)) => {
            handle_affection(ctx, data, interaction, "hug", action, sender, target).await?;
        }
        (Some("kiss"), Some(action), Some(sender), Some(target)) => {
            handle_affection(ctx, data, interaction, "kiss", action, sender, target).await?;
        }
        (Some("channelcfg"), Some(action), Some(channel_id), Some(requester_id)) => {
            if interaction.user.id.get().to_string() != requester_id {
                let _ = interaction
                    .create_response(
                        &ctx.http,
                        serenity::CreateInteractionResponse::Message(
                            serenity::CreateInteractionResponseMessage::new()
                                .content("Solo quien invocó el comando puede modificar la configuración.")
                                .ephemeral(true),
                        ),
                    )
                    .await;
                return Ok(());
            }
            let channel_id: i64 = channel_id.parse().unwrap_or(0);
            match action {
                "enable" | "disable" => {
                    ChannelConfigRepository::set_enabled(
                        &data.pool,
                        channel_id,
                        action == "enable",
                    )
                    .await?;
                    let name = interaction
                        .guild_id
                        .and_then(|g| ctx.cache.guild(g))
                        .and_then(|g| {
                            g.channels
                                .get(&serenity::ChannelId::new(channel_id as u64))
                                .map(|c| c.name.clone())
                        })
                        .unwrap_or_else(|| "canal".into());
                    let embed = channel_config::config_embed(data, channel_id, &name).await?;
                    let edit = serenity::EditMessage::new().embed(embed);
                    let _ = interaction
                        .create_response(
                            &ctx.http,
                            serenity::CreateInteractionResponse::Acknowledge,
                        )
                        .await;
                    let _ = ctx
                        .http
                        .edit_message(
                            interaction.channel_id,
                            interaction.message.id,
                            &edit,
                            Vec::new(),
                        )
                        .await;
                }
                "limits" => {
                    let modal = serenity::CreateModal::new(
                        format!("channelcfg:limits:{channel_id}:{requester_id}"),
                        "Límites de uso",
                    )
                    .components(vec![
                        serenity::CreateActionRow::InputText(
                            serenity::CreateInputText::new(
                                serenity::InputTextStyle::Short,
                                "Interacción (ej: 10,30)",
                                "interaction_limit",
                            )
                            .required(false),
                        ),
                        serenity::CreateActionRow::InputText(
                            serenity::CreateInputText::new(
                                serenity::InputTextStyle::Short,
                                "Diversión (ej: 15,60)",
                                "fun_limit",
                            )
                            .required(false),
                        ),
                    ]);
                    let _ = interaction
                        .create_response(
                            &ctx.http,
                            serenity::CreateInteractionResponse::Modal(modal),
                        )
                        .await;
                }
                "specific" => {
                    let modal = serenity::CreateModal::new(
                        format!("channelcfg:specific:{channel_id}:{requester_id}"),
                        "Comandos específicos",
                    )
                    .components(vec![serenity::CreateActionRow::InputText(
                        serenity::CreateInputText::new(
                            serenity::InputTextStyle::Paragraph,
                            "Comandos a deshabilitar (separados por comas)",
                            "disabled_commands",
                        )
                        .required(false),
                    )]);
                    let _ = interaction
                        .create_response(
                            &ctx.http,
                            serenity::CreateInteractionResponse::Modal(modal),
                        )
                        .await;
                }
                _ => {}
            }
        }
        (Some("staff"), Some("clearstats"), Some(action), Some(user)) => {
            let requester = custom_id.split(':').nth(4).unwrap_or("0");
            if interaction.user.id.get().to_string() != requester {
                let _ = interaction
                    .create_response(
                        &ctx.http,
                        serenity::CreateInteractionResponse::Message(
                            serenity::CreateInteractionResponseMessage::new()
                                .content("Solo quien invocó el comando puede confirmar.")
                                .ephemeral(true),
                        ),
                    )
                    .await;
                return Ok(());
            }
            let user_id: i64 = user.parse().unwrap_or(0);
            if action == "confirm" {
                staff_repo::clear_stats(&data.pool, user_id).await?;
                let embed = responses::success_embed(
                    "Estadísticas limpiadas",
                    format!("Se eliminaron las estadísticas de <@{user_id}>."),
                );
                let _ = ctx
                    .http
                    .edit_message(
                        interaction.channel_id,
                        interaction.message.id,
                        &serenity::EditMessage::new().embed(embed).components(vec![]),
                        Vec::new(),
                    )
                    .await;
            } else {
                let _ = ctx
                    .http
                    .delete_message(interaction.channel_id, interaction.message.id, None)
                    .await;
            }
            let _ = interaction
                .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
                .await;
        }
        _ => {}
    }
    Ok(())
}

async fn update_help_component(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ComponentInteraction,
    requester_id: &str,
    category: &str,
    page: usize,
) -> Result<()> {
    if interaction.user.id.get().to_string() != requester_id {
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("Solo quien invocó el comando puede cambiar la ayuda.")
                        .ephemeral(true),
                ),
            )
            .await;
        return Ok(());
    }
    let roles = staff_repo::config_i64_list(&data.pool, "staff_roles").await?;
    let staff = interaction
        .member
        .as_ref()
        .map(|m| m.roles.iter().any(|r| roles.contains(&(r.get() as i64))))
        .unwrap_or(false);
    let admin = if let (Some(guild_id), Some(member)) =
        (interaction.guild_id, interaction.member.as_ref())
    {
        ctx.cache
            .guild(guild_id)
            .and_then(|guild| {
                guild
                    .channels
                    .get(&interaction.channel_id)
                    .map(|channel| guild.user_permissions_in(channel, member).administrator())
            })
            .unwrap_or(false)
    } else {
        false
    };
    if matches!(category, "moderacion" | "config" | "honeypot") && !admin {
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("❌ Solo los administradores pueden ver esta sección.")
                        .ephemeral(true),
                ),
            )
            .await;
        return Ok(());
    }
    if category == "staff" && !staff && !admin {
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("❌ Solo el staff puede ver esta sección.")
                        .ephemeral(true),
                ),
            )
            .await;
        return Ok(());
    }

    let page_count = help::help_page_count(category);
    let page = page.min(page_count.saturating_sub(1));
    let (command_count, latency) = interaction
        .message
        .embeds
        .first()
        .and_then(help::stats_from_embed)
        .unwrap_or_else(|| (crate::discord::commands::command_tree().len(), 0));
    let embed = help::help_embed_page(category, command_count, latency, staff || admin, page);
    let components = help::help_components(category, page, interaction.user.id.get(), admin, staff);
    let _ = interaction
        .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
        .await;
    let _ = ctx
        .http
        .edit_message(
            interaction.channel_id,
            interaction.message.id,
            &serenity::EditMessage::new()
                .embed(embed)
                .components(components),
            Vec::new(),
        )
        .await;
    Ok(())
}

async fn handle_affection(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ComponentInteraction,
    kind: &str,
    action: &str,
    sender: &str,
    target: &str,
) -> Result<()> {
    let target_id: u64 = target.parse().unwrap_or(0);
    let sender_id: u64 = sender.parse().unwrap_or(0);
    if interaction.user.id.get() != target_id {
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("❌ Solo la persona mencionada puede responder.")
                        .ephemeral(true),
                ),
            )
            .await;
        return Ok(());
    }
    let _ = interaction
        .create_response(&ctx.http, serenity::CreateInteractionResponse::Acknowledge)
        .await;

    if let Some(guild_id) = interaction.guild_id {
        if rel::is_blocked_either(
            &data.pool,
            guild_id.get() as i64,
            sender_id as i64,
            target_id as i64,
        )
        .await?
        {
            let _ = ctx
                .http
                .edit_message(
                    interaction.channel_id,
                    interaction.message.id,
                    &serenity::EditMessage::new()
                        .embed(responses::error_embed(
                            "Interacciones bloqueadas",
                            "La interacción ya no está permitida.",
                        ))
                        .components(vec![]),
                    Vec::new(),
                )
                .await;
            return Ok(());
        }
    }

    let accepted = action == "accept";
    let embed = if kind == "hug" {
        if accepted {
            let stats =
                rel::update_hug_stats(&data.pool, sender_id as i64, target_id as i64).await?;
            let gif = data.gifs.get("hug").await?;
            responses::embed_colored("🤗 ¡Abrazo Aceptado!", responses::colors::LOVE)
                .description(format!(
                    "**<@{}>** acepta el abrazo de **<@{}>**! 🤗💕\n\n🤗 **Total de abrazos:** {}",
                    target_id, sender_id, stats.total_hugs
                ))
                .image(gif)
        } else {
            let gif = data.gifs.get("slap").await?;
            responses::embed_colored("❌ Abrazo Rechazado", responses::colors::DANGER)
                .description(format!(
                    "**<@{}>** rechaza el abrazo de **<@{}>**! 💢",
                    target_id, sender_id
                ))
                .image(gif)
        }
    } else if accepted {
        let today = rel::bogota_date();
        let stats = rel::update_kiss_stats(
            &data.pool,
            sender_id as i64,
            target_id as i64,
            today,
            Some(interaction.channel_id.get() as i64),
        )
        .await?;
        let state = rel::sync_unlock(
            &data.pool,
            sender_id as i64,
            target_id as i64,
            stats.current_streak,
            &rel::bogota_today(),
        )
        .await?;
        let gif = data.gifs.get("kiss").await?;
        let mut description = format!(
            "**<@{}>** acepta el beso de **<@{}>**! 💕\n\n💋 **Total de besos:** {}\n🔥 **Racha actual:** {} días",
            target_id, sender_id, stats.total_kisses, stats.current_streak
        );
        if state.is_married() {
            description.push_str(&format!(
                "\n\n💍 **Casados** desde `{}` 💕",
                state.married_at.unwrap_or_default()
            ));
        } else if state.unlocked {
            description.push_str("\n\n🎉 **¡Felicidades!** Han desbloqueado el casamiento. Usen `/casamiento` para formalizar.");
        } else {
            description.push_str(&format!(
                "\n\n⏳ Faltan **{}** días de racha.",
                (rel::UNLOCK_STREAK - stats.current_streak).max(0)
            ));
        }
        responses::embed_colored("💋 ¡Beso Aceptado!", responses::colors::LOVE)
            .description(description)
            .image(gif)
    } else {
        let gif = data.gifs.get("slap").await?;
        responses::embed_colored("❌ Beso Rechazado", responses::colors::DANGER)
            .description(format!(
                "**<@{}>** rechaza el beso de **<@{}>** con una cachetada! 💢",
                target_id, sender_id
            ))
            .image(gif)
    };

    let _ = ctx
        .http
        .edit_message(
            interaction.channel_id,
            interaction.message.id,
            &serenity::EditMessage::new().embed(embed).components(vec![]),
            Vec::new(),
        )
        .await;
    Ok(())
}

async fn handle_modal(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ModalInteraction,
) -> Result<()> {
    let custom_id = interaction.data.custom_id.clone();
    if crate::discord::honeypot::handle_honeypot_modal(ctx, data, interaction, &custom_id).await? {
        return Ok(());
    }
    if let Some(command_id) = custom_id.strip_prefix("report:modal:") {
        let command_id: i32 = command_id.parse().unwrap_or(0);
        let draft = data.report_drafts.lock().unwrap().get(&command_id).cloned();
        let Some(draft) = draft else {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("Este reporte ya fue completado o expiró.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        };
        if interaction.user.id.get() != draft.user_id {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("Solo el staff que respondió puede completar el reporte.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let additional = interaction
            .data
            .components
            .iter()
            .flat_map(|row| row.components.iter())
            .find_map(|component| match component {
                serenity::ActionRowComponent::InputText(input)
                    if input.custom_id == "additional_info" =>
                {
                    input.value.clone()
                }
                _ => None,
            })
            .unwrap_or_default();
        if additional.trim().is_empty() {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("La información adicional es obligatoria.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let embed = responses::embed_colored("📝 Reporte de Acción de Moderación", 0x00D9FF)
            .description(format!(
                "Reporte completado por {}",
                interaction.user.mention()
            ))
            .field(
                "👮 Staff",
                format!(
                    "{}\n`ID: {}`",
                    interaction.user.mention(),
                    interaction.user.id
                ),
                true,
            )
            .field("🔧 Comando", format!("`?{}`", draft.command), true)
            .field("📍 Canal", draft.channel_name.clone(), true)
            .field(
                "👤 Usuario Reportado",
                draft.target_user.clone().unwrap_or_else(|| "N/A".into()),
                false,
            )
            .field(
                "📝 Razón Original",
                draft.reason.clone().unwrap_or_else(|| "N/A".into()),
                false,
            )
            .field("📋 Información Adicional", additional, false)
            .image(draft.evidence_url.clone())
            .footer(serenity::CreateEmbedFooter::new(format!(
                "Command ID: {command_id}"
            )));
        let support = serenity::ChannelId::new(draft.support_channel_id);
        let message = match support
            .send_message(ctx, serenity::CreateMessage::new().embed(embed))
            .await
        {
            Ok(message) => message,
            Err(error) => {
                tracing::error!(error = %error, "failed to send completed report");
                let _ = interaction
                    .create_response(
                        &ctx.http,
                        serenity::CreateInteractionResponse::Message(
                            serenity::CreateInteractionResponseMessage::new()
                                .content("No se pudo enviar el reporte. Inténtalo de nuevo.")
                                .ephemeral(true),
                        ),
                    )
                    .await;
                return Ok(());
            }
        };
        if let Err(error) = staff_repo::create_report(
            &data.pool,
            interaction.user.id.get() as i64,
            interaction.user.name.as_str(),
            command_id,
            "moderation",
            draft.target_user.as_deref(),
            draft.reason.as_deref().unwrap_or("N/A"),
            Some(draft.evidence_url.as_str()),
            Some(message.id.get() as i64),
            Some(support.get() as i64),
        )
        .await
        {
            tracing::error!(error = %error, "failed to persist completed report");
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("No se pudo guardar el reporte. Inténtalo de nuevo.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        if let Some(logs_channel) = staff_repo::config_i64(&data.pool, "logs_channel")
            .await
            .unwrap_or(None)
        {
            let log_embed = responses::success_embed(
                "Reporte de Moderación Completado",
                format!(
                    "Reporte completado por {}\n**Comando:** `?{}`\n**Command ID:** `{command_id}`",
                    interaction.user.mention(),
                    draft.command
                ),
            );
            let _ = serenity::ChannelId::new(logs_channel as u64)
                .send_message(ctx, serenity::CreateMessage::new().embed(log_embed))
                .await;
        }
        data.report_drafts.lock().unwrap().remove(&command_id);
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("✅ Reporte enviado exitosamente.")
                        .ephemeral(true),
                ),
            )
            .await;
        return Ok(());
    }

    if let Some(ids) = custom_id.strip_prefix("channelcfg:limits:") {
        let mut parts = ids.split(':');
        let channel_id: i64 = parts.next().and_then(|id| id.parse().ok()).unwrap_or(0);
        let requester_id: u64 = parts.next().and_then(|id| id.parse().ok()).unwrap_or(0);
        if interaction.user.id.get() != requester_id {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content(
                                "Solo quien invocó el comando puede modificar la configuración.",
                            )
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let mut limits = serde_json::Map::new();
        for row in &interaction.data.components {
            for component in row.components.iter() {
                if let serenity::ActionRowComponent::InputText(input) = component {
                    if let Some(value) = input.value.as_deref() {
                        let key = match input.custom_id.as_str() {
                            "interaction_limit" => Some("interaction"),
                            "fun_limit" => Some("fun"),
                            _ => None,
                        };
                        if let Some(key) = key {
                            let parts: Vec<i64> = value
                                .split(',')
                                .filter_map(|p| p.trim().parse().ok())
                                .collect();
                            if parts.len() == 2 {
                                limits.insert(
                                    key.into(),
                                    serde_json::json!({
                                        "max_uses": parts[0],
                                        "time_window": parts[1]
                                    }),
                                );
                            }
                        }
                    }
                }
            }
        }
        ChannelConfigRepository::set_limits(
            &data.pool,
            channel_id,
            &serde_json::Value::Object(limits),
        )
        .await?;
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("✅ Límites configurados.")
                        .ephemeral(true),
                ),
            )
            .await;
    } else if let Some(ids) = custom_id.strip_prefix("channelcfg:specific:") {
        let mut parts = ids.split(':');
        let channel_id: i64 = parts.next().and_then(|id| id.parse().ok()).unwrap_or(0);
        let requester_id: u64 = parts.next().and_then(|id| id.parse().ok()).unwrap_or(0);
        if interaction.user.id.get() != requester_id {
            let _ = interaction
                .create_response(
                    &ctx.http,
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content(
                                "Solo quien invocó el comando puede modificar la configuración.",
                            )
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(());
        }
        let mut disabled = Vec::new();
        for row in &interaction.data.components {
            for component in row.components.iter() {
                if let serenity::ActionRowComponent::InputText(input) = component {
                    if let Some(value) = input.value.as_deref() {
                        disabled = value
                            .split(',')
                            .map(|s| s.trim().to_lowercase())
                            .filter(|s| !s.is_empty())
                            .collect();
                    }
                }
            }
        }
        ChannelConfigRepository::set_disabled_commands(&data.pool, channel_id, &disabled).await?;
        let _ = interaction
            .create_response(
                &ctx.http,
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("✅ Comandos específicos configurados.")
                        .ephemeral(true),
                ),
            )
            .await;
    }
    Ok(())
}

/// Background loop for kiss reminders.
pub async fn kiss_reminder_loop(data: Data) {
    loop {
        let now = chrono::Utc::now();
        let next = {
            let today = now.date_naive();
            let target = today.and_hms_opt(1, 0, 0).unwrap();
            let target = if target <= now.naive_utc() {
                target + chrono::Duration::days(1)
            } else {
                target
            };
            let wait = (target - now.naive_utc()).num_seconds().max(60);
            Duration::from_secs(wait as u64)
        };
        tokio::time::sleep(next).await;
        let pairs = match rel::all_married_pairs(&data.pool).await {
            Ok(pairs) => pairs,
            Err(_) => continue,
        };
        let today = rel::bogota_today();
        for (a, b) in pairs {
            let stats = match rel::kiss_stats(&data.pool, a, b).await {
                Ok(stats) => stats,
                Err(_) => continue,
            };
            if stats
                .last_kiss_date
                .map(|d| d.format("%Y-%m-%d").to_string())
                == Some(today.clone())
            {
                continue;
            }
            let message = "💋 **¡Recuerden besarse hoy!** No dejen que la racha se pierda.";
            let mut sent = false;
            for user_id in [a, b] {
                let user = serenity::UserId::new(user_id as u64);
                if let Ok(channel) = user.create_dm_channel(&*data.discord_http).await {
                    if channel
                        .send_message(
                            &*data.discord_http,
                            serenity::CreateMessage::new().content(message),
                        )
                        .await
                        .is_ok()
                    {
                        sent = true;
                        break;
                    }
                }
            }
            if !sent {
                if let Some(channel_id) = stats.last_channel_id {
                    let channel = serenity::ChannelId::new(channel_id as u64);
                    let _ = channel
                        .send_message(
                            &*data.discord_http,
                            serenity::CreateMessage::new()
                                .content(format!("<@{a}> <@{b}> {message}")),
                        )
                        .await;
                }
            }
        }
    }
}
