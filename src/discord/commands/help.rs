use poise::serenity_prelude as serenity;

use crate::app::Data;
use crate::discord::responses;
use crate::error::Result;

const CATEGORIES: &[(&str, &str)] = &[
    ("inicio", "Inicio"),
    ("basicos", "Básicos"),
    ("moderacion", "Moderación"),
    ("diversion", "Diversión"),
    ("interacciones", "Interacciones"),
    ("pareja", "Pareja"),
    ("config", "Configuración"),
    ("honeypot", "Honeypot"),
    ("spotify", "Spotify"),
    ("staff", "Staff"),
];

pub fn help_page_count(category: &str) -> usize {
    if category == "interacciones" {
        2
    } else {
        1
    }
}

pub fn help_components(
    category: &str,
    page: usize,
    requester_id: u64,
    admin: bool,
    staff: bool,
) -> Vec<serenity::CreateActionRow> {
    let options = CATEGORIES
        .iter()
        .filter(|(value, _)| match *value {
            "moderacion" | "config" | "honeypot" => admin,
            "staff" => staff || admin,
            _ => true,
        })
        .map(|(value, label)| serenity::CreateSelectMenuOption::new(*label, *value))
        .collect();
    let select = serenity::CreateSelectMenu::new(
        format!("help:category:{requester_id}"),
        serenity::CreateSelectMenuKind::String { options },
    )
    .placeholder("Selecciona una categoría");
    let mut rows = vec![serenity::CreateActionRow::SelectMenu(select)];
    if help_page_count(category) > 1 {
        let page_count = help_page_count(category);
        rows.push(serenity::CreateActionRow::Buttons(vec![
            serenity::CreateButton::new(format!("help:page:prev:{category}:{page}:{requester_id}"))
                .label("Anterior")
                .emoji(serenity::ReactionType::Unicode("⬅️".into()))
                .style(serenity::ButtonStyle::Secondary)
                .disabled(page == 0),
            serenity::CreateButton::new(format!("help:page:next:{category}:{page}:{requester_id}"))
                .label("Siguiente")
                .emoji(serenity::ReactionType::Unicode("➡️".into()))
                .style(serenity::ButtonStyle::Secondary)
                .disabled(page + 1 >= page_count),
        ]));
    }
    rows
}

pub fn help_embed(
    category: &str,
    command_count: usize,
    latency: u128,
    staff: bool,
) -> serenity::CreateEmbed {
    help_embed_page(category, command_count, latency, staff, 0)
}

/// Reads the stats snapshot from the embed produced when `/help` was invoked,
/// so pagination keeps the same numbers instead of showing zeroes.
pub fn stats_from_embed(embed: &serenity::Embed) -> Option<(usize, u128)> {
    let value = embed
        .fields
        .iter()
        .find(|field| field.name == "ℹ️ Estadísticas")?
        .value
        .as_str();
    let commands = value
        .split("Comandos: ")
        .nth(1)?
        .split('\n')
        .next()?
        .trim()
        .parse::<usize>()
        .ok()?;
    let latency = value
        .split("Latencia: ")
        .nth(1)?
        .split("ms")
        .next()?
        .trim()
        .parse::<u128>()
        .ok()?;
    Some((commands, latency))
}

pub fn help_embed_page(
    category: &str,
    command_count: usize,
    latency: u128,
    staff: bool,
    page: usize,
) -> serenity::CreateEmbed {
    match category {
        "basicos" => commands_embed(
            "📚 Comandos Básicos",
            responses::colors::INFO,
            &[
                ("🏓 ping", "Muestra la latencia del bot", "/ping o w.ping"),
                ("🖼️ avatar", "Muestra el avatar de un usuario", "/avatar [usuario]"),
                ("🎨 banner", "Muestra el banner de un usuario", "/banner [usuario]"),
                ("👤 userinfo", "Información detallada del usuario", "/userinfo [usuario]"),
                ("🌐 serverinfo", "Estadísticas del servidor", "/serverinfo"),
                ("🤖 botinfo", "Información del bot", "/botinfo"),
                ("😴 afk", "Marca tu estado AFK", "/afk [motivo]"),
            ],
        ),
        "moderacion" => commands_embed(
            "🛡️ Comandos de Moderación",
            responses::colors::WARNING,
            &[
                ("🗑️ clear", "Borra entre 1 y 100 mensajes", "/clear <cantidad>"),
                ("🔇 timeout", "Silencia temporalmente a un miembro", "/timeout <miembro> <minutos> [razón]"),
                ("🔊 untimeout", "Quita el silencio", "/untimeout <miembro>"),
                ("⚠️ adwarn", "Advierte a un usuario cercano al ban", "/adwarn <usuario> [razón]"),
            ],
        ),
        "diversion" => commands_embed(
            "🎮 Comandos de Diversión",
            responses::colors::SUCCESS,
            &[
                ("🎲 dado", "Lanza un dado de 2-100 caras", "/dado [lados]"),
                ("🎱 8ball", "Bola mágica 8", "/8ball <pregunta>"),
                ("🪙 moneda", "Cara o cruz", "/moneda"),
                ("🤔 elegir", "Elige entre opciones", "/elegir <op1> <op2> [op3-5]"),
                ("📊 porcentaje", "Porcentaje aleatorio", "/porcentaje <cosa>"),
                ("💕 ship", "Compatibilidad con imagen", "/ship [@persona1] [@persona2]"),
                ("⭕ tictactoe", "3 en raya", "/tictactoe <oponente>"),
                ("✊ rps", "Piedra, papel o tijera", "/rps <elección>"),
                ("🥊 rps_reto", "Reta a otro usuario a PPT", "/rps_reto <oponente> <jugada>"),
                ("🎲 adivina", "Adivina el número", "/adivina"),
                ("👥 adivina_chat", "Adivina el número entre todos", "/adivina_chat [rondas]"),
                ("🎪 ahorcado", "Juego del ahorcado", "/ahorcado"),
                ("👥 ahorcado_chat", "Ahorcado en grupo", "/ahorcado_chat"),
                ("🔤 palabra", "Adivina la palabra", "/palabra"),
                ("👥 palabra_chat", "Adivina palabras en el chat", "/palabra_chat [rondas]"),
                ("🎯 verdad_reto", "Verdad o reto", "/verdad_reto [@usuario] [verdad|reto]"),
                ("🧠 trivia", "Trivia general en grupo", "/trivia"),
                ("🃏 uno", "UNO simplificado a dos jugadores", "/uno <oponente>"),
                ("🎭 meme", "Meme aleatorio", "/meme"),
            ],
        ),
        "interacciones" if page == 0 => commands_embed(
            "💕 Comandos de Interacción (1/2)",
            responses::colors::LOVE,
            &[
                ("🤗 hug", "Abraza con GIF", "/hug <usuario>"),
                ("💋 kiss", "Besa con racha diaria", "/kiss <usuario>"),
                ("🫳 pat", "Acaricia", "/pat <usuario>"),
                ("👋 slap", "Cachetada", "/slap <usuario>"),
                ("👉 poke", "Pica", "/poke <usuario>"),
                ("🫂 cuddle", "Acurrucarse", "/cuddle <usuario>"),
                ("✋ highfive", "Choca los cinco", "/highfive <usuario>"),
                ("🤣 tickle", "Cosquillas", "/tickle <usuario>"),
                ("🧛 bite", "Muerde", "/bite <usuario>"),
                ("👊 punch", "Golpea", "/punch <usuario>"),
                ("👅 lick", "Lame", "/lick <usuario>"),
                ("💃 dance", "Baila", "/dance [usuario]"),
                ("🤝 handhold", "Toma la mano", "/handhold <usuario>"),
                ("😉 wink", "Guiña", "/wink [usuario]"),
                ("😏 smug", "Presumir", "/smug [usuario]"),
            ],
        ),
        "interacciones" => commands_embed(
            "💕 Comandos de Interacción (2/2)",
            responses::colors::LOVE,
            &[
                ("😆 laugh", "Ríe", "/laugh [usuario]"),
                ("😊 smile", "Sonríe", "/smile [usuario]"),
                ("😄 happy", "Felicidad", "/happy [usuario]"),
                ("😭 cry", "Llora", "/cry [usuario]"),
                ("😳 blush", "Sonrójate", "/blush [usuario]"),
                ("👋 wave", "Saluda", "/wave [usuario]"),
                ("🎉 celebrate", "Celebra", "/celebrate [usuario]"),
                ("👍 thumbsup", "Pulgar arriba", "/thumbsup [usuario]"),
                ("😕 confused", "Confusión", "/confused [usuario]"),
                ("👀 stare", "Mira fijamente", "/stare <usuario>"),
                ("💕 carino", "Demuestra cariño", "/carino <usuario>"),
                ("😠 angrystare", "Mirada furiosa", "/angrystare <usuario>"),
                ("🚫 bloquear", "Bloquea interacciones", "/bloquear [usuario]"),
                ("🚫 desbloquear", "Desbloquea interacciones", "/desbloquear [usuario]"),
                ("📋 bloqueados", "Lista de bloqueos", "/bloqueados"),
            ],
        ),
        "pareja" => commands_embed(
            "💍 Comandos de Pareja",
            responses::colors::LOVE,
            &[
                ("💍 casamiento", "Estado y formalización", "/casamiento [usuario]"),
                ("💕 pareja", "Resumen de pareja", "/pareja [usuario]"),
                ("💔 divorcio", "Disuelve el casamiento", "/divorcio [usuario]"),
                ("🔄 recuperar", "Recupera 1 día de racha (3/mes)", "/recuperar [usuario]"),
                ("👤 perfil", "Perfil de pareja", "/perfil [usuario]"),
                ("💖 frase", "Frase de amor", "/frase <texto>"),
                ("📷 ig", "Instagram", "/ig <usuario>"),
            ],
        ),
        "config" => commands_embed(
            "⚙️ Comandos de Configuración",
            responses::colors::WARNING,
            &[
                ("📝 channel_config", "Configura comandos por canal", "/channel_config [canal]"),
                ("🛡️ staff config_roles", "Roles de staff", "/staff config_roles <acción> [rol]"),
                ("🎫 staff config_tickets", "Categorías de tickets", "/staff config_tickets <acción> [id]"),
            ],
        ),
        "honeypot" => commands_embed(
            "🍯 Sistema Honeypot",
            responses::colors::WARNING,
            &[
                ("🍯 honeypot", "Gestiona canales honeypot anti-spam", "/honeypot"),
                ("➕ create", "Crea una honeypot (softban por defecto)", "/honeypot create <canal> [dias]"),
                ("🔧 edit", "Cambia la acción de una honeypot", "/honeypot edit ban|softban|timeout|role"),
                ("📋 list", "Lista las honeypots del servidor", "/honeypot list"),
                ("ℹ️ info", "Muestra la configuración de una honeypot", "/honeypot info <canal>"),
                ("🗑️ delete", "Elimina una honeypot", "/honeypot delete <canal>"),
                ("🧹 delete_all", "Elimina todas las honeypots", "/honeypot delete_all"),
                ("🔗 appeal", "Configura el enlace de apelación", "/honeypot appeal <url>"),
                ("📝 logging set", "Configura canal o rol de logs", "/logging set channel|role"),
                ("🚫 logging remove", "Quita canal o rol de logs", "/logging remove channel|role"),
            ],
        ),
        "spotify" => commands_embed(
            "🎵 Comandos de Spotify",
            responses::colors::INFO,
            &[
                ("🔗 conectar", "Vincula tu cuenta", "/spotify conectar"),
                ("✅ completar", "Finaliza OAuth", "/spotify completar <code> <state>"),
                ("🧾 status", "Estado de conexión", "/spotify status"),
                ("⛔ desconectar", "Elimina la vinculación", "/spotify desconectar"),
                ("▶️ play", "Reproduce una búsqueda", "/spotify play [búsqueda] o /sp <búsqueda>"),
                ("⏸️ pause", "Pausa", "/spotify pause"),
                ("⏯️ resume", "Reanuda", "/spotify resume"),
                ("⏭️ siguiente", "Siguiente pista", "/spotify siguiente"),
                ("⏮️ prev", "Pista anterior", "/spotify prev"),
                ("🔊 volume", "Volumen 0-100", "/spotify volume <0-100>"),
                ("🔎 search", "Busca canciones", "/spotify search <búsqueda>"),
                ("➕ queue", "Añade a la cola", "/spotify queue <búsqueda>"),
                ("📁 playlist", "Reproduce playlist", "/spotify playlist <nombre/link>"),
                ("🔀 shuffle", "Aleatorio on/off", "/spotify shuffle <on/off>"),
                ("🔁 repeat", "Repetición off/track/context", "/spotify repeat <modo>"),
                ("🔐 whitelist", "Gestión de whitelist (owner)", "/spotify whitelist add/remove/list"),
            ],
        ),
        "staff" => {
            if !staff {
                responses::error_embed("Sin permisos", "Solo el staff puede ver esta sección.")
            } else {
                commands_embed(
                    "📊 Sistema de Staff",
                    responses::colors::INFO,
                    &[
                        ("📊 metrics", "Métricas de un staff", "/staff metrics <usuario> [días]"),
                        ("🏆 leaderboard", "Ranking del staff", "/staff leaderboard <métrica> [días]"),
                        ("⏳ pending", "Comandos pendientes de reporte", "/staff pending"),
                        ("📋 reports", "Historial de reportes", "/staff reports [usuario] [días]"),
                        ("📈 summary", "Resumen general", "/staff summary [días]"),
                        ("⚙️ config_*", "Configuración del sistema", "/staff config_roles|config_channel|..."),
                        ("🗑️ clear_stats", "Limpia estadísticas", "/staff clear_stats <usuario>"),
                    ],
                )
            }
        }
        _ => responses::embed_colored("🌟 Centro de Ayuda - WestBot", responses::PRIMARY_COLOR)
            .description(
                "¡Hola! Soy **WestBot**.\n\n• **Slash:** `/comando`\n• **Prefijo:** `w.comando`\n\nSelecciona una categoría para ver los comandos.",
            )
            .field(
                "ℹ️ Estadísticas",
                format!("```yaml\nComandos: {command_count}\nLatencia: {latency}ms\n```"),
                false,
            )
            .field(
                "Categorías",
                "📚 Básicos · 🛡️ Moderación · 🎮 Diversión · 🎵 Spotify\n💕 Interacciones · 💍 Pareja · ⚙️ Configuración · 🍯 Honeypot",
                false,
            ),
    }
}

fn commands_embed(
    title: &str,
    color: u32,
    commands: &[(&str, &str, &str)],
) -> serenity::CreateEmbed {
    let mut embed = responses::embed_colored(title, color);
    for (name, description, usage) in commands {
        embed = embed.field(
            *name,
            format!("**Descripción:** {description}\n**Uso:** `{usage}`"),
            false,
        );
    }
    embed
}

/// Muestra la lista de comandos con menú interactivo
#[poise::command(
    slash_command,
    prefix_command,
    aliases("ayuda"),
    user_cooldown = 20,
    category = "Ayuda",
    description_localized("es-ES", "Muestra la lista de comandos con menú interactivo")
)]
pub async fn help(ctx: crate::discord::Context<'_>) -> Result<()> {
    let data = ctx.data();
    let latency = ctx.ping().await.as_millis();
    let staff_roles = crate::persistence::staff::config_i64_list(&data.pool, "staff_roles")
        .await
        .unwrap_or_default();
    let staff = if let Some(member) = ctx.author_member().await {
        member
            .roles
            .iter()
            .any(|r| staff_roles.contains(&(r.get() as i64)))
    } else {
        false
    };
    let admin = if let (Some(guild_id), Some(member)) = (ctx.guild_id(), ctx.author_member().await)
    {
        ctx.cache()
            .guild(guild_id)
            .and_then(|guild| {
                guild
                    .channels
                    .get(&ctx.channel_id())
                    .map(|channel| guild.user_permissions_in(channel, &member).administrator())
            })
            .unwrap_or(false)
    } else {
        false
    };
    let embed = help_embed(
        "inicio",
        ctx.framework().options.commands.len(),
        latency,
        staff || admin,
    );
    let components = help_components("inicio", 0, ctx.author().id.get(), admin, staff);
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(components)
        .ephemeral(false);
    ctx.send(reply)
        .await
        .map_err(crate::error::BotError::Discord)?;
    Ok(())
}

/// Muestra el enlace a la política de privacidad
#[poise::command(
    slash_command,
    prefix_command,
    user_cooldown = 20,
    category = "Ayuda",
    description_localized("es-ES", "Muestra el enlace a la política de privacidad")
)]
pub async fn privacidad(ctx: crate::discord::Context<'_>) -> Result<()> {
    let url = ctx.data().config.privacy_policy_url.clone();
    let embed = responses::embed_colored("🔒 Política de Privacidad", responses::colors::INFO)
        .description(
            "WestBot solo almacena los datos estrictamente necesarios para las funciones que cada servidor habilita.\n\n\
             • No vendemos ni compartimos datos.\n\
             • No usamos analítica, publicidad ni rastreo.\n\
             • No usamos datos para entrenamiento de IA.\n\
             • Los datos se pueden borrar a petición.",
        )
        .field("📄 Documento completo", format!("[Leer la política]({url})"), false)
        .footer(serenity::CreateEmbedFooter::new(url));
    responses::reply_embed(ctx, embed).await
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![help(), privacidad()]
}
