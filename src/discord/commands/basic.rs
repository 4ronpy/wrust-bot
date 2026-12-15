use poise::serenity_prelude::{self as serenity, Mentionable};

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};

async fn target_member(
    ctx: crate::discord::Context<'_>,
    member: Option<serenity::Member>,
) -> Result<serenity::Member> {
    if let Some(member) = member {
        return Ok(member);
    }
    // Prefix commands: fall back to the author member when cached.
    if let Some(member) = ctx.author_member().await {
        return Ok(member.into_owned());
    }
    Err(BotError::InvalidInput(
        "No pude resolver el usuario en este servidor.".into(),
    ))
}

/// Avatar embed used by the command and the server/global toggle.
pub fn avatar_embed(
    member: &serenity::Member,
    show_server: bool,
    cache: &serenity::Cache,
) -> serenity::CreateEmbed {
    let user = &member.user;
    let server_avatar = member.avatar_url().unwrap_or_else(|| {
        user.avatar_url()
            .unwrap_or_else(|| user.default_avatar_url())
    });
    let global_avatar = user
        .avatar_url()
        .unwrap_or_else(|| user.default_avatar_url());
    let current = if show_server {
        server_avatar
    } else {
        global_avatar
    };
    let color = member
        .colour(cache)
        .map(|c| c.0)
        .unwrap_or(responses::PRIMARY_COLOR);
    responses::embed_colored(format!("Avatar de {}", member.display_name()), color)
        .description(format!(
            "**Mostrando:** {}",
            if show_server { "Servidor" } else { "Global" }
        ))
        .image(current.clone())
        .field(
            "Enlaces",
            format!(
                "[PNG]({current}?size=1024) | [JPG]({current}?size=1024) | [WEBP]({current}?size=1024)"
            ),
            false,
        )
}

pub fn avatar_components(
    user_id: u64,
    requester_id: u64,
    show_server: bool,
) -> Vec<serenity::CreateActionRow> {
    vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(format!("avatar:server:{user_id}:{requester_id}"))
            .label("Ver Avatar Servidor")
            .style(if show_server {
                serenity::ButtonStyle::Primary
            } else {
                serenity::ButtonStyle::Secondary
            }),
        serenity::CreateButton::new(format!("avatar:global:{user_id}:{requester_id}"))
            .label("Ver Avatar Global")
            .style(if show_server {
                serenity::ButtonStyle::Secondary
            } else {
                serenity::ButtonStyle::Primary
            }),
    ])]
}

/// Banner embed used by the command and the server/global toggle.
pub fn banner_embed(
    member: &serenity::Member,
    user: &serenity::User,
    show_server: bool,
) -> serenity::CreateEmbed {
    let server_banner = member.banner_url();
    let global_banner = user.banner_url();
    let banner = if show_server {
        server_banner.as_ref().or(global_banner.as_ref())
    } else {
        global_banner.as_ref().or(server_banner.as_ref())
    };
    let mut embed = responses::embed_colored(
        format!("Banner de {}", member.display_name()),
        user.accent_colour
            .map(|c| c.0)
            .unwrap_or(responses::PRIMARY_COLOR),
    );
    if let Some(banner) = banner {
        embed = embed
            .description(format!(
                "Banner de {}",
                if show_server { "Servidor" } else { "Global" }
            ))
            .image(banner);
    } else {
        embed = embed.description("❌ Sin banner disponible.");
    }
    embed
}

pub fn banner_components(
    user_id: u64,
    requester_id: u64,
    show_server: bool,
    has_server: bool,
    has_global: bool,
) -> Vec<serenity::CreateActionRow> {
    let mut buttons = Vec::new();
    if has_server {
        buttons.push(
            serenity::CreateButton::new(format!("banner:server:{user_id}:{requester_id}"))
                .label("Ver Banner Servidor")
                .style(if show_server {
                    serenity::ButtonStyle::Primary
                } else {
                    serenity::ButtonStyle::Secondary
                }),
        );
    }
    if has_global {
        buttons.push(
            serenity::CreateButton::new(format!("banner:global:{user_id}:{requester_id}"))
                .label("Ver Banner Global")
                .style(if !show_server {
                    serenity::ButtonStyle::Primary
                } else {
                    serenity::ButtonStyle::Secondary
                }),
        );
    }
    vec![serenity::CreateActionRow::Buttons(buttons)]
}

/// Muestra la latencia del bot
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 5,
    category = "Básicos",
    description_localized("es-ES", "Muestra la latencia del bot")
)]
pub async fn ping(ctx: crate::discord::Context<'_>) -> Result<()> {
    let latency = ctx.ping().await.as_millis();
    let color = if latency < 100 {
        responses::colors::SUCCESS
    } else if latency < 200 {
        responses::colors::WARNING
    } else {
        responses::colors::DANGER
    };
    let embed = responses::embed_colored("Pong!", color)
        .description(format!("🏓 **Latencia:** `{latency}ms`"));
    responses::reply_embed(ctx, embed).await
}

/// Muestra el avatar de un usuario
#[poise::command(
    slash_command,
    prefix_command,
    aliases("av"),
    user_cooldown = 10,
    category = "Básicos",
    description_localized("es-ES", "Muestra el avatar de un usuario")
)]
pub async fn avatar(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario del que quieres ver el avatar"] #[description_localized("es-ES", "Usuario del que quieres ver el avatar")] usuario: Option<
        serenity::Member,
    >,
) -> Result<()> {
    let member = target_member(ctx, usuario).await?;
    let user = &member.user;
    let has_server = member.avatar_url().is_some();
    let has_global = user.avatar_url().is_some();
    let show_server = has_server || !has_global;
    let embed = avatar_embed(&member, show_server, ctx.cache());
    let components = if has_server && has_global {
        avatar_components(user.id.get(), ctx.author().id.get(), show_server)
    } else {
        Vec::new()
    };
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(components)
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

/// Muestra el banner de un usuario
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 7,
    category = "Básicos",
    description_localized("es-ES", "Muestra el banner de un usuario")
)]
pub async fn banner(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario del que quieres ver el banner"] #[description_localized("es-ES", "Usuario del que quieres ver el banner")] usuario: Option<
        serenity::Member,
    >,
) -> Result<()> {
    let member = target_member(ctx, usuario).await?;
    let user_id = member.user.id;
    let user = ctx
        .serenity_context()
        .http
        .get_user(user_id)
        .await
        .map_err(BotError::Discord)?;

    let server_banner = member.banner_url();
    let global_banner = user.banner_url();

    if server_banner.is_none() && global_banner.is_none() {
        let embed = responses::embed_colored(
            format!("Banner de {}", member.display_name()),
            user.accent_colour
                .map(|c| c.0)
                .unwrap_or(responses::PRIMARY_COLOR),
        )
        .description("❌ Este servidor no tiene banner y el usuario tampoco.")
        .thumbnail(member.user.face());
        return responses::reply_embed(ctx, embed).await;
    }

    let show_server = server_banner.is_some();
    let embed = banner_embed(&member, &user, show_server);
    let components = banner_components(
        user.id.get(),
        ctx.author().id.get(),
        show_server,
        server_banner.is_some(),
        global_banner.is_some(),
    );
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(components)
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

/// Muestra información detallada de un usuario
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 6,
    category = "Básicos",
    description_localized("es-ES", "Muestra información detallada de un usuario")
)]
pub async fn userinfo(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario del que quieres ver la información"] #[description_localized("es-ES", "Usuario del que quieres ver la información")] usuario: Option<
        serenity::Member,
    >,
) -> Result<()> {
    let member = target_member(ctx, usuario).await?;
    // Serenity's Member.roles omits @everyone; unlike discord.py it does not
    // need a leading role to be skipped.
    let roles: Vec<String> = member
        .roles
        .iter()
        .map(|r| r.mention().to_string())
        .collect();
    let roles_value = if roles.len() > 10 {
        format!(
            "{} \n*...y {} más*",
            roles[..10].join(" "),
            roles.len() - 10
        )
    } else if roles.is_empty() {
        "Sin roles".to_string()
    } else {
        roles.join(" ")
    };

    let embed = responses::embed_colored(
        "Información de usuario",
        member
            .colour(ctx.cache())
            .map(|c| c.0)
            .unwrap_or(responses::PRIMARY_COLOR),
    )
    .description(format!("**{}**", member.display_name()))
    .thumbnail(member.user.face())
    .field("👤 Nombre", member.user.name.clone(), true)
    .field("🔢 ID", format!("`{}`", member.user.id), true)
    .field("🤖 Bot", if member.user.bot { "Sí" } else { "No" }, true)
    .field(
        "📅 Cuenta creada",
        member
            .user
            .created_at()
            .format("%d/%m/%Y %H:%M")
            .to_string(),
        true,
    )
    .field(
        "📥 Se unió",
        member
            .joined_at
            .map(|t| t.format("%d/%m/%Y %H:%M").to_string())
            .unwrap_or_else(|| "Desconocido".into()),
        true,
    )
    .field("🎭 Roles", roles_value, false);
    responses::reply_embed(ctx, embed).await
}

/// Muestra información del servidor
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 30,
    category = "Básicos",
    description_localized("es-ES", "Muestra información del servidor")
)]
pub async fn serverinfo(ctx: crate::discord::Context<'_>) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Este comando solo funciona en servidores.")
            .await;
    };
    let (
        guild_name,
        owner_id,
        guild_id_value,
        created_at,
        bots,
        total,
        humans,
        text_channels,
        voice_channels,
        categories,
        role_count,
        emoji_count,
        verification,
        icon,
        banner,
    ) = {
        let guild = ctx
            .cache()
            .guild(guild_id)
            .ok_or_else(|| BotError::InvalidInput("Servidor no disponible en caché.".into()))?;
        let bots = guild.members.values().filter(|m| m.user.bot).count() as u64;
        let total = guild.member_count;
        (
            guild.name.clone(),
            guild.owner_id,
            guild.id,
            guild.id.created_at().format("%d/%m/%Y").to_string(),
            bots,
            total,
            total.saturating_sub(bots),
            guild
                .channels
                .values()
                .filter(|c| c.kind == serenity::ChannelType::Text)
                .count(),
            guild
                .channels
                .values()
                .filter(|c| c.kind == serenity::ChannelType::Voice)
                .count(),
            guild
                .channels
                .values()
                .filter(|c| c.kind == serenity::ChannelType::Category)
                .count(),
            guild.roles.len(),
            guild.emojis.len(),
            format!("{:?}", guild.verification_level),
            guild.icon_url(),
            guild.banner_url(),
        )
    };

    let mut embed = responses::embed_colored("Información del servidor", responses::PRIMARY_COLOR)
        .description(format!("**{guild_name}**"))
        .field("👑 Propietario", owner_id.mention().to_string(), true)
        .field("🔢 ID", format!("`{guild_id_value}`"), true)
        .field("📅 Creado", created_at, true)
        .field(
            "👥 Miembros",
            format!("```\nTotal:   {total}\nHumanos: {humans}\nBots:    {bots}```"),
            true,
        )
        .field(
            "📝 Canales",
            format!("```\nTexto: {text_channels}\nVoz:   {voice_channels}\nCat:   {categories}```"),
            true,
        )
        .field("🎭 Roles", format!("`{role_count}`"), true)
        .field("😀 Emojis", format!("`{emoji_count}`"), true)
        .field("🔒 Verificación", verification, true);
    if let Some(icon) = icon {
        embed = embed.thumbnail(icon);
    }
    if let Some(banner) = banner {
        embed = embed.image(banner);
    }
    responses::reply_embed(ctx, embed).await
}

/// Muestra información y estadísticas del bot
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 15,
    category = "Básicos",
    description_localized("es-ES", "Muestra información y estadísticas del bot")
)]
pub async fn botinfo(ctx: crate::discord::Context<'_>) -> Result<()> {
    let data = ctx.data();
    let bot_id = ctx.framework().bot_id();
    let bot_user = ctx
        .serenity_context()
        .http
        .get_current_user()
        .await
        .map_err(BotError::Discord)?;
    let guilds = ctx.cache().guilds().len();
    let users: u64 = ctx
        .cache()
        .guilds()
        .iter()
        .filter_map(|id| ctx.cache().guild(*id))
        .map(|g| g.member_count)
        .sum();
    let uptime = data.started_at.elapsed();
    let hours = uptime.as_secs() / 3600;
    let minutes = (uptime.as_secs() % 3600) / 60;
    let seconds = uptime.as_secs() % 60;
    let latency = ctx.ping().await.as_millis();

    let embed = responses::embed_colored("Información del bot", responses::PRIMARY_COLOR)
        .description(format!("**{}** - Bot moderno de Discord", bot_user.name))
        .thumbnail(bot_user.face())
        .field("🌐 Servidores", format!("`{guilds}`"), true)
        .field("👥 Usuarios", format!("`{users}`"), true)
        .field(
            "⚡ Comandos",
            format!("`{}`", ctx.framework().options.commands.len()),
            true,
        )
        .field(
            "⏳ Uptime",
            format!("`{hours}h {minutes}m {seconds}s`"),
            true,
        )
        .field("🦀 Rust", format!("`{}`", env!("CARGO_PKG_VERSION")), true)
        .field("🏓 Latencia", format!("`{latency}ms`"), true)
        .field("🔢 ID", format!("`{bot_id}`"), true);
    responses::reply_embed(ctx, embed).await
}

/// Marca tu estado como AFK con un motivo opcional
#[poise::command(
    slash_command,
    prefix_command,
    aliases("away"),
    user_cooldown = 15,
    category = "Básicos",
    description_localized("es-ES", "Marca tu estado como AFK con un motivo opcional")
)]
pub async fn afk(
    ctx: crate::discord::Context<'_>,
    #[description = "Motivo opcional de tu AFK"] #[description_localized("es-ES", "Motivo opcional de tu AFK")]
    #[rest]
    motivo: Option<String>,
) -> Result<()> {
    let reason = motivo
        .as_deref()
        .unwrap_or("AFK")
        .trim()
        .chars()
        .take(120)
        .collect::<String>();
    let set_message_id = match ctx {
        crate::discord::Context::Prefix(prefix) => Some(prefix.msg.id.get()),
        _ => None,
    };
    let since = chrono::Utc::now();

    ctx.data().afk.lock().unwrap().insert(
        ctx.author().id.get(),
        crate::app::AfkEntry {
            reason: reason.clone(),
            since,
            set_message_id,
        },
    );

    let embed = responses::embed_colored("😴 Ahora estás AFK", responses::colors::INFO)
        .description(format!("Motivo: **{reason}**"))
        .thumbnail(ctx.author().face())
        .footer(serenity::CreateEmbedFooter::new(format!(
            "Desde: {} | Te avisaré si te mencionan",
            since.format("%H:%M:%S")
        )));
    responses::reply_embed(ctx, embed).await
}

pub fn command_tree() -> Vec<poise::Command<Data, BotError>> {
    vec![
        ping(),
        avatar(),
        banner(),
        userinfo(),
        serverinfo(),
        botinfo(),
        afk(),
    ]
}
