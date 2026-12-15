use poise::serenity_prelude::{self as serenity, Mentionable};

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::persistence::relationships as rel;
use crate::persistence::repositories::ChannelConfigRepository;

async fn resolve_target(
    ctx: crate::discord::Context<'_>,
    member: Option<serenity::Member>,
) -> Result<Option<serenity::Member>> {
    if let Some(member) = member {
        return Ok(Some(member));
    }
    // Prefix reply support.
    if let crate::discord::Context::Prefix(prefix) = ctx {
        if let Some(message_id) = prefix
            .msg
            .message_reference
            .as_ref()
            .and_then(|reference| reference.message_id)
        {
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
    Ok(None)
}

async fn channel_allowed(ctx: crate::discord::Context<'_>, command: &str) -> Result<bool> {
    let channel_id = ctx.channel_id().get() as i64;
    let user_id = ctx.author().id.get() as i64;
    match ChannelConfigRepository::check_allowed(
        &ctx.data().pool,
        channel_id,
        "interaction",
        command,
        user_id,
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

async fn blocked(ctx: crate::discord::Context<'_>, target: &serenity::Member) -> Result<bool> {
    let (Some(guild_id),) = (ctx.guild_id(),) else {
        return Ok(false);
    };
    let author = ctx.author().id.get() as i64;
    let target_id = target.user.id.get() as i64;
    if rel::is_blocked(&ctx.data().pool, guild_id.get() as i64, author, target_id).await? {
        responses::reply_ephemeral(
            ctx,
            format!(
                "❌ Tienes bloqueadas las interacciones con {}.",
                target.mention()
            ),
        )
        .await?;
        return Ok(true);
    }
    if rel::is_blocked(&ctx.data().pool, guild_id.get() as i64, target_id, author).await? {
        responses::reply_ephemeral(
            ctx,
            format!(
                "❌ {} tiene bloqueadas las interacciones contigo.",
                target.mention()
            ),
        )
        .await?;
        return Ok(true);
    }
    Ok(false)
}

async fn send_proposal(
    ctx: crate::discord::Context<'_>,
    kind: &str,
    title: &str,
    emoji: &str,
    verb: &str,
    target: &serenity::Member,
) -> Result<()> {
    let author_id = ctx.author().id.get();
    let target_id = target.user.id.get();
    let buttons = vec![
        serenity::CreateButton::new(format!("{kind}:accept:{author_id}:{target_id}"))
            .label("Aceptar")
            .emoji(serenity::ReactionType::Unicode("✅".into()))
            .style(serenity::ButtonStyle::Secondary),
        serenity::CreateButton::new(format!("{kind}:reject:{author_id}:{target_id}"))
            .label("Rechazar")
            .emoji(serenity::ReactionType::Unicode("❌".into()))
            .style(serenity::ButtonStyle::Secondary),
    ];
    let embed = responses::embed_colored(title, responses::colors::LOVE).description(format!(
        "{emoji} **{}** quiere {verb} a **{}**!\n\n¿Qué responderás? 👀",
        ctx.author().name,
        target.display_name()
    ));
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(vec![serenity::CreateActionRow::Buttons(buttons)])
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

struct SimpleAction<'a> {
    category: &'a str,
    title_self: &'a str,
    title_other: &'a str,
    desc_self: &'a str,
    desc_other: &'a str,
    color: u32,
    footer: &'a str,
    require_target: bool,
}

async fn simple_action(
    ctx: crate::discord::Context<'_>,
    member: Option<serenity::Member>,
    action: SimpleAction<'_>,
) -> Result<()> {
    let channel_configured_actions = ["pat", "slap", "poke", "cuddle", "highfive", "tickle"];
    if channel_configured_actions.contains(&action.category)
        && !channel_allowed(ctx, action.category).await?
    {
        return Ok(());
    }
    let target = resolve_target(ctx, member).await?;
    if target.is_none() && action.require_target {
        let embed = responses::error_embed(
            "Falta mencionar usuario",
            format!(
                "Menciona a alguien o responde a su mensaje para usar `{}`.",
                action.category
            ),
        );
        return responses::reply_embed(ctx, embed).await;
    }
    if let Some(target) = &target {
        if target.user.id == ctx.author().id {
            // Self action; no block check.
        } else if blocked(ctx, target).await? {
            return Ok(());
        }
    }

    let gif = ctx.data().gifs.get(action.category).await?;
    let author = ctx.author().name.clone();
    let (title, description) = match &target {
        Some(target) if target.user.id == ctx.author().id => (
            action.title_self,
            action.desc_self.replace("{author}", &author),
        ),
        Some(target) => (
            action.title_other,
            action
                .desc_other
                .replace("{author}", &author)
                .replace("{target}", target.display_name()),
        ),
        None => (
            action.title_self,
            action.desc_self.replace("{author}", &author),
        ),
    };

    let mut embed = responses::embed_colored(title, action.color)
        .description(description)
        .image(gif);
    if !action.footer.is_empty() {
        embed = embed.footer(serenity::CreateEmbedFooter::new(action.footer));
    }
    responses::reply_embed(ctx, embed).await
}

macro_rules! simple_command {
    ($fn:ident, $name:literal, [$($alias:literal),*], $cooldown:expr, $desc:literal,
     $category:literal, $title_self:literal, $title_other:literal,
     $desc_self:literal, $desc_other:literal, $color:expr, $footer:literal,
     $require:expr) => {
        #[doc = $desc]
        #[poise::command(
            slash_command,
            prefix_command,
            aliases($($alias),*),
            user_cooldown = $cooldown,
            category = "Interacciones",
            description_localized("es-ES", $desc)
        )]
        pub async fn $fn(
            ctx: crate::discord::Context<'_>,
            #[description = "Usuario objetivo"] #[description_localized("es-ES", "Usuario objetivo")] usuario: Option<serenity::Member>,
        ) -> Result<()> {
            simple_action(
                ctx,
                usuario,
                SimpleAction {
                    category: $category,
                    title_self: $title_self,
                    title_other: $title_other,
                    desc_self: $desc_self,
                    desc_other: $desc_other,
                    color: $color,
                    footer: $footer,
                    require_target: $require,
                },
            )
            .await
        }
    };
}

// Commands with target required or optional, matching Python titles and text.
simple_command!(
    pat,
    "pat",
    ["acariciar"],
    15,
    "Acaricia la cabeza de alguien",
    "pat",
    "Auto-caricia",
    "¡Caricia!",
    "{author} se acaricia a sí mismo... 👋",
    "{author} acaricia la cabeza de {target}",
    responses::colors::PRIMARY,
    "",
    true
);
simple_command!(
    slap,
    "slap",
    ["cachetada"],
    15,
    "Le da una cachetada a alguien",
    "slap",
    "Auto-cachetada",
    "¡Cachetada!",
    "{author} se da una cachetada... ¡Auch!",
    "{author} le da una cachetada a {target}",
    responses::colors::WARNING,
    "",
    true
);
simple_command!(
    poke,
    "poke",
    ["picar"],
    15,
    "Pica a alguien para llamar su atención",
    "poke",
    "Auto-pique",
    "¡Pique!",
    "{author} se pica a sí mismo...",
    "{author} pica a {target}",
    responses::colors::INFO,
    "",
    true
);
simple_command!(
    cuddle,
    "cuddle",
    ["acurrucar", "mimar"],
    15,
    "Acurrúcate con alguien",
    "cuddle",
    "Auto-acurrucada",
    "¡Acurrucamiento!",
    "{author} se acurruca solo... 🫶",
    "{author} se acurruca con {target}",
    responses::colors::LOVE,
    "",
    true
);
simple_command!(
    highfive,
    "highfive",
    ["choca", "five"],
    15,
    "Choca los cinco con alguien",
    "highfive",
    "Auto-choque",
    "¡High Five!",
    "{author} intenta chocar los cinco consigo mismo... 🤦",
    "{author} choca los cinco con {target}",
    responses::colors::PRIMARY,
    "",
    true
);
simple_command!(
    tickle,
    "tickle",
    ["cosquillas"],
    15,
    "Hazle cosquillas a alguien",
    "tickle",
    "Auto-cosquillas",
    "¡Cosquillas!",
    "{author} se hace cosquillas a sí mismo... ¡Qué raro!",
    "{author} le hace cosquillas a {target}",
    responses::colors::PRIMARY,
    "",
    true
);
simple_command!(
    bite,
    "bite",
    ["morder"],
    10,
    "Muerde a alguien",
    "bite",
    "🧛 Auto-mordida",
    "🧛 Mordida",
    "{author} se muerde a sí mismo... ¡Ay!",
    "{author} muerde a {target}! 😵",
    responses::colors::DANGER,
    "¡Auch! 😤",
    true
);
simple_command!(
    punch,
    "punch",
    ["golpear", "puñetazo", "pegar"],
    10,
    "Golpea a alguien",
    "punch",
    "👊 Auto-puñetazo",
    "👊 Puñetazo",
    "{author} se golpea a sí mismo... ¡Ow!",
    "{author} golpea a {target}! 💥",
    responses::colors::DANGER,
    "¡Toma eso! 😤",
    true
);
simple_command!(
    lick,
    "lick",
    ["lamer"],
    10,
    "Lame a alguien",
    "lick",
    "👅 Auto-lamida",
    "👅 Lamida",
    "{author} se lame a sí mismo... ¡Qué raro!",
    "{author} lame a {target}! 😝",
    responses::colors::LOVE,
    "¡Asqueroso! 😖",
    true
);
simple_command!(
    dance,
    "dance",
    ["bailar"],
    10,
    "Baila",
    "dance",
    "💃 Bailando Solo",
    "💃 Bailando Juntos",
    "{author} está bailando! 🎵",
    "{author} y {target} bailan juntos! 🎵",
    responses::colors::LOVE,
    "¡Que ritmo! 🎶",
    false
);
simple_command!(
    handhold,
    "handhold",
    ["coger_mano", "agarrar_mano"],
    10,
    "Toma la mano de alguien",
    "handhold",
    "🤝 Auto-mano",
    "🤝 Tomar Mano",
    "{author} se toma su propia mano... ¡Triste!",
    "{author} toma la mano de {target}! 💕",
    responses::colors::LOVE,
    "¡Qué romántico! 💕",
    true
);
simple_command!(
    wink,
    "wink",
    ["guiñar"],
    10,
    "Guiña el ojo a alguien",
    "wink",
    "😉 Guiño",
    "😉 Guiño",
    "{author} guiña un ojo! 😉",
    "{author} le guiña un ojo a {target}! 😉",
    responses::colors::LOVE,
    "¡Ay, qué coqueto! 😊",
    false
);
simple_command!(
    smug,
    "smug",
    ["presumir"],
    10,
    "Muestra tu sonrisa presumida",
    "smug",
    "😏 Smug",
    "😏 Smug",
    "{author} tiene una sonrisa presumida! 😏",
    "{author} le sonríe de forma presumida a {target}! 😏",
    responses::colors::LOVE,
    "😏✨",
    false
);
simple_command!(
    laugh,
    "laugh",
    ["reir", "risada"],
    10,
    "Ríete",
    "laugh",
    "😆 Risotada",
    "😆 Riendo",
    "{author} ¡se está riendo a carcajadas! 🤣",
    "{author} y {target} se están riendo! 😂",
    responses::colors::LOVE,
    "¡Jajaja! 😆",
    false
);
simple_command!(
    smile,
    "smile",
    ["sonreir", "sonrisa"],
    10,
    "Sonríe",
    "smile",
    "😊 Sonrisa Cálida",
    "😊 Sonrisa",
    "{author} sonríe calurosamente! 😊",
    "{author} le sonríe calurosamente a {target}! 😊",
    responses::colors::LOVE,
    "¡Qué linda sonrisa! 😊",
    false
);
simple_command!(
    happy,
    "happy",
    ["feliz", "alegre"],
    10,
    "Muestra que estás feliz",
    "happy",
    "😄 ¡Feliz!",
    "😄 Feliz",
    "{author} está muy feliz! 😄",
    "{author} está feliz por {target}! 😄",
    responses::colors::LOVE,
    "¡Qué alegría! 😄",
    false
);
simple_command!(
    cry,
    "cry",
    ["llorar", "triste"],
    10,
    "Llora",
    "cry",
    "😭 Llorando",
    "😭 Llorando",
    "{author} está llorando... 😭",
    "{author} llora por {target}... 😭",
    responses::colors::DANGER,
    "😭💔",
    false
);
simple_command!(
    blush,
    "blush",
    ["rubor", "vergüenza"],
    10,
    "Sonrojarse",
    "blush",
    "😳 Sonrojada",
    "😳 Sonrojada",
    "{author} se está sonrojando... 😳",
    "{author} se sonroja por {target}! 😳",
    responses::colors::WARNING,
    "😳💕",
    false
);
simple_command!(
    wave,
    "wave",
    ["saludar", "adios"],
    10,
    "Saluda",
    "wave",
    "👋 Saludando",
    "👋 Saludo",
    "{author} saluda alegremente! 👋",
    "{author} le saluda a {target}! 👋",
    responses::colors::PRIMARY,
    "¡Hola! 👋",
    false
);
simple_command!(
    celebrate,
    "celebrate",
    ["festejar", "fiesta"],
    10,
    "Celebra",
    "celebrate",
    "🎉 ¡Celebrando!",
    "🎉 Celebración",
    "{author} está celebrando! 🎉",
    "{author} y {target} ¡están celebrando! 🎉",
    responses::colors::LOVE,
    "¡Felicidades! 🎉",
    false
);
simple_command!(
    thumbsup,
    "thumbsup",
    ["bien", "ok", "aprobado"],
    10,
    "Pulgar arriba",
    "thumbsup",
    "👍 ¡Bien!",
    "👍 ¡Excelente!",
    "{author} aprueba! 👍",
    "{author} aprueba a {target}! 👍",
    responses::colors::PRIMARY,
    "¡Aprobado! 👍",
    false
);
simple_command!(
    confused,
    "confused",
    ["confundido", "dudoso"],
    10,
    "Muestra confusión",
    "confused",
    "😕 Confundido",
    "😕 Confundido",
    "{author} está confundido... 😕",
    "{author} está confundido por {target}... 😕",
    responses::colors::WARNING,
    "😕❓",
    false
);
simple_command!(
    stare,
    "stare",
    ["mirada", "observar"],
    10,
    "Mira fijamente",
    "stare",
    "👀 Auto-mirada",
    "👀 Mirada Fija",
    "{author} se mira a sí mismo fijamente... 👀",
    "{author} mira fijamente a {target}! 👀",
    responses::colors::PRIMARY,
    "👀...",
    true
);
simple_command!(
    carino,
    "carino",
    ["afecto"],
    10,
    "Demuestra cariño",
    "love",
    "💕 Auto-cariño",
    "💕 ¡Cariño!",
    "{author} se da cariño a sí mismo! 💕",
    "{author} muestra cariño a {target}! 💕",
    responses::colors::LOVE,
    "💕💕💕",
    true
);
simple_command!(
    angrystare,
    "angrystare",
    ["furiosa", "enojada"],
    10,
    "Mirada furiosa",
    "angrystare",
    "😠 Auto-mirada furiosa",
    "😠 ¡Mirada Furiosa!",
    "{author} se mira a sí mismo con furia... 😠",
    "{author} le lanza una mirada furiosa a {target}! 😠",
    responses::colors::DANGER,
    "😠👿",
    true
);

/// Bloquea interacciones de un usuario
#[poise::command(
    slash_command,
    prefix_command,
    aliases("block"),
    category = "Interacciones",
    description_localized("es-ES", "Bloquea interacciones de un usuario")
)]
pub async fn bloquear(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario a bloquear"] #[description_localized("es-ES", "Usuario a bloquear")] usuario: Option<serenity::Member>,
) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_ephemeral(ctx, "❌ Debes mencionar a un usuario para bloquear.")
            .await;
    };
    if target.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ No puedes bloquearte a ti mismo.").await;
    }
    if target.user.bot {
        return responses::reply_ephemeral(ctx, "❌ No puedes usar este comando con bots.").await;
    }
    let added = rel::block_user(
        &ctx.data().pool,
        guild_id.get() as i64,
        ctx.author().id.get() as i64,
        target.user.id.get() as i64,
    )
    .await?;
    if !added {
        return responses::reply_ephemeral(
            ctx,
            format!(
                "ℹ️ {} ya estaba bloqueado para interacciones.",
                target.mention()
            ),
        )
        .await;
    }
    responses::reply_ephemeral(
        ctx,
        format!(
            "✅ Has bloqueado las interacciones con {}.",
            target.mention()
        ),
    )
    .await
}

/// Desbloquea interacciones de un usuario
#[poise::command(
    slash_command,
    prefix_command,
    aliases("unblock"),
    category = "Interacciones",
    description_localized("es-ES", "Desbloquea interacciones de un usuario")
)]
pub async fn desbloquear(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario a desbloquear"] #[description_localized("es-ES", "Usuario a desbloquear")] usuario: Option<serenity::Member>,
) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_ephemeral(
            ctx,
            "❌ Debes mencionar a un usuario para desbloquear.",
        )
        .await;
    };
    let removed = rel::unblock_user(
        &ctx.data().pool,
        guild_id.get() as i64,
        ctx.author().id.get() as i64,
        target.user.id.get() as i64,
    )
    .await?;
    if !removed {
        return responses::reply_ephemeral(
            ctx,
            format!(
                "ℹ️ {} no estaba bloqueado para interacciones.",
                target.mention()
            ),
        )
        .await;
    }
    responses::reply_ephemeral(
        ctx,
        format!(
            "✅ Has desbloqueado las interacciones con {}.",
            target.mention()
        ),
    )
    .await
}

pub async fn blocklist_embed(
    data: &Data,
    guild_id: serenity::GuildId,
    owner_id: u64,
    page: usize,
) -> Result<serenity::CreateEmbed> {
    let blocks = rel::list_blocks(&data.pool, guild_id.get() as i64, owner_id as i64).await?;
    let page_size = 10;
    let page_count = blocks.len().div_ceil(page_size).max(1);
    let page = page.min(page_count - 1);
    let start = page * page_size;
    let end = (start + page_size).min(blocks.len());

    let mut description = String::new();
    let mut lines = Vec::new();
    for entry in &blocks[start..end] {
        let timestamp = entry
            .created_at
            .map(|t| format!("<t:{}:F>", t.and_utc().timestamp()))
            .unwrap_or_else(|| "Desconocido".into());
        lines.push(format!(
            "• <@{}> | Usuario {}\n  Bloqueado: {timestamp}",
            entry.blocked_user_id, entry.blocked_user_id
        ));
    }
    description.push_str(&lines.join("\n\n"));
    if !description.is_empty() {
        description.push_str("\n\n");
    }
    description.push_str(&format!(
        "Total: **{}** · Página: **{}/{}**",
        blocks.len(),
        page + 1,
        page_count
    ));

    Ok(
        responses::embed_colored("🚫 Lista de Bloqueos", responses::colors::WARNING)
            .description(description)
            .field(
                "Acción rápida",
                "Usa `/desbloquear @usuario` para quitar un bloqueo.",
                false,
            ),
    )
}

pub fn blocklist_components(
    page: usize,
    total: usize,
    owner_id: u64,
) -> Vec<serenity::CreateActionRow> {
    let page_count = total.div_ceil(10).max(1);
    if page_count <= 1 {
        return Vec::new();
    }
    vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(format!("blocklist:{}:{owner_id}", page.saturating_sub(1)))
            .label("Anterior")
            .emoji(serenity::ReactionType::Unicode("⬅️".into()))
            .style(serenity::ButtonStyle::Secondary)
            .disabled(page == 0),
        serenity::CreateButton::new(format!(
            "blocklist:{}:{owner_id}",
            (page + 1).min(page_count - 1)
        ))
        .label("Siguiente")
        .emoji(serenity::ReactionType::Unicode("➡️".into()))
        .style(serenity::ButtonStyle::Secondary)
        .disabled(page + 1 >= page_count),
    ])]
}

/// Muestra tu lista de bloqueos
#[poise::command(
    slash_command,
    prefix_command,
    aliases("blocklist", "lista_bloqueos"),
    category = "Interacciones",
    description_localized("es-ES", "Muestra tu lista de bloqueos")
)]
pub async fn bloqueados(ctx: crate::discord::Context<'_>) -> Result<()> {
    let Some(guild_id) = ctx.guild_id() else {
        return responses::reply_ephemeral(ctx, "❌ Solo funciona en servidores.").await;
    };
    let owner = ctx.author().id.get();
    let blocks = rel::list_blocks(&ctx.data().pool, guild_id.get() as i64, owner as i64).await?;
    if blocks.is_empty() {
        let embed = responses::embed_colored("📭 Lista de Bloqueos", responses::colors::INFO)
            .description("No tienes ningún usuario bloqueado para interacciones.");
        return responses::reply_embed(ctx, embed).await;
    }
    let embed = blocklist_embed(ctx.data(), guild_id, owner, 0).await?;
    let components = blocklist_components(0, blocks.len(), owner);
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(components)
        .ephemeral(false);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

/// Abraza a alguien con un GIF tierno
#[poise::command(
    slash_command,
    prefix_command,
    aliases("abrazo", "abrazar"),
    user_cooldown = 15,
    category = "Interacciones",
    description_localized("es-ES", "Abraza a alguien con un GIF tierno")
)]
pub async fn hug(
    ctx: crate::discord::Context<'_>,
    #[description = "La persona a quien quieres abrazar"] #[description_localized("es-ES", "La persona a quien quieres abrazar")] usuario: Option<
        serenity::Member,
    >,
) -> Result<()> {
    if !channel_allowed(ctx, "hug").await? {
        return Ok(());
    }
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Falta mencionar usuario",
                "Menciona a alguien o responde a su mensaje para abrazarlo.",
            ),
        )
        .await;
    };
    if target.user.id == ctx.author().id {
        let gif = ctx.data().gifs.get("hug").await?;
        let embed = responses::embed_colored("🤗 Autoabrazo", responses::colors::LOVE)
            .description(format!(
                "🤗 {} se abraza a sí mismo... ¡Amor propio! 💕",
                ctx.author().mention()
            ))
            .image(gif);
        return responses::reply_embed(ctx, embed).await;
    }
    if blocked(ctx, &target).await? {
        return Ok(());
    }
    send_proposal(
        ctx,
        "hug",
        "🤗 Propuesta de Abrazo",
        "🤗",
        "abrazar",
        &target,
    )
    .await
}

/// Besa a alguien con un GIF romántico
#[poise::command(
    slash_command,
    prefix_command,
    aliases("beso", "besar"),
    user_cooldown = 8,
    category = "Interacciones",
    description_localized("es-ES", "Besa a alguien con un GIF romántico")
)]
pub async fn kiss(
    ctx: crate::discord::Context<'_>,
    #[description = "La persona a quien quieres besar"] #[description_localized("es-ES", "La persona a quien quieres besar")] usuario: Option<
        serenity::Member,
    >,
) -> Result<()> {
    if !channel_allowed(ctx, "kiss").await? {
        return Ok(());
    }
    let Some(target) = resolve_target(ctx, usuario).await? else {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Falta mencionar usuario",
                "Menciona a alguien o responde a su mensaje para besarlo.",
            ),
        )
        .await;
    };
    if target.user.id == ctx.author().id {
        let gif = ctx.data().gifs.get("kiss").await?;
        let embed = responses::embed_colored("💋 Auto-beso", responses::colors::LOVE)
            .description(format!(
                "💋 {} se besa a sí mismo... ¡Amor propio! 💕",
                ctx.author().mention()
            ))
            .image(gif);
        return responses::reply_embed(ctx, embed).await;
    }
    if blocked(ctx, &target).await? {
        return Ok(());
    }
    send_proposal(ctx, "kiss", "💋 Propuesta de Beso", "💋", "besar", &target).await
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![
        bloquear(),
        desbloquear(),
        bloqueados(),
        hug(),
        kiss(),
        pat(),
        slap(),
        poke(),
        cuddle(),
        highfive(),
        tickle(),
        bite(),
        punch(),
        lick(),
        dance(),
        handhold(),
        wink(),
        smug(),
        laugh(),
        smile(),
        happy(),
        cry(),
        blush(),
        wave(),
        celebrate(),
        thumbsup(),
        confused(),
        stare(),
        carino(),
        angrystare(),
    ]
}
