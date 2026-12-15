use poise::serenity_prelude::{self as serenity, Mentionable};
use serde_json::json;

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::staff as repo;

async fn roles_of(ctx: crate::discord::Context<'_>) -> Vec<u64> {
    ctx.author_member()
        .await
        .map(|m| m.roles.iter().map(|r| r.get()).collect())
        .unwrap_or_default()
}

async fn require_staff(ctx: crate::discord::Context<'_>) -> Result<bool> {
    let roles = roles_of(ctx).await;
    if repo::is_staff(&ctx.data().pool, &roles).await? {
        Ok(true)
    } else {
        responses::reply_embed(
            ctx,
            responses::error_embed(
                "Sin permisos",
                "Solo los miembros del staff pueden usar este comando.",
            ),
        )
        .await?;
        Ok(false)
    }
}

/// Comandos de gestión del staff
#[poise::command(
    slash_command,
    prefix_command,
    subcommands(
        "metrics",
        "leaderboard",
        "pending",
        "reports",
        "summary",
        "clear_stats",
        "config_roles",
        "config_channel",
        "config_coordinadores",
        "config_logs",
        "config_moderation",
        "config_tickets"
    ),
    category = "Staff",
    description_localized("es-ES", "Comandos de gestión del staff")
)]
pub async fn staff(ctx: crate::discord::Context<'_>) -> Result<()> {
    let roles = roles_of(ctx).await;
    let is_staff = repo::is_staff(&ctx.data().pool, &roles).await?;
    if !is_staff {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Sin permisos",
                "Solo los miembros del staff pueden usar estos comandos.",
            ),
        )
        .await;
    }
    let embed = responses::embed_colored("🛡️ Sistema de Staff", responses::PRIMARY_COLOR)
        .description("Sistema de métricas y estadísticas del staff")
        .field(
            "📊 Comandos Disponibles",
            "`/staff metrics <usuario>` - Métricas de un staff\n\
             `/staff leaderboard <métrica>` - Ranking\n\
             `/staff pending` - Comandos pendientes\n\
             `/staff reports [usuario]` - Historial de reportes\n\
             `/staff summary [días]` - Resumen general",
            false,
        )
        .field(
            "⚙️ Configuración",
            "`/staff config_roles`, `config_channel`, `config_logs`, `config_moderation`, `config_tickets`, `config_coordinadores`",
            false,
        );
    responses::reply_embed(ctx, embed).await
}

/// Ver métricas de un miembro del staff
#[allow(deprecated)]
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 10,
    category = "Staff",
    description_localized("es-ES", "Ver métricas de un miembro del staff")
)]
pub async fn metrics(
    ctx: crate::discord::Context<'_>,
    #[description = "Miembro del staff"] #[description_localized("es-ES", "Miembro del staff")] usuario: serenity::Member,
    #[description = "Días a revisar"] #[description_localized("es-ES", "Días a revisar")] dias: Option<i64>,
) -> Result<()> {
    if !require_staff(ctx).await? {
        return Ok(());
    }
    let dias = dias.unwrap_or(30);
    if !(1..=365).contains(&dias) {
        return responses::reply_ephemeral(ctx, "❌ Los días deben estar entre 1 y 365.").await;
    }
    let target_roles: Vec<u64> = usuario.roles.iter().map(|r| r.get()).collect();
    if !repo::is_staff(&ctx.data().pool, &target_roles).await? {
        return responses::reply_ephemeral(
            ctx,
            "❌ El usuario especificado no es miembro del staff.",
        )
        .await;
    }
    let me = ctx.author().id;
    if usuario.user.id != me
        && !ctx
            .author_member()
            .await
            .map(|m| {
                m.permissions(ctx.cache())
                    .map(|p| p.manage_guild())
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    {
        return responses::reply_ephemeral(
            ctx,
            "❌ Solo puedes ver tus métricas o necesitas Gestionar servidor.",
        )
        .await;
    }

    let metrics =
        repo::detailed_metrics(&ctx.data().pool, usuario.user.id.get() as i64, dias).await?;
    let unreported =
        repo::unreported_commands(&ctx.data().pool, usuario.user.id.get() as i64, 5).await?;
    let total_mod = metrics.total_warns
        + metrics.total_mutes
        + metrics.total_bans
        + metrics.total_kicks
        + metrics.total_timeouts;

    let mut embed = responses::embed_colored(
        format!("📊 Métricas Detalladas de {}", usuario.display_name()),
        responses::PRIMARY_COLOR,
    )
    .description(format!("Estadísticas de los últimos **{dias}** días"))
    .thumbnail(usuario.user.face())
    .field(
        "💬 Actividad General",
        format!(
            "**Mensajes:** {}\n**Comandos:** {}\n**Reportes:** {}\n**Días Activos:** {}/{}",
            metrics.total_messages,
            metrics.total_commands,
            metrics.total_reports,
            metrics.active_days,
            dias
        ),
        true,
    )
    .field(
        "🛡️ Acciones de Moderación",
        format!(
            "**Warns:** {}\n**Mutes:** {}\n**Bans:** {}\n**Kicks:** {}\n**Timeouts:** {}\n**Otros:** {}",
            metrics.total_warns,
            metrics.total_mutes,
            metrics.total_bans,
            metrics.total_kicks,
            metrics.total_timeouts,
            metrics.total_other
        ),
        true,
    )
    .field(
        "🎫 Gestión de Tickets",
        format!(
            "**Atendidos:** {}\n**Participados:** {}",
            metrics.total_tickets_handled, metrics.total_tickets_participated
        ),
        true,
    );
    if !unreported.is_empty() {
        embed = embed.field(
            "⚠️ Comandos Sin Reportar",
            format!(
                "**{}** comandos pendientes\nUsa `/staff pending` para verlos",
                unreported.len()
            ),
            false,
        );
    }
    if total_mod > 0 {
        embed = embed.field("📈 Total Acciones", format!("**{total_mod}**"), true);
    }
    if metrics.active_days > 0 {
        embed = embed.field(
            "📈 Promedios Diarios",
            format!(
                "Mensajes: **{:.1}**\nComandos: **{:.1}**",
                metrics.total_messages as f64 / metrics.active_days as f64,
                metrics.total_commands as f64 / metrics.active_days as f64
            ),
            false,
        );
    }
    responses::reply_embed(ctx, embed).await
}

/// Ver ranking del staff por métrica
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 10,
    required_permissions = "MANAGE_GUILD",
    category = "Staff",
    description_localized("es-ES", "Ver ranking del staff por métrica")
)]
pub async fn leaderboard(
    ctx: crate::discord::Context<'_>,
    #[description = "Métrica: messages_sent, commands_used, tickets_handled, tickets_participated"] #[description_localized("es-ES", "Métrica: messages_sent, commands_used, tickets_handled, tickets_participated")]
    metrica: String,
    #[description = "Días a revisar"] #[description_localized("es-ES", "Días a revisar")] dias: Option<i64>,
) -> Result<()> {
    let dias = dias.unwrap_or(30);
    if !(1..=365).contains(&dias) {
        return responses::reply_ephemeral(ctx, "❌ Los días deben estar entre 1 y 365.").await;
    }
    let rows = repo::leaderboard(&ctx.data().pool, &metrica, dias, 10).await?;
    if rows.is_empty() {
        return responses::reply_ephemeral(
            ctx,
            format!("❌ No hay datos de {metrica} en los últimos {dias} días."),
        )
        .await;
    }
    let medals = ["🥇", "🥈", "🥉"];
    let text = rows
        .iter()
        .enumerate()
        .map(|(i, (name, total))| {
            format!(
                "{} **{name}**: {total}\n",
                medals.get(i).copied().unwrap_or("🏅")
            )
        })
        .collect::<String>();
    let embed = responses::embed_colored(
        format!("🏆 Ranking de Staff - {metrica}"),
        responses::colors::WARNING,
    )
    .description(format!("Top 10 en los últimos **{dias}** días"))
    .field("🏆 Ranking", text, false);
    responses::reply_embed(ctx, embed).await
}

/// Ver comandos pendientes de reporte
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 10,
    category = "Staff",
    description_localized("es-ES", "Ver comandos pendientes de reporte")
)]
pub async fn pending(ctx: crate::discord::Context<'_>) -> Result<()> {
    let rows =
        repo::unreported_commands(&ctx.data().pool, ctx.author().id.get() as i64, 10).await?;
    if rows.is_empty() {
        return responses::reply_embed(
            ctx,
            responses::success_embed("Todo al día", "No tienes comandos pendientes de reporte."),
        )
        .await;
    }
    let mut embed = responses::embed_colored(
        "⏳ Comandos Pendientes de Reporte",
        responses::colors::WARNING,
    )
    .description(format!("Tienes **{}** comandos sin reportar", rows.len()));
    for cmd in rows.iter().take(5) {
        let mut value = format!(
            "**Canal:** {}\n**Fecha:** {:?}",
            cmd.channel_name, cmd.timestamp
        );
        if let Some(target) = &cmd.target_user {
            value.push_str(&format!("\n**Usuario:** {target}"));
        }
        if let Some(reason) = &cmd.reason {
            value.push_str(&format!(
                "\n**Razón:** {}",
                reason.chars().take(50).collect::<String>()
            ));
        }
        embed = embed.field(format!("⚡ ?{}", cmd.command), value, true);
    }
    if rows.len() > 5 {
        embed = embed.field(
            "ℹ️ Información",
            format!("Mostrando 5 de {}", rows.len()),
            false,
        );
    }
    responses::reply_embed(ctx, embed).await
}

pub async fn reports_embed(
    pool: &crate::persistence::pool::DbPool,
    target_id: u64,
    target_label: &str,
    dias: i64,
    page: usize,
) -> Result<(serenity::CreateEmbed, usize)> {
    let rows = repo::staff_reports(pool, target_id as i64, dias).await?;
    if rows.is_empty() {
        return Ok((
            responses::embed_colored("📋 Sin Reportes", responses::colors::INFO).description(
                format!("No se encontraron reportes de {target_label} en los últimos {dias} días."),
            ),
            0,
        ));
    }
    let page_size = 5;
    let page_count = rows.len().div_ceil(page_size).max(1);
    let page = page.min(page_count - 1);
    let start = page * page_size;
    let end = (start + page_size).min(rows.len());
    let mut embed = responses::embed_colored(
        format!("📋 Reportes de {target_label}"),
        responses::colors::INFO,
    )
    .description(format!(
        "Últimos {dias} días · {} reportes · Página {}/{}",
        rows.len(),
        page + 1,
        page_count
    ));
    for report in &rows[start..end] {
        embed = embed.field(
            format!("?{}", report.command),
            format!(
                "**Canal:** {}\n**Usuario:** {}\n**Razón:** {}\n**Fecha:** {:?}",
                report.channel_name,
                report.target_user.clone().unwrap_or_else(|| "N/A".into()),
                report.reason.clone().unwrap_or_else(|| "N/A".into()),
                report.created_at
            ),
            false,
        );
    }
    Ok((embed, rows.len()))
}

pub fn reports_components(
    page: usize,
    total: usize,
    target_id: u64,
    dias: i64,
    requester_id: u64,
) -> Vec<serenity::CreateActionRow> {
    let page_count = total.div_ceil(5).max(1);
    if page_count <= 1 {
        return Vec::new();
    }
    vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(format!(
            "staffreports:{target_id}:{dias}:{}:{requester_id}",
            page.saturating_sub(1)
        ))
        .label("Anterior")
        .emoji(serenity::ReactionType::Unicode("⬅️".into()))
        .style(serenity::ButtonStyle::Secondary)
        .disabled(page == 0),
        serenity::CreateButton::new(format!(
            "staffreports:{target_id}:{dias}:{}:{requester_id}",
            (page + 1).min(page_count - 1)
        ))
        .label("Siguiente")
        .emoji(serenity::ReactionType::Unicode("➡️".into()))
        .style(serenity::ButtonStyle::Secondary)
        .disabled(page + 1 >= page_count),
    ])]
}

/// Ver historial de reportes
#[allow(deprecated)]
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 10,
    category = "Staff",
    description_localized("es-ES", "Ver historial de reportes")
)]
pub async fn reports(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario para ver reportes"] #[description_localized("es-ES", "Usuario para ver reportes")] usuario: Option<
        serenity::Member,
    >,
    #[description = "Días hacia atrás"] #[description_localized("es-ES", "Días hacia atrás")] dias: Option<i64>,
) -> Result<()> {
    if !require_staff(ctx).await? {
        return Ok(());
    }
    let target = match usuario {
        Some(member) => member,
        None => match ctx.author_member().await {
            Some(member) => member.into_owned(),
            None => {
                return responses::reply_ephemeral(
                    ctx,
                    "❌ Este comando debe usarse dentro de un servidor.",
                )
                .await;
            }
        },
    };
    let me = ctx.author().id;
    if target.user.id != me
        && !ctx
            .author_member()
            .await
            .map(|m| {
                m.permissions(ctx.cache())
                    .map(|p| p.manage_guild())
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    {
        return responses::reply_ephemeral(
            ctx,
            "❌ Solo puedes ver tus propios reportes o necesitas Gestionar servidor.",
        )
        .await;
    }
    let dias = dias.unwrap_or(30).clamp(1, 365);
    let (embed, total) = reports_embed(
        &ctx.data().pool,
        target.user.id.get(),
        target.display_name(),
        dias,
        0,
    )
    .await?;
    let components =
        reports_components(0, total, target.user.id.get(), dias, ctx.author().id.get());
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(components)
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

/// Resumen general del staff
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 30,
    required_permissions = "MANAGE_GUILD",
    category = "Staff",
    description_localized("es-ES", "Resumen general del staff")
)]
pub async fn summary(
    ctx: crate::discord::Context<'_>,
    #[description = "Días a revisar"] #[description_localized("es-ES", "Días a revisar")] dias: Option<i64>,
) -> Result<()> {
    let dias = dias.unwrap_or(7);
    if !(1..=90).contains(&dias) {
        return responses::reply_ephemeral(ctx, "❌ Los días deben estar entre 1 y 90.").await;
    }
    let mut embed = responses::embed_colored("📊 Resumen del Staff", responses::PRIMARY_COLOR)
        .description(format!("Actividad de los últimos **{dias}** días"));
    let sections = [
        ("💬 Top Mensajes", "messages_sent"),
        ("⚡ Top Comandos", "commands_used"),
        ("🎫 Top Tickets Atendidos", "tickets_handled"),
        ("👥 Top Participaciones", "tickets_participated"),
    ];
    let mut totals = [0_i64; 4];
    for (index, (title, metric)) in sections.into_iter().enumerate() {
        let rows = repo::leaderboard(&ctx.data().pool, metric, dias, 5).await?;
        totals[index] = rows.iter().map(|(_, count)| *count).sum();
        if !rows.is_empty() {
            let text = rows
                .iter()
                .take(3)
                .enumerate()
                .map(|(i, (name, count))| {
                    format!(
                        "{} {name}: {count}\n",
                        ["🥇", "🥈", "🥉"].get(i).copied().unwrap_or("🏅")
                    )
                })
                .collect::<String>();
            embed = embed.field(title, text, true);
        }
    }
    embed = embed.field(
        "📈 Totales (ranking mostrado)",
        format!(
            "Mensajes: {}\nComandos: {}\nTickets Atendidos: {}\nParticipaciones: {}",
            totals[0], totals[1], totals[2], totals[3]
        ),
        false,
    );
    responses::reply_embed(ctx, embed).await
}

/// Limpiar estadísticas de un usuario del staff
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    user_cooldown = 30,
    category = "Staff",
    description_localized("es-ES", "Limpiar estadísticas de un usuario del staff")
)]
pub async fn clear_stats(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario del staff"] #[description_localized("es-ES", "Usuario del staff")] usuario: serenity::Member,
) -> Result<()> {
    let target_roles: Vec<u64> = usuario.roles.iter().map(|r| r.get()).collect();
    if !repo::is_staff(&ctx.data().pool, &target_roles).await? {
        return responses::reply_ephemeral(
            ctx,
            format!("❌ {} no es miembro del staff.", usuario.mention()),
        )
        .await;
    }
    let metrics =
        repo::detailed_metrics(&ctx.data().pool, usuario.user.id.get() as i64, 30).await?;
    if metrics.is_empty() {
        return responses::reply_ephemeral(
            ctx,
            format!(
                "❌ {} no tiene estadísticas registradas.",
                usuario.mention()
            ),
        )
        .await;
    }
    let embed = responses::embed_colored(
        "⚠️ Confirmar Limpieza de Estadísticas",
        responses::colors::WARNING,
    )
    .description(format!(
        "¿Estás seguro que deseas limpiar todas las estadísticas de {}?",
        usuario.mention()
    ))
    .field(
        "📊 Estadísticas actuales (últimos 30 días)",
        format!(
            "**Mensajes enviados:** {}\n**Comandos usados:** {}\n**Tickets atendidos:** {}\n**Participaciones:** {}\n**Reportes enviados:** {}\n**Días activos:** {}",
            metrics.total_messages,
            metrics.total_commands,
            metrics.total_tickets_handled,
            metrics.total_tickets_participated,
            metrics.total_reports,
            metrics.active_days
        ),
        false,
    )
    .footer(serenity::CreateEmbedFooter::new(
        "⚠️ Esta acción eliminará TODAS las estadísticas históricas",
    ));
    let requester = ctx.author().id.get();
    let buttons = vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(format!(
            "staff:clearstats:confirm:{}:{}",
            usuario.user.id.get(),
            requester
        ))
        .label("Confirmar")
        .emoji(serenity::ReactionType::Unicode("🗑️".into()))
        .style(serenity::ButtonStyle::Danger),
        serenity::CreateButton::new(format!(
            "staff:clearstats:cancel:{}:{}",
            usuario.user.id.get(),
            requester
        ))
        .label("Cancelar")
        .style(serenity::ButtonStyle::Secondary),
    ])];
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(buttons)
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

async fn config_list(ctx: crate::discord::Context<'_>, key: &str, title: &str) -> Result<()> {
    let values = repo::config_i64_list(&ctx.data().pool, key).await?;
    if values.is_empty() {
        return responses::reply_embed(
            ctx,
            responses::embed_colored(title, responses::colors::WARNING)
                .description("No hay elementos configurados."),
        )
        .await;
    }
    let guild_id = ctx.guild_id();
    let text = values
        .iter()
        .map(|id| {
            if key == "ticket_categories" {
                guild_id
                    .and_then(|g| ctx.cache().guild(g))
                    .and_then(|g| {
                        g.channels
                            .get(&serenity::ChannelId::new(*id as u64))
                            .map(|c| format!("• {} (ID: `{id}`)", c.name))
                    })
                    .unwrap_or_else(|| format!("• ⚠️ Eliminado (ID: `{id}`)"))
            } else {
                guild_id
                    .and_then(|g| ctx.cache().guild(g))
                    .and_then(|g| {
                        g.roles
                            .get(&serenity::RoleId::new(*id as u64))
                            .map(|r| format!("• {} (`{id}`)", r.mention()))
                    })
                    .unwrap_or_else(|| format!("• ⚠️ Eliminado (ID: `{id}`)"))
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    responses::reply_embed(
        ctx,
        responses::embed_colored(title, responses::colors::INFO).description(text),
    )
    .await
}

/// Configurar roles del staff
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    category = "Staff",
    description_localized("es-ES", "Configurar roles del staff")
)]
pub async fn config_roles(
    ctx: crate::discord::Context<'_>,
    #[description = "Acción: add, remove o list"] #[description_localized("es-ES", "Acción: add, remove o list")] accion: String,
    #[description = "Rol del staff"] #[description_localized("es-ES", "Rol del staff")] rol: Option<serenity::Role>,
) -> Result<()> {
    let accion = accion.to_lowercase();
    if accion == "list" {
        return config_list(ctx, "staff_roles", "📋 Roles de Staff Configurados").await;
    }
    let Some(rol) = rol else {
        return responses::reply_ephemeral(ctx, "❌ Debes especificar un rol.").await;
    };
    let mut roles = repo::config_i64_list(&ctx.data().pool, "staff_roles").await?;
    match accion.as_str() {
        "add" => {
            if roles.contains(&(rol.id.get() as i64)) {
                return responses::reply_ephemeral(
                    ctx,
                    format!("❌ {} ya está en la lista.", rol.mention()),
                )
                .await;
            }
            roles.push(rol.id.get() as i64);
            repo::set_config_json(&ctx.data().pool, "staff_roles", &json!(roles)).await?;
            responses::reply_embed(
                ctx,
                responses::success_embed(
                    "Rol agregado",
                    format!("{} ahora es parte del staff.", rol.mention()),
                ),
            )
            .await
        }
        "remove" => {
            let before = roles.len();
            roles.retain(|id| *id != rol.id.get() as i64);
            if roles.len() == before {
                return responses::reply_ephemeral(
                    ctx,
                    format!("❌ {} no está en la lista.", rol.mention()),
                )
                .await;
            }
            repo::set_config_json(&ctx.data().pool, "staff_roles", &json!(roles)).await?;
            responses::reply_embed(
                ctx,
                responses::success_embed(
                    "Rol removido",
                    format!("{} ya no es parte del staff.", rol.mention()),
                ),
            )
            .await
        }
        _ => responses::reply_ephemeral(ctx, "❌ Usa: add, remove o list.").await,
    }
}

/// Configurar canal de reportes del staff
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    category = "Staff",
    description_localized("es-ES", "Configurar canal de reportes del staff")
)]
pub async fn config_channel(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal de reportes"] #[description_localized("es-ES", "Canal de reportes")] canal: serenity::GuildChannel,
) -> Result<()> {
    repo::set_config_json(&ctx.data().pool, "support_channel", &json!(canal.id.get())).await?;
    let test = responses::embed_colored(
        "🔧 Canal de Reportes Configurado",
        responses::colors::SUCCESS,
    )
    .description("Este canal recibirá todos los recordatorios y reportes del staff.")
    .footer(serenity::CreateEmbedFooter::new(format!(
        "Configurado por {}",
        ctx.author().name
    )));
    let _ = canal
        .id
        .send_message(
            ctx.serenity_context(),
            serenity::CreateMessage::new().embed(test),
        )
        .await;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Canal de reportes configurado",
            format!(
                "Los recordatorios y reportes se enviarán a {}.",
                canal.mention()
            ),
        ),
    )
    .await
}

/// Configurar roles de coordinadores
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    category = "Staff",
    description_localized("es-ES", "Configurar roles de coordinadores")
)]
pub async fn config_coordinadores(
    ctx: crate::discord::Context<'_>,
    #[description = "Acción: add, remove o list"] #[description_localized("es-ES", "Acción: add, remove o list")] accion: String,
    #[description = "Rol de coordinador"] #[description_localized("es-ES", "Rol de coordinador")] rol: Option<serenity::Role>,
) -> Result<()> {
    let accion = accion.to_lowercase();
    if accion == "list" {
        return config_list(ctx, "coordinator_roles", "📋 Roles de Coordinadores").await;
    }
    let Some(rol) = rol else {
        return responses::reply_ephemeral(ctx, "❌ Debes especificar un rol.").await;
    };
    let mut roles = repo::config_i64_list(&ctx.data().pool, "coordinator_roles").await?;
    match accion.as_str() {
        "add" => {
            if roles.contains(&(rol.id.get() as i64)) {
                return responses::reply_ephemeral(
                    ctx,
                    format!("⚠️ {} ya está en la lista.", rol.mention()),
                )
                .await;
            }
            roles.push(rol.id.get() as i64);
            repo::set_config_json(&ctx.data().pool, "coordinator_roles", &json!(roles)).await?;
            responses::reply_embed(
                ctx,
                responses::success_embed(
                    "Rol añadido",
                    format!("{} será mencionado en recordatorios.", rol.mention()),
                ),
            )
            .await
        }
        "remove" => {
            let before = roles.len();
            roles.retain(|id| *id != rol.id.get() as i64);
            if roles.len() == before {
                return responses::reply_ephemeral(
                    ctx,
                    format!("⚠️ {} no está en la lista.", rol.mention()),
                )
                .await;
            }
            repo::set_config_json(&ctx.data().pool, "coordinator_roles", &json!(roles)).await?;
            responses::reply_embed(
                ctx,
                responses::success_embed(
                    "Rol removido",
                    format!("{} ya no será mencionado.", rol.mention()),
                ),
            )
            .await
        }
        _ => responses::reply_ephemeral(ctx, "❌ Usa: add, remove o list.").await,
    }
}

/// Configurar canal de logs de reportes
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    category = "Staff",
    description_localized("es-ES", "Configurar canal de logs de reportes")
)]
pub async fn config_logs(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal de logs"] #[description_localized("es-ES", "Canal de logs")] canal: serenity::GuildChannel,
) -> Result<()> {
    repo::set_config_json(&ctx.data().pool, "logs_channel", &json!(canal.id.get())).await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Canal de logs configurado",
            format!("Los logs de reportes se enviarán a {}.", canal.mention()),
        ),
    )
    .await
}

/// Configurar canal de moderación (Dyno)
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    category = "Staff",
    description_localized("es-ES", "Configurar canal de moderación (Dyno)")
)]
pub async fn config_moderation(
    ctx: crate::discord::Context<'_>,
    #[description = "Canal de moderación"] #[description_localized("es-ES", "Canal de moderación")] canal: serenity::GuildChannel,
) -> Result<()> {
    repo::set_config_json(
        &ctx.data().pool,
        "moderation_channel",
        &json!(canal.id.get()),
    )
    .await?;
    responses::reply_embed(
        ctx,
        responses::success_embed(
            "Canal de moderación configurado",
            format!("Los comandos de Dyno se detectarán en {}.", canal.mention()),
        ),
    )
    .await
}

/// Configurar categorías de tickets
#[poise::command(
    slash_command,
    prefix_command,
    required_permissions = "ADMINISTRATOR",
    category = "Staff",
    description_localized("es-ES", "Configurar categorías de tickets")
)]
pub async fn config_tickets(
    ctx: crate::discord::Context<'_>,
    #[description = "Acción: add, remove o list"] #[description_localized("es-ES", "Acción: add, remove o list")] accion: String,
    #[description = "ID de la categoría"] #[description_localized("es-ES", "ID de la categoría")] categoria: Option<String>,
) -> Result<()> {
    let accion = accion.to_lowercase();
    if accion == "list" {
        return config_list(ctx, "ticket_categories", "🎫 Categorías de Tickets").await;
    }
    let Some(categoria) = categoria else {
        return responses::reply_ephemeral(ctx, "❌ Falta el ID de categoría.").await;
    };
    let Ok(category_id) = categoria.trim().parse::<i64>() else {
        return responses::reply_ephemeral(ctx, "❌ ID inválido.").await;
    };
    let mut categories = repo::config_i64_list(&ctx.data().pool, "ticket_categories").await?;
    match accion.as_str() {
        "add" => {
            if categories.contains(&category_id) {
                return responses::reply_ephemeral(ctx, "❌ La categoría ya está configurada.")
                    .await;
            }
            categories.push(category_id);
            repo::set_config_json(&ctx.data().pool, "ticket_categories", &json!(categories))
                .await?;
            responses::reply_embed(
                ctx,
                responses::success_embed(
                    "Categoría agregada",
                    format!("ID `{category_id}` ahora es monitoreada."),
                ),
            )
            .await
        }
        "remove" => {
            let before = categories.len();
            categories.retain(|id| *id != category_id);
            if categories.len() == before {
                return responses::reply_ephemeral(ctx, "❌ La categoría no está configurada.")
                    .await;
            }
            repo::set_config_json(&ctx.data().pool, "ticket_categories", &json!(categories))
                .await?;
            responses::reply_embed(
                ctx,
                responses::success_embed(
                    "Categoría removida",
                    format!("ID `{category_id}` ya no será monitoreada."),
                ),
            )
            .await
        }
        _ => responses::reply_ephemeral(ctx, "❌ Usa: add, remove o list.").await,
    }
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![staff()]
}
