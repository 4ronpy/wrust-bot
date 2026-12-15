use poise::serenity_prelude::{self as serenity, Mentionable};

use crate::app::Data;
use crate::discord::responses;
use crate::error::Result;
use crate::persistence::relationships as rel;
use crate::persistence::repositories::ChannelConfigRepository;
use crate::shared::progress::progress_bar;

async fn resolve_target(
    ctx: crate::discord::Context<'_>,
    member: Option<serenity::Member>,
) -> Result<Option<serenity::Member>> {
    if let Some(member) = member {
        return Ok(Some(member));
    }
    if let crate::discord::Context::Prefix(prefix) = ctx {
        if let Some(reference) = &prefix.msg.message_reference {
            if let Some(message_id) = reference.message_id {
                if let Ok(message) = prefix
                    .msg
                    .channel_id
                    .message(ctx.serenity_context(), message_id)
                    .await
                {
                    if let Some(guild_id) = ctx.guild_id() {
                        if let Ok(member) = guild_id
                            .member(ctx.serenity_context(), message.author.id)
                            .await
                        {
                            return Ok(Some(member));
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

async fn channel_allowed(ctx: crate::discord::Context<'_>) -> Result<bool> {
    match ChannelConfigRepository::check_allowed(
        &ctx.data().pool,
        ctx.channel_id().get() as i64,
        "interaction",
        "casamiento",
        ctx.author().id.get() as i64,
    )
    .await?
    {
        Ok(()) => Ok(true),
        Err(message) => {
            responses::reply_ephemeral(ctx, message).await?;
            Ok(false)
        }
    }
}

fn progress_for(streak: i32) -> i64 {
    (streak as i64 * 100 / rel::UNLOCK_STREAK as i64).clamp(0, 100)
}

async fn status_text(
    ctx: crate::discord::Context<'_>,
    a: i64,
    b: i64,
    state: &rel::MarriageState,
    kiss: &rel::KissStats,
) -> String {
    let streak = kiss.current_streak;
    let progress = progress_for(streak);
    let month = rel::current_month();
    let (used, _) = rel::recovery_state(&ctx.data().pool, a, b, &month)
        .await
        .unwrap_or((0, 3));
    let recovery = format!("\n🔄 Recuperaciones: **{used}/3**");

    if state.is_married() {
        return format!(
            "💍 **Casados** desde `{}`\n📈 Progreso: `{}` **{}/{}**{}",
            state.married_at.clone().unwrap_or_default(),
            progress_bar(progress, 10),
            streak,
            rel::UNLOCK_STREAK,
            recovery
        );
    }
    if state.unlocked {
        return format!("🔓 Casamiento desbloqueado. Usa `/casamiento` para formalizar.{recovery}");
    }
    let remaining = (rel::UNLOCK_STREAK - streak).max(0);
    if streak <= 0 {
        format!(
            "⏳ **{remaining}** {} de racha para desbloquear `/casamiento`.{recovery}",
            if remaining == 1 { "día" } else { "días" }
        )
    } else {
        format!(
            "⏳ Faltan **{remaining} {}** de racha.\n📈 Progreso: `{}` **{}/{}**{}",
            if remaining == 1 { "día" } else { "días" },
            progress_bar(progress, 10),
            streak,
            rel::UNLOCK_STREAK,
            recovery
        )
    }
}

/// Muestra y formaliza el casamiento de una pareja
#[poise::command(
    slash_command,
    prefix_command,
    aliases("marry", "casarse"),
    user_cooldown = 10,
    category = "Pareja",
    description_localized("es-ES", "Muestra y formaliza el casamiento de una pareja")
)]
pub async fn casamiento(
    ctx: crate::discord::Context<'_>,
    #[description = "La persona con la que quieres revisar el estado"] #[description_localized("es-ES", "La persona con la que quieres revisar el estado")]
    usuario: Option<serenity::Member>,
) -> Result<()> {
    if !channel_allowed(ctx).await? {
        return Ok(());
    }
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Falta mencionar usuario",
                "Menciona a la persona con la que quieres revisar el casamiento.",
            ),
        )
        .await;
    };
    if target.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ No puedes casarte contigo mismo.").await;
    }
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let a = ctx.author().id.get() as i64;
    let b = target.user.id.get() as i64;
    if rel::is_blocked_either(&ctx.data().pool, guild_id.get() as i64, a, b).await? {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Interacciones bloqueadas",
                format!(
                    "No puedes formalizar el casamiento porque las interacciones con {} están bloqueadas.",
                    target.mention()
                ),
            ),
        )
        .await;
    }

    let kiss = rel::kiss_stats(&ctx.data().pool, a, b).await?;
    let state = rel::sync_unlock(
        &ctx.data().pool,
        a,
        b,
        kiss.current_streak,
        &rel::bogota_today(),
    )
    .await?;

    if !state.unlocked {
        let remaining = (rel::UNLOCK_STREAK - kiss.current_streak).max(0);
        let embed = responses::embed_colored("🔒 Casamiento bloqueado", responses::colors::WARNING)
            .description(format!(
                "La pareja **{}** x **{}** todavía no cumple el requisito.\n\n💋 Racha actual: **{}** días\n⏳ Faltan **{remaining}** días para desbloquearlo.\n📈 Progreso: `{}`",
                ctx.author().name,
                target.display_name(),
                kiss.current_streak,
                progress_bar(progress_for(kiss.current_streak), 12)
            ))
            .footer(serenity::CreateEmbedFooter::new(
                "El casamiento se desbloquea con 15 días seguidos de besos",
            ));
        return responses::reply_embed(ctx, embed).await;
    }

    if state.is_married() {
        let status = status_text(ctx, a, b, &state, &kiss).await;
        let embed = responses::embed_colored("💍 Casamiento activo", responses::colors::LOVE)
            .description(format!(
                "**{}** y **{}** ya están casados.\n\n{status}",
                ctx.author().name,
                target.display_name()
            ))
            .footer(serenity::CreateEmbedFooter::new(
                "Usa /pareja para ver el resumen completo",
            ));
        return responses::reply_embed(ctx, embed).await;
    }

    let state = rel::mark_married(&ctx.data().pool, a, b, Some(a), &rel::bogota_today()).await?;
    let status = status_text(ctx, a, b, &state, &kiss).await;
    let embed = responses::embed_colored("💍 Casamiento formalizado", responses::colors::LOVE)
        .description(format!(
            "**{}** y **{}** han formalizado su casamiento.\n\n{status}",
            ctx.author().name,
            target.display_name()
        ))
        .footer(serenity::CreateEmbedFooter::new(
            "El vínculo queda guardado y visible para la pareja",
        ));
    responses::reply_embed(ctx, embed).await
}

/// Muestra el resumen de tu pareja y sus desbloqueos
#[poise::command(
    slash_command,
    prefix_command,
    aliases("relacion", "relationship", "couple"),
    user_cooldown = 8,
    category = "Pareja",
    description_localized("es-ES", "Muestra el resumen de tu pareja y sus desbloqueos")
)]
pub async fn pareja(
    ctx: crate::discord::Context<'_>,
    #[description = "La persona con la que quieres ver el resumen"] #[description_localized("es-ES", "La persona con la que quieres ver el resumen")]
    usuario: Option<serenity::Member>,
) -> Result<()> {
    if !channel_allowed(ctx).await? {
        return Ok(());
    }
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Falta mencionar usuario",
                "Menciona a la persona con la que quieres ver el resumen.",
            ),
        )
        .await;
    };
    if target.user.id == ctx.author().id {
        return responses::reply_ephemeral(
            ctx,
            "❌ Necesitas otra persona para revisar la pareja.",
        )
        .await;
    }
    let a = ctx.author().id.get() as i64;
    let b = target.user.id.get() as i64;
    let kiss = rel::kiss_stats(&ctx.data().pool, a, b).await?;
    let hug = rel::hug_stats(&ctx.data().pool, a, b).await?;
    let state = rel::sync_unlock(
        &ctx.data().pool,
        a,
        b,
        kiss.current_streak,
        &rel::bogota_today(),
    )
    .await?;
    let status = status_text(ctx, a, b, &state, &kiss).await;
    let progress = progress_for(kiss.current_streak);

    let embed = responses::embed_colored(
        "💕 Resumen de Pareja",
        responses::colors::LOVE,
    )
    .description(format!(
        "**{}** x **{}**\n\n💋 Besos totales: **{}**\n🔥 Racha actual: **{}** días\n🤗 Abrazos totales: **{}**\n📈 Progreso al casamiento: `{}` **{}/15**\n\n{status}",
        ctx.author().name,
        target.display_name(),
        kiss.total_kisses,
        kiss.current_streak,
        hug.total_hugs,
        progress_bar(progress, 12),
        kiss.current_streak
    ))
    .footer(serenity::CreateEmbedFooter::new(
        "Los desbloqueos dependen de la racha diaria de besos",
    ));
    responses::reply_embed(ctx, embed).await
}

/// Disuelve el casamiento activo con tu pareja
#[poise::command(
    slash_command,
    prefix_command,
    aliases("divorce", "separar"),
    user_cooldown = 60,
    category = "Pareja",
    description_localized("es-ES", "Disuelve el casamiento activo con tu pareja")
)]
pub async fn divorcio(
    ctx: crate::discord::Context<'_>,
    #[description = "Tu pareja actual"] #[description_localized("es-ES", "Tu pareja actual")] usuario: Option<serenity::Member>,
) -> Result<()> {
    if !channel_allowed(ctx).await? {
        return Ok(());
    }
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Usuario no válido",
                "Menciona a tu pareja para divorciarte.",
            ),
        )
        .await;
    };
    if target.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ Usuario no válido.").await;
    }
    let a = ctx.author().id.get() as i64;
    let b = target.user.id.get() as i64;
    let state = rel::marriage_state(&ctx.data().pool, a, b).await?;
    if !state.is_married() {
        return responses::reply_embed(
            ctx,
            responses::error_embed("Sin vínculo", "No hay un casamiento activo entre ustedes."),
        )
        .await;
    }
    rel::divorce_pair(&ctx.data().pool, a, b, Some(a), &rel::bogota_today()).await?;
    let embed = responses::embed_colored("💔 Divorcio", responses::colors::DANGER).description(
        format!(
            "**{}** y **{}** han disuelto su casamiento.\n\nEl vínculo queda registrado pero ya no están casados.",
            ctx.author().name,
            target.display_name()
        ),
    );
    responses::reply_embed(ctx, embed).await
}

/// Recupera 1 día de racha de besos (3 usos por mes)
#[poise::command(
    slash_command,
    prefix_command,
    aliases("recover", "restaurar"),
    user_cooldown = 3600,
    category = "Pareja",
    description_localized("es-ES", "Recupera 1 día de racha de besos (3 usos por mes)")
)]
pub async fn recuperar(
    ctx: crate::discord::Context<'_>,
    #[description = "Tu pareja"] #[description_localized("es-ES", "Tu pareja")] usuario: Option<serenity::Member>,
) -> Result<()> {
    if !channel_allowed(ctx).await? {
        return Ok(());
    }
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Usuario no válido",
                "Menciona a tu pareja para recuperar la racha.",
            ),
        )
        .await;
    };
    if target.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ Usuario no válido.").await;
    }
    let a = ctx.author().id.get() as i64;
    let b = target.user.id.get() as i64;
    let month = rel::current_month();
    let (_, left) = rel::recovery_state(&ctx.data().pool, a, b, &month).await?;
    if left <= 0 {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Sin recuperaciones",
                format!("Agotaste las **3 recuperaciones** de este mes ({month})."),
            ),
        )
        .await;
    }
    let today = rel::bogota_date();
    let Some((streak, uses_left)) = rel::recover_streak(&ctx.data().pool, a, b, today, 1).await?
    else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Error",
                "No se pudo recuperar la racha. Asegúrate de tener registro de besos.",
            ),
        )
        .await;
    };
    let embed = responses::embed_colored("🔄 Racha recuperada", responses::colors::SUCCESS)
        .description(format!(
            "**{}** y **{}** han recuperado **1 día** de racha.\n\n🔥 Racha actual: **{streak}** días\n📅 Recuperaciones restantes este mes: **{uses_left}/3**",
            ctx.author().name,
            target.display_name()
        ));
    responses::reply_embed(ctx, embed).await
}

fn owner(ctx: crate::discord::Context<'_>) -> bool {
    ctx.data().config.is_owner(ctx.author().id.get())
}

/// Testing: asigna una racha
#[poise::command(
    slash_command,
    prefix_command,
    hide_in_help = true,
    category = "Pareja",
    description_localized("es-ES", "Testing: asigna una racha")
)]
pub async fn test_setstreak(
    ctx: crate::discord::Context<'_>,
    usuario1: serenity::Member,
    usuario2: serenity::Member,
    dias: i32,
) -> Result<()> {
    if !owner(ctx) {
        return Ok(());
    }
    rel::force_set_streak(
        &ctx.data().pool,
        usuario1.user.id.get() as i64,
        usuario2.user.id.get() as i64,
        dias,
        rel::bogota_date(),
    )
    .await?;
    responses::reply_ephemeral(
        ctx,
        format!(
            "✅ Racha de **{dias}** días asignada a {} y {}",
            usuario1.mention(),
            usuario2.mention()
        ),
    )
    .await
}

/// Testing: asigna total de besos
#[poise::command(
    slash_command,
    prefix_command,
    hide_in_help = true,
    category = "Pareja",
    description_localized("es-ES", "Testing: asigna total de besos")
)]
pub async fn test_setkisses(
    ctx: crate::discord::Context<'_>,
    usuario1: serenity::Member,
    usuario2: serenity::Member,
    total: i32,
) -> Result<()> {
    if !owner(ctx) {
        return Ok(());
    }
    rel::force_set_kisses(
        &ctx.data().pool,
        usuario1.user.id.get() as i64,
        usuario2.user.id.get() as i64,
        total,
    )
    .await?;
    responses::reply_ephemeral(
        ctx,
        format!(
            "✅ Total de besos fijado a **{total}** para {} y {}",
            usuario1.mention(),
            usuario2.mention()
        ),
    )
    .await
}

/// Testing: desbloquea casamiento
#[poise::command(
    slash_command,
    prefix_command,
    hide_in_help = true,
    category = "Pareja",
    description_localized("es-ES", "Testing: desbloquea casamiento")
)]
pub async fn test_forceunlock(
    ctx: crate::discord::Context<'_>,
    usuario1: serenity::Member,
    usuario2: serenity::Member,
) -> Result<()> {
    if !owner(ctx) {
        return Ok(());
    }
    rel::sync_unlock(
        &ctx.data().pool,
        usuario1.user.id.get() as i64,
        usuario2.user.id.get() as i64,
        99,
        &rel::bogota_today(),
    )
    .await?;
    responses::reply_ephemeral(
        ctx,
        format!(
            "✅ Casamiento desbloqueado entre {} y {}. Usa `/casamiento` para formalizar.",
            usuario1.mention(),
            usuario2.mention()
        ),
    )
    .await
}

/// Testing: fuerza casamiento
#[poise::command(
    slash_command,
    prefix_command,
    hide_in_help = true,
    category = "Pareja",
    description_localized("es-ES", "Testing: fuerza casamiento")
)]
pub async fn test_forcemarry(
    ctx: crate::discord::Context<'_>,
    usuario1: serenity::Member,
    usuario2: serenity::Member,
) -> Result<()> {
    if !owner(ctx) {
        return Ok(());
    }
    let a = usuario1.user.id.get() as i64;
    let b = usuario2.user.id.get() as i64;
    rel::sync_unlock(&ctx.data().pool, a, b, 99, &rel::bogota_today()).await?;
    let state = rel::mark_married(
        &ctx.data().pool,
        a,
        b,
        Some(ctx.author().id.get() as i64),
        &rel::bogota_today(),
    )
    .await?;
    if let Some(married_at) = state.married_at {
        responses::reply_ephemeral(
            ctx,
            format!(
                "✅ Casamiento forzado entre {} y {}. (casado desde `{married_at}`)",
                usuario1.mention(),
                usuario2.mention()
            ),
        )
        .await
    } else {
        responses::reply_ephemeral(ctx, "❌ Falló: casamiento no formalizado.").await
    }
}

/// Testing: fuerza divorcio
#[poise::command(
    slash_command,
    prefix_command,
    hide_in_help = true,
    category = "Pareja",
    description_localized("es-ES", "Testing: fuerza divorcio")
)]
pub async fn test_forcedivorce(
    ctx: crate::discord::Context<'_>,
    usuario1: serenity::Member,
    usuario2: serenity::Member,
) -> Result<()> {
    if !owner(ctx) {
        return Ok(());
    }
    let a = usuario1.user.id.get() as i64;
    let b = usuario2.user.id.get() as i64;
    let state = rel::marriage_state(&ctx.data().pool, a, b).await?;
    if state.is_married() {
        rel::divorce_pair(
            &ctx.data().pool,
            a,
            b,
            Some(ctx.author().id.get() as i64),
            &rel::bogota_today(),
        )
        .await?;
        responses::reply_ephemeral(
            ctx,
            format!(
                "✅ Divorcio forzado entre {} y {}.",
                usuario1.mention(),
                usuario2.mention()
            ),
        )
        .await
    } else {
        responses::reply_ephemeral(ctx, "⚠️ No hay casamiento activo entre esos usuarios.").await
    }
}

/// Testing: resetea recuperaciones
#[poise::command(
    slash_command,
    prefix_command,
    hide_in_help = true,
    category = "Pareja",
    description_localized("es-ES", "Testing: resetea recuperaciones")
)]
pub async fn test_resetrecovery(
    ctx: crate::discord::Context<'_>,
    usuario1: serenity::Member,
    usuario2: serenity::Member,
) -> Result<()> {
    if !owner(ctx) {
        return Ok(());
    }
    rel::reset_recoveries(
        &ctx.data().pool,
        usuario1.user.id.get() as i64,
        usuario2.user.id.get() as i64,
    )
    .await?;
    responses::reply_ephemeral(
        ctx,
        format!(
            "✅ Recuperaciones reseteadas para {} y {}.",
            usuario1.mention(),
            usuario2.mention()
        ),
    )
    .await
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![
        casamiento(),
        pareja(),
        divorcio(),
        recuperar(),
        test_setstreak(),
        test_setkisses(),
        test_forceunlock(),
        test_forcemarry(),
        test_forcedivorce(),
        test_resetrecovery(),
    ]
}
