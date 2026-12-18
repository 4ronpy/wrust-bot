use std::time::Duration;

use poise::serenity_prelude::{self as serenity, Mentionable};
use rand::Rng;

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::integrations::images;
use crate::persistence::repositories::ChannelConfigRepository;

const MEMES: &[&str] = &[
    "https://cdn.discordapp.com/attachments/1350656359649120276/1357560261334269963/image.png",
    "https://cdn.discordapp.com/attachments/956751315046920272/1431010734288142336/aa0l82.png",
    "https://cdn.discordapp.com/attachments/956751315046920272/1431010172729426112/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440252426752884827/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440238798914064424/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440235859285905489/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440234241722941562/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440233409057259600/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440233326844575806/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1437666151558811790/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440232513703514223/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440080524457676880/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1440080330504798208/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1437668280163897394/20251021_194826.jpg",
    "https://media.discordapp.net/attachments/956751315046920272/1437667112230588518/Screenshot_20251101_211321.jpg",
    "https://media.discordapp.net/attachments/956751315046920272/1437654770759372940/image-7.png",
    "https://media.discordapp.net/attachments/956751315046920272/1392632953548312746/image0.jpg",
    "https://media.discordapp.net/attachments/956751315046920272/1377487643188658196/9viwqz.png",
    "https://media.discordapp.net/attachments/956751315046920272/1378090846460579881/makeitmeme_tr37z.jpg",
    "https://media.discordapp.net/attachments/956751315046920272/1372093376341606450/IMG-20250503-WA0000.jpg",
    "https://media.discordapp.net/attachments/956751315046920272/1364345442866954350/IMG_2421.png",
    "https://media.discordapp.net/attachments/956751315046920272/1361170210609954887/image.png",
    "https://media.discordapp.net/attachments/956751315046920272/1358549830334546101/Screenshot_2024-12-06.png",
    "https://media.discordapp.net/attachments/956752025436172290/1428207185204215919/20251015_192516.jpg",
    "https://media.discordapp.net/attachments/956752025436172290/1426390055433535589/Screenshot_20251010-210330_1.png",
    "https://media.discordapp.net/attachments/956752025436172290/1422899847383613441/IMG_7377.jpg",
    "https://media.discordapp.net/attachments/956752025436172290/1422317615002423416/20250929_132149.jpg",
    "https://media.discordapp.net/attachments/956752025436172290/1417290386631561297/IMG_1260.png",
    "https://media.discordapp.net/attachments/956752025436172290/1411793057992544406/FB_IMG_1756663018637.jpg",
    "https://media.discordapp.net/attachments/956752025436172290/1399910918791499817/Screenshot_20250421-2333492.png",
    "https://media.discordapp.net/attachments/956752025436172290/1399092005455528199/IMG-20250726-WA0033.jpg",
    "https://media.discordapp.net/attachments/956752025436172290/1398898622258614384/FB_IMG_1753590598430.jpg",
    "https://media.discordapp.net/attachments/956752025436172290/1398831255369289859/Gw0uCbRXgAArqrV.png",
    "https://media.discordapp.net/attachments/1389768266800562299/1425692573338697809/image.png",
];

async fn channel_allowed(ctx: crate::discord::Context<'_>, command: &str) -> Result<bool> {
    match ChannelConfigRepository::check_allowed(
        &ctx.data().pool,
        ctx.channel_id().get() as i64,
        "fun",
        command,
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

fn forbidden(text: &str) -> bool {
    let lower = text.to_lowercase();
    ["@everyone", "@here", "discord.gg/", "http://", "https://"]
        .iter()
        .any(|word| lower.contains(word))
}

/// Lanza un dado con el número de lados especificado
#[poise::command(
    slash_command,
    prefix_command,
    aliases("roll", "dice", "tirar"),
    user_cooldown = 10,
    category = "Diversión",
    description_localized("es-ES", "Lanza un dado con el número de lados especificado")
)]
pub async fn dado(
    ctx: crate::discord::Context<'_>,
    #[description = "Número de lados (2-100)"] #[description_localized("es-ES", "Número de lados (2-100)")] lados: Option<i64>,
) -> Result<()> {
    if !channel_allowed(ctx, "dado").await? {
        return Ok(());
    }
    let sides = lados.unwrap_or(6);
    if !(2..=100).contains(&sides) {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Lados inválidos",
                "El dado debe tener entre 2 y 100 lados (número entero).",
            ),
        )
        .await;
    }
    let result = rand::thread_rng().gen_range(1..=sides);
    let embed = responses::embed_colored("Lanzamiento de dado", responses::PRIMARY_COLOR)
        .description(format!("🎲 Lanzaste un dado de **{sides}** lados"))
        .field("⭐ Resultado", format!("**{result}**"), false);
    responses::reply_embed(ctx, embed).await
}

/// Pregúntale algo a la bola mágica 8
#[poise::command(
    rename = "8ball",
    slash_command,
    prefix_command,
    aliases("bola8", "magic8"),
    user_cooldown = 10,
    category = "Diversión",
    description_localized("es-ES", "Pregúntale algo a la bola mágica 8")
)]
pub async fn eight_ball(
    ctx: crate::discord::Context<'_>,
    #[description = "Tu pregunta"] #[description_localized("es-ES", "Tu pregunta")]
    #[rest]
    pregunta: String,
) -> Result<()> {
    let pregunta = pregunta.trim().to_string();
    if pregunta.is_empty() {
        return responses::reply_embed(
            ctx,
            responses::error_embed("Pregunta vacía", "Debes hacer una pregunta."),
        )
        .await;
    }
    if pregunta.chars().count() > 300 {
        return responses::reply_embed(
            ctx,
            responses::error_embed("Pregunta muy larga", "Máximo 300 caracteres."),
        )
        .await;
    }
    if forbidden(&pregunta) {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Contenido no permitido",
                "No se permiten menciones masivas o enlaces.",
            ),
        )
        .await;
    }
    let answers = [
        "Sí, definitivamente",
        "Sin duda alguna",
        "Puedes confiar en ello",
        "Como yo lo veo, sí",
        "Probablemente",
        "Las perspectivas son buenas",
        "Sí",
        "Los signos apuntan a que sí",
        "Respuesta confusa, intenta de nuevo",
        "Pregunta de nuevo más tarde",
        "Mejor no te lo digo ahora",
        "No puedo predecirlo ahora",
        "Concéntrate y pregunta de nuevo",
        "No cuentes con ello",
        "Mi respuesta es no",
        "Mis fuentes dicen que no",
        "Las perspectivas no son muy buenas",
        "Muy dudoso",
    ];
    let answer = answers[rand::thread_rng().gen_range(0..answers.len())];
    let embed = responses::embed_colored("Bola Mágica 8", responses::colors::LOVE)
        .field("❓ Pregunta", pregunta, false)
        .field("🔮 Respuesta", answer, false);
    responses::reply_embed(ctx, embed).await
}

/// Lanza una moneda
#[poise::command(
    slash_command,
    prefix_command,
    aliases("coin", "flip", "cara_cruz"),
    user_cooldown = 10,
    category = "Diversión",
    description_localized("es-ES", "Lanza una moneda")
)]
pub async fn moneda(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !channel_allowed(ctx, "moneda").await? {
        return Ok(());
    }
    let result = if rand::thread_rng().gen_bool(0.5) {
        "Cara"
    } else {
        "Cruz"
    };
    let embed = responses::embed_colored("Lanzamiento de moneda", responses::colors::WARNING)
        .description(format!("🪙 **Resultado: {result}**"));
    responses::reply_embed(ctx, embed).await
}

/// Elige aleatoriamente entre varias opciones
#[poise::command(
    slash_command,
    prefix_command,
    aliases("choose", "pick", "escoge"),
    user_cooldown = 10,
    category = "Diversión",
    description_localized("es-ES", "Elige aleatoriamente entre varias opciones")
)]
pub async fn elegir(
    ctx: crate::discord::Context<'_>,
    #[description = "Primera opción"] #[description_localized("es-ES", "Primera opción")] opcion1: String,
    #[description = "Segunda opción"] #[description_localized("es-ES", "Segunda opción")] opcion2: String,
    #[description = "Tercera opción"] #[description_localized("es-ES", "Tercera opción")] opcion3: Option<String>,
    #[description = "Cuarta opción"] #[description_localized("es-ES", "Cuarta opción")] opcion4: Option<String>,
    #[description = "Quinta opción"] #[description_localized("es-ES", "Quinta opción")] opcion5: Option<String>,
) -> Result<()> {
    let raw = [Some(opcion1), Some(opcion2), opcion3, opcion4, opcion5];
    for option in raw.iter().flatten().take(2) {
        if option.chars().count() > 100 {
            return responses::reply_embed(
                ctx,
                responses::error_embed("Opción muy larga", "Máximo 100 caracteres."),
            )
            .await;
        }
    }
    let options: Vec<String> = raw
        .into_iter()
        .flatten()
        .filter(|o| !o.trim().is_empty() && o.chars().count() <= 100)
        .collect();
    if options.len() < 2 {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Opciones insuficientes",
                "Necesitas al menos 2 opciones válidas.",
            ),
        )
        .await;
    }
    let choice = options[rand::thread_rng().gen_range(0..options.len())].clone();
    let embed = responses::embed_colored("Elección aleatoria", responses::colors::INFO)
        .field(
            "📝 Opciones",
            options
                .iter()
                .map(|o| format!("`{o}`"))
                .collect::<Vec<_>>()
                .join(", "),
            false,
        )
        .field("⭐ Elegí", format!("**{choice}**"), false);
    responses::reply_embed(ctx, embed).await
}

/// Calcula un porcentaje aleatorio de algo
#[poise::command(
    slash_command,
    prefix_command,
    aliases("percent", "porciento"),
    user_cooldown = 15,
    category = "Diversión",
    description_localized("es-ES", "Calcula un porcentaje aleatorio de algo")
)]
pub async fn porcentaje(
    ctx: crate::discord::Context<'_>,
    #[description = "¿De qué quieres saber el porcentaje?"] #[description_localized("es-ES", "¿De qué quieres saber el porcentaje?")]
    #[rest]
    cosa: String,
) -> Result<()> {
    let cosa = cosa.trim().to_string();
    if cosa.is_empty() || cosa.chars().count() > 200 {
        return responses::reply_embed(
            ctx,
            responses::error_embed("Texto inválido", "Debe tener entre 1 y 200 caracteres."),
        )
        .await;
    }
    if forbidden(&cosa) {
        return responses::reply_embed(
            ctx,
            responses::error_embed(
                "Contenido no permitido",
                "No se permiten menciones masivas o enlaces.",
            ),
        )
        .await;
    }
    let percent = rand::thread_rng().gen_range(0..=100);
    let (color, emoji) = if percent < 20 {
        (responses::colors::DANGER, "😢")
    } else if percent < 50 {
        (responses::colors::WARNING, "😐")
    } else if percent < 80 {
        (responses::colors::SUCCESS, "😊")
    } else {
        (responses::colors::LOVE, "❤️")
    };
    let embed = responses::embed_colored("Medidor de porcentaje", color).field(
        cosa,
        format!("{emoji} **{percent}%**"),
        false,
    );
    responses::reply_embed(ctx, embed).await
}

/// Calcula la compatibilidad entre dos personas
#[poise::command(
    slash_command,
    prefix_command,
    aliases("amor", "love", "compatibilidad"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Calcula la compatibilidad entre dos personas")
)]
pub async fn ship(
    ctx: crate::discord::Context<'_>,
    #[description = "Primera persona"] #[description_localized("es-ES", "Primera persona")] persona1: Option<serenity::Member>,
    #[description = "Segunda persona"] #[description_localized("es-ES", "Segunda persona")] persona2: Option<serenity::Member>,
) -> Result<()> {
    let author_member = ctx.author_member().await.map(|m| m.into_owned());
    let (p1, p2) = match (persona1, persona2) {
        (Some(p1), Some(p2)) => (p1, p2),
        (Some(p1), None) => {
            let author = author_member
                .ok_or_else(|| BotError::InvalidInput("Miembro no encontrado.".into()))?;
            (author, p1)
        }
        (None, Some(p2)) => {
            let author = author_member
                .ok_or_else(|| BotError::InvalidInput("Miembro no encontrado.".into()))?;
            (author, p2)
        }
        (None, None) => {
            return responses::reply_embed(
                ctx,
                responses::error_embed(
                    "Uso incorrecto",
                    "Usa `/ship <usuario>` o `/ship <usuario1> <usuario2>`.",
                ),
            )
            .await;
        }
    };
    if p1.user.bot && p2.user.bot {
        return responses::reply_ephemeral(
            ctx,
            "❌ No puedo calcular compatibilidad entre dos bots.",
        )
        .await;
    }
    let percent = rand::thread_rng().gen_range(0..=100);
    let (message, emoji, color) = if percent < 30 {
        ("No hay mucha química...", "💔", responses::colors::DANGER)
    } else if percent < 60 {
        ("¡Hay potencial!", "❤️", responses::colors::WARNING)
    } else if percent < 80 {
        ("¡Gran compatibilidad!", "💕", responses::colors::SUCCESS)
    } else {
        ("¡Pareja perfecta!", "✨", responses::colors::LOVE)
    };
    let (avatar1, avatar2) = (
        p1.user
            .avatar_url()
            .unwrap_or_else(|| p1.user.default_avatar_url()),
        p2.user
            .avatar_url()
            .unwrap_or_else(|| p2.user.default_avatar_url()),
    );
    let segments = 14;
    let filled = ((percent as f32 / 100.0) * segments as f32).round() as usize;
    let bar = format!("{}{}", "❤️".repeat(filled), "▫️".repeat(segments - filled));
    let mut embed = responses::embed_colored("💕 Compatibilidad", color)
        .description(format!("{emoji} {message}"))
        .field("Porcentaje", format!("**{percent}%**"), true)
        .field(
            "Pareja",
            format!("{} x {}", p1.mention(), p2.mention()),
            true,
        )
        .field("Barra", bar, false)
        .footer(serenity::CreateEmbedFooter::new(format!(
            "{} + {}",
            p1.display_name(),
            p2.display_name()
        )));
    match images::generate_ship(
        &ctx.data().http,
        &avatar1,
        &avatar2,
        percent as u8,
        p1.display_name(),
        p2.display_name(),
    )
    .await
    {
        Ok(bytes) => {
            embed = embed.image("attachment://ship.png");
            responses::reply_file(ctx, embed, bytes, "ship.png").await
        }
        Err(_) => responses::reply_embed(ctx, embed).await,
    }
}

/// Juega 3 en raya contra otro usuario
#[poise::command(
    slash_command,
    prefix_command,
    aliases("3enraya", "ttt"),
    category = "Diversión",
    description_localized("es-ES", "Juega 3 en raya contra otro usuario")
)]
pub async fn tictactoe(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario contra quien quieres jugar"] #[description_localized("es-ES", "Usuario contra quien quieres jugar")]
    oponente: serenity::Member,
) -> Result<()> {
    if oponente.user.bot {
        return responses::reply_ephemeral(ctx, "❌ No puedes jugar contra un bot.").await;
    }
    if oponente.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ No puedes jugar contra ti mismo.").await;
    }

    let author = ctx.author().id;
    let opponent = oponente.user.id;
    let mut board = ["⬜"; 9];
    let mut current = author;

    let build_embed = |board: &[&str; 9], current: serenity::UserId| {
        responses::embed_colored("⭕ 3 en Raya", responses::PRIMARY_COLOR)
            .description(format!(
                "**Turno de:** <@{current}>\n\n{} {} {}\n{} {} {}\n{} {} {}",
                board[0],
                board[1],
                board[2],
                board[3],
                board[4],
                board[5],
                board[6],
                board[7],
                board[8]
            ))
            .field(
                "Jugadores",
                format!("❌ <@{author}>\n⭕ <@{opponent}>"),
                false,
            )
    };
    let build_components = |board: &[&str; 9]| {
        (0..3)
            .map(|row| {
                serenity::CreateActionRow::Buttons(
                    (0..3)
                        .map(|col| {
                            let index = row * 3 + col;
                            serenity::CreateButton::new(format!("ttt:{index}"))
                                .label(board[index])
                                .style(serenity::ButtonStyle::Secondary)
                                .disabled(board[index] != "⬜")
                        })
                        .collect(),
                )
            })
            .collect::<Vec<_>>()
    };

    let message = ctx
        .channel_id()
        .send_message(
            ctx.serenity_context(),
            serenity::CreateMessage::new()
                .content(format!("{} {}", oponente.mention(), ctx.author().mention()))
                .embed(build_embed(&board, current))
                .components(build_components(&board)),
        )
        .await
        .map_err(BotError::Discord)?;
    // Button messages are sent through the HTTP API; components still arrive at the gateway.
    let message_id = message.id;

    while board.contains(&"⬜") {
        let collector =
            serenity::ComponentInteractionCollector::new(ctx.serenity_context().shard.clone())
                .message_id(message_id)
                .timeout(Duration::from_secs(300));
        let Some(interaction) = collector.next().await else {
            break;
        };

        if interaction.user.id != current {
            let _ = interaction
                .create_response(
                    ctx.serenity_context(),
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("❌ No es tu turno!")
                            .ephemeral(true),
                    ),
                )
                .await;
            continue;
        }

        let custom_id = interaction.data.custom_id.clone();
        let Some(index) = custom_id
            .strip_prefix("ttt:")
            .and_then(|s| s.parse::<usize>().ok())
        else {
            continue;
        };
        if index >= 9 || board[index] != "⬜" {
            let _ = interaction
                .create_response(
                    ctx.serenity_context(),
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("❌ Esa casilla ya está ocupada.")
                            .ephemeral(true),
                    ),
                )
                .await;
            continue;
        }

        board[index] = if current == author { "❌" } else { "⭕" };
        // Button labels are immutable after creation; edit the whole message.
        let winner = [
            [0, 1, 2],
            [3, 4, 5],
            [6, 7, 8],
            [0, 3, 6],
            [1, 4, 7],
            [2, 5, 8],
            [0, 4, 8],
            [2, 4, 6],
        ]
        .iter()
        .find(|combo| {
            board[combo[0]] == board[combo[1]]
                && board[combo[1]] == board[combo[2]]
                && board[combo[0]] != "⬜"
        })
        .map(|combo| board[combo[0]]);

        let finished = winner.is_some() || !board.contains(&"⬜");
        let embed = if let Some(symbol) = winner {
            responses::embed_colored("🎉 ¡Juego terminado!", responses::colors::SUCCESS)
                .description(format!(
                    "**Ganador:** {symbol}\n\n{} {} {}\n{} {} {}\n{} {} {}",
                    board[0],
                    board[1],
                    board[2],
                    board[3],
                    board[4],
                    board[5],
                    board[6],
                    board[7],
                    board[8]
                ))
        } else if !board.contains(&"⬜") {
            responses::embed_colored("🤝 ¡Empate!", responses::colors::WARNING).description(
                format!(
                    "{} {} {}\n{} {} {}\n{} {} {}",
                    board[0],
                    board[1],
                    board[2],
                    board[3],
                    board[4],
                    board[5],
                    board[6],
                    board[7],
                    board[8]
                ),
            )
        } else {
            current = if current == author { opponent } else { author };
            build_embed(&board, current)
        };

        let edit = serenity::EditMessage::new()
            .embed(embed)
            .components(if finished {
                vec![]
            } else {
                build_components(&board)
            });
        let _ = interaction
            .create_response(
                ctx.serenity_context(),
                serenity::CreateInteractionResponse::Acknowledge,
            )
            .await;
        let _ = ctx
            .http()
            .edit_message(ctx.channel_id(), message_id, &edit, Vec::new())
            .await;
        if finished {
            break;
        }
    }
    Ok(())
}

/// Juega piedra, papel o tijera
#[poise::command(
    slash_command,
    prefix_command,
    aliases("ppt", "piedrapapeltijera"),
    category = "Diversión",
    description_localized("es-ES", "Juega piedra, papel o tijera")
)]
pub async fn rps(
    ctx: crate::discord::Context<'_>,
    #[description = "Tu elección: piedra, papel o tijera"] #[description_localized("es-ES", "Tu elección: piedra, papel o tijera")] eleccion: String,
) -> Result<()> {
    let choice = eleccion.to_lowercase();
    let normalized = match choice.as_str() {
        "piedra" | "rock" => "piedra",
        "papel" | "paper" => "papel",
        "tijera" | "scissors" => "tijera",
        _ => {
            return responses::reply_embed(
                ctx,
                responses::error_embed("Elección inválida", "Elige entre: piedra, papel o tijera."),
            )
            .await;
        }
    };
    let options = ["piedra", "papel", "tijera"];
    let bot = options[rand::thread_rng().gen_range(0..3)];
    let (result, color) = if normalized == bot {
        ("🤝 ¡Empate!", responses::colors::WARNING)
    } else if (normalized == "piedra" && bot == "tijera")
        || (normalized == "papel" && bot == "piedra")
        || (normalized == "tijera" && bot == "papel")
    {
        ("🎉 ¡Ganaste!", responses::colors::SUCCESS)
    } else {
        ("😢 ¡Perdiste!", responses::colors::DANGER)
    };
    let emoji = |v: &str| match v {
        "piedra" => "✊",
        "papel" => "✋",
        _ => "✌️",
    };
    let embed = responses::embed_colored("✊ Piedra, Papel o Tijera", color)
        .description(format!("**{result}**"))
        .field(
            "Tu elección",
            format!("{} {}", emoji(normalized), normalized),
            true,
        )
        .field("Mi elección", format!("{} {}", emoji(bot), bot), true);
    responses::reply_embed(ctx, embed).await
}

async fn await_number(
    ctx: crate::discord::Context<'_>,
    max_attempts: i32,
    secret: i32,
) -> Result<()> {
    for attempt in 1..=max_attempts {
        let collector = ctx
            .channel_id()
            .await_reply(ctx.serenity_context().shard.clone())
            .author_id(ctx.author().id)
            .timeout(Duration::from_secs(60));
        let Some(message) = collector.next().await else {
            return responses::reply_embed(
                ctx,
                responses::error_embed("⏰ Tiempo agotado", "Se acabó el tiempo. Juego cancelado."),
            )
            .await;
        };
        let content = message.content.trim();
        let Ok(number) = content.parse::<i32>() else {
            continue;
        };
        if !(1..=100).contains(&number) {
            responses::reply_ephemeral(ctx, "❌ El número debe estar entre 1 y 100").await?;
            continue;
        }
        if number == secret {
            return responses::reply_embed(
                ctx,
                responses::embed_colored("🎉 ¡Correcto!", responses::colors::SUCCESS).description(
                    format!("¡Adivinaste el número **{secret}** en **{attempt}** intentos!"),
                ),
            )
            .await;
        }
        let remaining = max_attempts - attempt;
        responses::reply(
            ctx,
            if number < secret {
                format!("📈 ¡Más alto! Te quedan **{remaining}** intentos")
            } else {
                format!("📉 ¡Más bajo! Te quedan **{remaining}** intentos")
            },
        )
        .await?;
    }
    responses::reply_embed(
        ctx,
        responses::embed_colored("😢 Perdiste", responses::colors::DANGER).description(format!(
            "Se acabaron los intentos. El número era **{secret}**"
        )),
    )
    .await
}

/// Adivina el número del 1 al 100
#[poise::command(
    slash_command,
    prefix_command,
    aliases("guess", "numero"),
    category = "Diversión",
    description_localized("es-ES", "Adivina el número del 1 al 100")
)]
pub async fn adivina(ctx: crate::discord::Context<'_>) -> Result<()> {
    let secret = rand::thread_rng().gen_range(1..=100);
    let embed = responses::embed_colored("🎲 Adivina el Número", responses::PRIMARY_COLOR)
        .description("He pensado un número entre **1** y **100**\nTienes **7 intentos** para adivinarlo\n\nEscribe tu número en el chat!");
    responses::reply_embed(ctx, embed).await?;
    await_number(ctx, 7, secret).await
}

/// Juega al ahorcado
#[poise::command(
    slash_command,
    prefix_command,
    aliases("hangman"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Juega al ahorcado")
)]
pub async fn ahorcado(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !channel_allowed(ctx, "ahorcado").await? {
        return Ok(());
    }
    const WORDS: &[&str] = AHORCADO_WORDS;
    const HANGMAN: [&str; 7] = [
        "```\n      ╔══════╗\n      ║      ║\n      ║      \n      ║      \n      ║      \n      ║      \n    ══════════\n```",
        "```\n      ╔══════╗\n      ║      ║\n      ║      😵\n      ║      \n      ║      \n      ║      \n    ══════════\n```",
        "```\n      ╔══════╗\n      ║      ║\n      ║      😵\n      ║      |\n      ║      \n      ║      \n    ══════════\n```",
        "```\n      ╔══════╗\n      ║      ║\n      ║      😵\n      ║     /|\n      ║      \n      ║      \n    ══════════\n```",
        "```\n      ╔══════╗\n      ║      ║\n      ║      😵\n      ║     /|\\\n      ║      \n      ║      \n    ══════════\n```",
        "```\n      ╔══════╗\n      ║      ║\n      ║      😵\n      ║     /|\\\n      ║      |\n      ║      \n    ══════════\n```",
        "```\n      ╔══════╗\n      ║      ║\n      ║      😵\n      ║     /|\\\n      ║      |\n      ║     / \\\n    ══════════\n```",
    ];
    let word = WORDS[rand::thread_rng().gen_range(0..WORDS.len())];
    let mut shown: Vec<char> = word.chars().map(|_| '_').collect();
    let mut used = Vec::new();
    let mut left = 6i32;

    while left > 0 && shown.contains(&'_') {
        let mut embed = responses::embed_colored("🎪 Juego del Ahorcado", responses::PRIMARY_COLOR)
            .description(format!(
                "**Palabra**: {}\n\n**Intentos restantes**: {left}",
                shown
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            ))
            .field(
                "📝 Letras usadas",
                if used.is_empty() {
                    "—".into()
                } else {
                    used.join(" ")
                },
                false,
            )
            .footer(serenity::CreateEmbedFooter::new(
                "Escribe una letra para adivinar (tienes 60 segundos)",
            ));
        let mistakes = (6 - left).clamp(0, 6) as usize;
        if mistakes > 0 {
            embed = embed.field("🎨 Ahorcado", HANGMAN[mistakes], false);
        }
        responses::reply_embed(ctx, embed).await?;

        let collector = ctx
            .channel_id()
            .await_reply(ctx.serenity_context().shard.clone())
            .author_id(ctx.author().id)
            .timeout(Duration::from_secs(60));
        let Some(message) = collector.next().await else {
            return responses::reply_embed(
                ctx,
                responses::error_embed("⏰ Tiempo agotado", format!("La palabra era: **{word}**")),
            )
            .await;
        };
        let _ = message.delete(ctx.serenity_context()).await;
        let guess = message.content.trim().to_uppercase();
        if guess.chars().count() != 1 || !guess.chars().next().unwrap().is_alphabetic() {
            continue;
        }
        let letter = guess.chars().next().unwrap();
        if used.contains(&letter.to_string()) {
            continue;
        }
        used.push(letter.to_string());
        if word.contains(letter) {
            for (i, ch) in word.chars().enumerate() {
                if ch == letter {
                    shown[i] = letter;
                }
            }
        } else {
            left -= 1;
        }
    }

    if !shown.contains(&'_') {
        responses::reply_embed(
            ctx,
            responses::embed_colored("🎉 ¡Victoria!", responses::colors::SUCCESS).description(format!(
                "¡Adivinaste la palabra **{word}**!\n\nLetras usadas: {}\nIntentos sobrantes: {left}",
                used.len()
            )),
        )
        .await
    } else {
        responses::reply_embed(
            ctx,
            responses::embed_colored("💀 Game Over", responses::colors::DANGER)
                .description(format!(
                    "El ahorcado está completo...\n\nLa palabra era: **{word}**"
                ))
                .field("🎨 Resultado Final", HANGMAN[6], false),
        )
        .await
    }
}

/// Adivina la palabra con pistas
#[poise::command(
    slash_command,
    prefix_command,
    aliases("word", "adivinapalabra"),
    user_cooldown = 45,
    category = "Diversión",
    description_localized("es-ES", "Adivina la palabra con pistas")
)]
pub async fn palabra(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !channel_allowed(ctx, "palabra").await? {
        return Ok(());
    }
    const WORDS: &[(&str, &[&str])] = GENERAL_WORDS;
    let (word, hints) = WORDS[rand::thread_rng().gen_range(0..WORDS.len())];
    let mut attempts = 3;
    let mut hint_index = 0usize;

    while attempts > 0 {
        let mut embed = responses::embed_colored("🔤 Adivina la Palabra", responses::PRIMARY_COLOR)
            .description(format!(
                "**Palabra**: `{}`\n**Longitud**: {} letras\n**Intentos restantes**: {attempts}",
                word.chars().map(|_| "_").collect::<Vec<_>>().join(" "),
                word.chars().count()
            ));
        for (i, hint) in hints
            .iter()
            .enumerate()
            .take(hint_index.min(hints.len() - 1) + 1)
        {
            embed = embed.field(format!("💡 Pista {}", i + 1), *hint, false);
        }
        responses::reply_embed(ctx, embed).await?;

        let collector = ctx
            .channel_id()
            .await_reply(ctx.serenity_context().shard.clone())
            .author_id(ctx.author().id)
            .timeout(Duration::from_secs(60));
        let Some(message) = collector.next().await else {
            return responses::reply_embed(
                ctx,
                responses::error_embed("⏰ Tiempo agotado", format!("La palabra era: **{word}**")),
            )
            .await;
        };
        let _ = message.delete(ctx.serenity_context()).await;
        if message.content.trim().eq_ignore_ascii_case(word) {
            let points = attempts * 10 + ((hints.len() - hint_index) * 5) as i32;
            return responses::reply_embed(
                ctx,
                responses::embed_colored("🎉 ¡Correcto!", responses::colors::SUCCESS)
                    .description(format!(
                        "¡Adivinaste la palabra **{word}**!\n\n**Puntuación**: {points} puntos\n**Pistas usadas**: {}/{}",
                        hint_index + 1,
                        hints.len()
                    )),
            )
            .await;
        }
        attempts -= 1;
        if attempts > 0 && hint_index + 1 < hints.len() {
            hint_index += 1;
        }
    }
    responses::reply_embed(
        ctx,
        responses::embed_colored("😢 Perdiste", responses::colors::DANGER).description(format!(
            "Se acabaron los intentos. La palabra era: **{word}**"
        )),
    )
    .await
}

/// Juego de verdad o reto
#[poise::command(
    slash_command,
    prefix_command,
    aliases("tor", "truthordare", "verdadeto"),
    user_cooldown = 60,
    category = "Diversión",
    description_localized("es-ES", "Juego de verdad o reto")
)]
pub async fn verdad_reto(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario al que quieres retar"] #[description_localized("es-ES", "Usuario al que quieres retar")] usuario: Option<
        serenity::Member,
    >,
    #[description = "Elige: verdad, reto o aleatorio"] #[description_localized("es-ES", "Elige: verdad, reto o aleatorio")] tipo: Option<String>,
) -> Result<()> {
    if !channel_allowed(ctx, "verdad_reto").await? {
        return Ok(());
    }
    let target = usuario
        .map(|m| m.mention().to_string())
        .unwrap_or_else(|| ctx.author().mention().to_string());
    let truths = VERDADES;
    let dares = RETOS;
    let is_truth = match tipo.as_deref().map(|t| t.to_lowercase()) {
        Some(t) if t.starts_with("ver") => true,
        Some(t) if t.starts_with("ret") || t == "dare" => false,
        _ => rand::thread_rng().gen_bool(0.5),
    };
    let prompt = if is_truth {
        truths[rand::thread_rng().gen_range(0..truths.len())]
    } else {
        dares[rand::thread_rng().gen_range(0..dares.len())]
    };
    let kind = if is_truth { "VERDAD" } else { "RETO" };
    let embed = responses::embed_colored("🎯 Verdad o Reto", responses::PRIMARY_COLOR)
        .description(format!("{target} te tocó **{kind}**:\n\n{prompt}"));
    responses::reply_embed(ctx, embed).await
}

/// Envía un meme aleatorio
#[poise::command(
    slash_command,
    prefix_command,
    aliases("mem"),
    category = "Diversión",
    description_localized("es-ES", "Envía un meme aleatorio")
)]
pub async fn meme(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !channel_allowed(ctx, "meme").await? {
        return Ok(());
    }
    let index = rand::thread_rng().gen_range(0..MEMES.len());
    let embed = responses::embed_colored("🎭 Meme Aleatorio", responses::PRIMARY_COLOR)
        .description(format!("*Enviado por {}*", ctx.author().name))
        .image(MEMES[index])
        .footer(serenity::CreateEmbedFooter::new(format!(
            "Meme {} de {}",
            index + 1,
            MEMES.len()
        )));
    responses::reply_embed(ctx, embed).await
}

// Banco general de palabras con pistas. Sin temas de programación.
const GENERAL_WORDS: &[(&str, &[&str])] = &[
    ("ELEFANTE", &["🐘 Animal muy grande con trompa", "🌍 Vive en África y Asia", "🦴 Tiene colmillos de marfil"]),
    ("JIRAFA", &["🦒 Animal alto con cuello largo", "🌿 Come hojas de los árboles", "🇦🇫 Vive en sabanas africanas"]),
    ("COCODRILO", &["🐊 Reptil con cola larga", "💧 Vive en ríos y pantanos", "🦷 Tiene dientes afilados"]),
    ("DELFIN", &["🐬 Mamífero marino muy inteligente", "🎯 Usa ecolocalización", "🤝 Suele nadar en grupos"]),
    ("PINGUINO", &["🐧 Ave que no vuela", "❄️ Vive en lugares fríos", "🐟 Come peces"]),
    ("TORTUGA", &["🐢 Animal con caparazón", "🐌 Se mueve despacio", "🥚 Pone huevos en arena"]),
    ("TIGRE", &["🐯 Felino con rayas", "🌲 Vive en bosques y selvas", "👑 Es el rey de los animales en algunas culturas"]),
    ("KOALA", &["🐨 Animal australiano muy tranquilo", "🌳 Vive en eucaliptos", "💤 Duerme muchas horas"]),
    ("CANGURO", &["🦘 Animal australiano que salta", "👶 Lleva a su cría en una bolsa", "🌾 Come hierba"]),
    ("MARIPOSA", &["🦋 Insecto con alas coloridas", "🌸 Le gustan las flores", "🐛 Antes fue oruga"]),
    ("ABEJA", &["🐝 Insecto que hace miel", "🌼 Poliniza las flores", "🏠 Vive en colmenas"]),
    ("LEON", &["🦁 Felino conocido como el rey de la selva", "🌍 Vive en África", "🦁 Los machos tienen melena"]),
    ("OSO", &["🐻 Mamífero grande y peludo", "🍯 Le gusta la miel", "❄️ Algunos hiberman"]),
    ("LOBO", &["🐺 Animal salvaje que vive en manada", "🌙 Aulla de noche", "🐑 Es pariente del perro"]),
    ("CABALLO", &["🐎 Animal usado para montar", "🌾 Come heno", "🏇 Puede correr muy rápido"]),
    ("GATO", &["🐱 Mascota doméstica muy independiente", "🐟 Le gusta el pescado", "😺 Maúlla"]),
    ("PERRO", &["🐶 Mejor amigo del humano", "🦴 Le gusta masticar huesos", "🐕 Ladra"]),
    ("PIZZA", &["🍕 Comida italiana redonda", "🧀 Lleva queso derretido", "🍅 Se hace con masa y tomate"]),
    ("CHOCOLATE", &["🍫 Dulce marrón hecho de cacao", "🌰 Se obtiene de las semillas del cacao", "🎁 Es un regalo común"]),
    ("HAMBURGUESA", &["🍔 Comida rápida con pan y carne", "🥬 Lleva lechuga y tomate", "🧀 Puede llevar queso"]),
    ("HELADO", &["🍦 Postre frío y dulce", "☀️ Se come mucho en verano", "🥛 Se hace con leche o crema"]),
    ("TACO", &["🌮 Comida mexicana", "🫓 Se hace con tortilla", "🌶️ Puede llevar salsa picante"]),
    ("SUSHI", &["🍣 Comida japonesa de arroz y pescado", "🥢 Se come con palillos", "🐟 El pescado suele ser crudo"]),
    ("PAELLA", &["🥘 Plato español de arroz", "🦐 Lleva mariscos", "🍳 Se cocina en una sartén grande"]),
    ("MANZANA", &["🍎 Fruta redonda y crujiente", "🌳 Crece en un árbol", "🥧 Se usa en tartas"]),
    ("PLATANO", &["🍌 Fruta amarilla", "🌴 Crece en climas cálidos", "🍹 Se usa en batidos"]),
    ("FRESA", &["🍓 Fruta roja con semillas", "🍰 Se usa en postres", "🌱 Crece en plantas bajas"]),
    ("LIMON", &["🍋 Fruta amarilla y ácida", "🥤 Se exprime para hacer limonada", "🌳 Crece en árboles"]),
    ("SANDIA", &["🍉 Fruta grande y roja por dentro", "☀️ Se come en verano", "🌱 Tiene semillas negras"]),
    ("UVA", &["🍇 Fruta pequeña en racimos", "🍷 Se usa para hacer vino", "🍬 Puede ser pasa al secarse"]),
    ("CAFE", &["☕ Bebida marrón y aromática", "🌱 Se hace con granos tostados", "😴 Ayuda a despertarse"]),
    ("TE", &["🍵 Bebida caliente de hojas", "🇨🇳 Es muy popular en Asia", "🍯 Se puede endulzar con miel"]),
    ("AGUA", &["💧 Líquido transparente y vital", "🌊 Forma ríos y mares", "🥤 Se bebe todos los días"]),
    ("OCEANO", &["🌊 Masa enorme de agua salada", "🐟 Hogar de peces y ballenas", "🏖️ Rodea los continentes"]),
    ("MONTAÑA", &["⛰️ Elevación grande de la tierra", "🏔️ Puede tener nieve en la cima", "🥾 Se puede escalar"]),
    ("VOLCAN", &["🌋 Montaña que erupciona", "🔥 Expulsa lava caliente", "💨 Puede ser peligroso"]),
    ("RIO", &["🏞️ Corriente de agua que fluye", "🌉 Se puede cruzar con puentes", "🐟 Hogar de peces"]),
    ("BOSQUE", &["🌲 Lugar lleno de árboles", "🐦 Viven muchos animales", "🍃 Es verde y fresco"]),
    ("DESIERTO", &["🏜️ Lugar muy seco y arenoso", "🌡️ Hace mucho calor de día", "🐪 Viven camelos"]),
    ("PLAYA", &["🏖️ Lugar de arena junto al mar", "🌊 Se puede nadir cerca", "☀️ Ideal para el sol"]),
    ("CIUDAD", &["🏙️ Lugar con muchas calles y edificios", "🚗 Hay mucho tráfico", "🏢 Viven muchas personas"]),
    ("PUEBLO", &["🏘️ Lugar pequeño y tranquilo", "🌾 Suele estar en el campo", "🔔 Tiene plaza e iglesia"]),
    ("CASTILLO", &["🏰 Construcción medieval", "👑 Hogar de reyes y reinas", "🛡️ Tiene torres y murallas"]),
    ("PUENTE", &["🌉 Construcción para cruzar un río", "🚗 Permite pasar de un lado a otro", "🏛️ Puede ser de piedra o acero"]),
    ("FARO", &["🗼 Torre que guía a los barcos", "💡 Tiene una luz muy potente", "🌊 Se construye en la costa"]),
    ("MOLINO", &["🏚️ Construcción que muele grano", "🌬️ Antes usaba viento", "🌾 Se usa para harina"]),
    ("AVION", &["✈️ Vehículo que vuela", "🛫 Despega desde aeropuertos", "🌍 Une países lejanos"]),
    ("BARCO", &["🚢 Vehículo que navega en el agua", "⚓ Se ancla en el puerto", "🌊 Puede ser muy grande"]),
    ("TREN", &["🚆 Vehículo que va por raíles", "🚉 Para en estaciones", "🛤️ Puede llevar many pasajeros"]),
    ("BICICLETA", &["🚲 Vehículo con dos ruedas", "🦵 Se mueve con pedales", "🌍 Es ecológica"]),
    ("COHETE", &["🚀 Vehículo espacial", "⭐ Viaja al espacio", "🌕 Puede ir a la Luna"]),
    ("LUNA", &["🌕 Satélite de la Tierra", "🌙 Cambia de forma cada noche", "🌊 Influye en las mareas"]),
    ("SOL", &["☀️ Estrella que ilumina la Tierra", "🌡️ Da calor", "🌅 Sale por el este"]),
    ("ESTRELLA", &["⭐ Brilla en el cielo nocturno", "🌌 Hay millones en la galaxia", "✨ Se usa para pedir deseos"]),
    ("ARCOIRIS", &["🌈 Arco de colores en el cielo", "☔ Aparece tras la lluvia", "🎨 Tiene varios colores"]),
    ("NUBE", &["☁️ Masa blanca en el cielo", "🌧️ Puede traer lluvia", "☀️ A veces tapa el sol"]),
    ("TRUENO", &["⛈️ Ruido fuerte durante las tormentas", "⚡ Se produce con relámpagos", "🌧️ Anuncia lluvia"]),
    ("GUITARRA", &["🎸 Instrumento musical de seis cuerdas", "🎵 Se toca con los dedos o una púa", "🎤 Se usa en muchas canciones"]),
    ("PIANO", &["🎹 Instrumento de teclas", "🎼 Tiene muchas teclas negras y blancas", "🎻 Se usa en conciertos"]),
    ("TAMBOR", &["🥁 Instrumento de percusión", "🎶 Se golpea con baquetas", "🎉 Marca el ritmo"]),
    ("LIBRO", &["📖 Objeto con páginas para leer", "📚 Se guarda en bibliotecas", "✍️ Cuenta historias"]),
    ("BIBLIOTECA", &["📚 Lugar lleno de libros", "🤫 Suele ser silencioso", "📖 Se puede estudiar allí"]),
    ("ESCUELA", &["🏫 Lugar donde se aprende", "👩‍🏫 Hay profesores", "📚 Se va de lunes a viernes"]),
    ("HOSPITAL", &["🏥 Lugar donde cuidan a los enfermos", "👩‍⚕️ Trabajan médicos y enfermeras", "🚑 Tiene ambulancias"]),
    ("MERCADO", &["🛒 Lugar donde se compra comida", "🍎 Hay frutas y verduras", "💰 Se paga con dinero"]),
    ("RESTAURANTE", &["🍽️ Lugar donde se come fuera de casa", "👨‍🍳 Hay cocineros", "📋 Tiene un menú"]),
    ("CINE", &["🎬 Lugar donde se ven películas", "🍿 Se come palomitas", "🎥 Tiene pantalla grande"]),
    ("TEATRO", &["🎭 Lugar donde se hacen obras", "🎤 Hay actores en el escenario", "🪑 El público se sienta"]),
    ("MUSEO", &["🏛️ Lugar con exposiciones", "🖼️ Muestra arte e historia", "🤫 Se visita en silencio"]),
    ("PARQUE", &["🌳 Lugar verde con árboles", "🛝 Hay columpios", "🚶 Se puede pasear"]),
    ("FESTIVAL", &["🎉 Celebración con música y comida", "🎶 Hay conciertos", "🎊 Se hace una vez al año"]),
    ("CUMPLEAÑOS", &["🎂 Se celebra el día que naciste", "🕯️ Hay una tarta con velas", "🎁 Se reciben regalos"]),
    ("NAVIDAD", &["🎄 Se celebra en diciembre", "🎅 Santa Claus reparte regalos", "⭐ Tiene estrellas y luces"]),
    ("AMISTAD", &["🤝 Relación entre amigos", "💛 Se basa en confianza", "👫 Se comparte tiempo"]),
    ("FAMILIA", &["👨‍👩‍👧‍👦 Grupo de personas unidas", "🏠 Viven o se reúnen en casa", "❤️ Se quieren entre sí"]),
    ("AMOR", &["❤️ Sentimiento de cariño profundo", "💐 Se expresa con flores y palabras", "💍 Puede terminar en boda"]),
    ("SUEÑO", &["💤 Lo que ocurre al dormir", "🌙 Ocurre de noche", "😴 Puede ser feliz o pesadilla"]),
    ("RECETA", &["📋 Instrucciones para cocinar", "🥣 Indica ingredientes", "🍳 Se sigue paso a paso"]),
    ("VIAJE", &["🧳 Se hace al ir a otro lugar", "🗺️ Puede ser corto o largo", "📸 Se toman fotos"]),
    ("MAPA", &["🗺️ Dibujo de un lugar", "🧭 Ayuda a orientarse", "🌍 Muestra países y ciudades"]),
    ("RELOJ", &["⌚ Objeto para ver la hora", "🕐 Tiene agujas o números", "⏰ Se usa para no llegar tarde"]),
    ("LLAVE", &["🔑 Objeto para abrir puertas", "🔒 Se usa con cerraduras", "🏠 Se lleva en el bolsillo"]),
    ("PARAGUAS", &["☂️ Objeto para protegerse de la lluvia", "🌧️ Se abre cuando llueve", "💧 Evita mojarse"]),
    ("ABANICO", &["🪭 Objeto para dar aire", "🌡️ Se usa cuando hace calor", "🎌 Es típico de Japón"]),
    ("CAMARA", &["📷 Objeto para tomar fotos", "📸 Guarda recuerdos", "🎞️ Puede ser digital"]),
    ("TELEFONO", &["📱 Dispositivo para comunicarse", "📞 Se usa para llamar", "💬 Sirve para enviar mensajes"]),
    ("RADIO", &["📻 Dispositivo que transmite sonido", "🎵 Se escucha música", "📰 Da noticias"]),
];

const AHORCADO_WORDS: &[&str] = &[
    "ELEFANTE", "JIRAFA", "COCODRILO", "DELFIN", "PINGUINO", "TORTUGA", "TIGRE", "KOALA",
    "CANGURO", "MARIPOSA", "ABEJA", "LEON", "OSO", "LOBO", "CABALLO", "GATO", "PERRO",
    "PIZZA", "CHOCOLATE", "HAMBURGUESA", "HELADO", "TACO", "SUSHI", "PAELLA", "MANZANA",
    "PLATANO", "FRESA", "LIMON", "SANDIA", "UVA", "CAFE", "TE", "AGUA", "OCEANO", "MONTAÑA",
    "VOLCAN", "RIO", "BOSQUE", "DESIERTO", "PLAYA", "CIUDAD", "PUEBLO", "CASTILLO", "PUENTE",
    "FARO", "MOLINO", "AVION", "BARCO", "TREN", "BICICLETA", "COHETE", "LUNA", "SOL",
    "ESTRELLA", "ARCOIRIS", "NUBE", "TRUENO", "GUITARRA", "PIANO", "TAMBOR", "LIBRO",
    "BIBLIOTECA", "ESCUELA", "HOSPITAL", "MERCADO", "RESTAURANTE", "CINE", "TEATRO", "MUSEO",
    "PARQUE", "FESTIVAL", "CUMPLEAÑOS", "NAVIDAD", "AMISTAD", "FAMILIA", "AMOR", "SUEÑO",
    "RECETA", "VIAJE", "MAPA", "RELOJ", "LLAVE", "PARAGUAS", "ABANICO", "CAMARA", "TELEFONO",
    "RADIO",
];

const VERDADES: &[&str] = &[
    "¿Cuál ha sido tu mayor vergüenza en público?",
    "¿Qué hábito raro tienes que casi nadie conoce?",
    "¿Qué es lo más infantil que sigues haciendo?",
    "¿Qué mentira has dicho que más te pesa?",
    "¿Qué secreto absurdo guardas desde hace años?",
    "¿Cuál es tu canción favorita que nadie esperaría?",
    "¿Qué comida odias pero todo el mundo ama?",
    "¿Cuál fue tu primer trabajo o primera responsabilidad?",
    "¿Qué película has visto más veces?",
    "¿Qué superpoder te gustaría tener y por qué?",
    "¿Cuál es tu lugar favorito del mundo?",
    "¿Qué cosa te hace reír siempre sin fallar?",
    "¿Cuál es tu mayor miedo aunque parezca tonto?",
    "¿Qué regalo recuerdas con más cariño?",
    "¿Qué haces cuando estás nervioso?",
    "¿Cuál es tu afición más extraña?",
    "¿Qué persona te ha influido más en la vida?",
    "¿Qué canción cantas a todo pulmón a solas?",
    "¿Cuál es el cumplido que más te ha gustado recibir?",
    "¿Qué cosa del pasado te gustaría repetir?",
    "¿Qué animal te gustaría ser por un día?",
    "¿Cuál es tu broma favorita?",
    "¿Qué es lo primero que haces al despertar?",
    "¿Qué olor te recuerda a tu infancia?",
    "¿Qué serie podrías ver una y otra vez?",
    "¿Cuál es tu frase favorita?",
    "¿Qué comida te recuerda a casa?",
    "¿Qué sueño tienes que aún no has cumplido?",
    "¿Qué defecto tuyo aceptas con humor?",
    "¿Cuál fue el mejor día de tu semana?",
    "¿Qué cosa te pone de mal humor al instante?",
    "¿Si pudieras cenar con alguien famoso, con quién sería?",
];

const RETOS: &[&str] = &[
    "Canta el coro de tu canción favorita en el chat (sin audio).",
    "Escribe un cumplido al azar para la última persona que habló.",
    "Cambia tu apodo por algo divertido durante 5 minutos.",
    "Cuenta un chiste malo ahora mismo.",
    "Habla solo con emojis por los próximos 3 mensajes.",
    "Escribe 5 palabras que empiecen por la última letra de tu nombre.",
    "Imita a un personaje de película con un mensaje corto.",
    "Haz una lista de 3 cosas que te hacen feliz.",
    "Escribe un mini poema de 4 líneas sobre el chat.",
    "Saluda al canal como si fueras un presentador de TV.",
    "Explica tu día usando solo 3 emojis.",
    "Escribe el nombre de 5 animales en 10 segundos.",
    "Haz un cumplido a todos los que hablaron hoy.",
    "Cuenta una anécdota vergonzosa en una sola frase.",
    "Escribe una frase motivadora inventada por ti.",
    "Describe el servidor con 3 adjetivos divertidos.",
    "Responde las próximas 2 preguntas con solo sí o no.",
    "Inventa un nombre raro para un producto cualquiera.",
    "Escribe 3 razones por las que el café es mejor que el té (o al revés).",
    "Dibuja algo con emojis y que los demás adivinen.",
    "Habla como un pirata durante 3 mensajes.",
    "Escribe 10 cosas que no puedes hacer un lunes por la mañana.",
    "Haz una lista de 3 películas que recomendarías sin explicar por qué.",
    "Escribe tu nombre al revés y.di que suena mejor así.",
    "Crea un apodo gracioso para ti mismo y úsalo un mensaje.",
    "Cuenta un chiste malo de animales.",
    "Escribe una frase usando solo palabras de una sílaba.",
    "Describe tu comida favorita como si fuera un cómic.",
    "Haz tres preguntas curiosas a la persona a tu derecha.",
    "Escribe un titular de periódico sobre algo aburrido del chat.",
    "Imita el estilo de un presentador de noticias durante un mensaje.",
    "Escribe 5 cosas que llevarías a una isla desierta.",
];

const TRIVIA_QUESTIONS: &[(&str, &[&str])] = &[
    ("¿Cuál es el planeta más grande del sistema solar?", &["jupiter", "júpiter"]),
    ("¿Cuál es el río más largo del mundo?", &["amazonas", "nilo"]),
    ("¿En qué año llegó el hombre a la Luna?", &["1969"]),
    ("¿Cuál es el océano más grande?", &["pacifico", "pacífico"]),
    ("¿Cómo se llama el satélite de la Tierra?", &["luna"]),
    ("¿Cuál es el animal más grande del mundo?", &["ballena azul", "ballena"]),
    ("¿Cuántos colores tiene el arcoíris?", &["7", "siete"]),
    ("¿Cuál es la capital de Francia?", &["paris", "parís"]),
    ("¿Cuál es la capital de Japón?", &["tokio", "tokyo"]),
    ("¿Cuál es la capital de México?", &["ciudad de mexico", "ciudad de méxico", "cdmx"]),
    ("¿Qué instrumento tiene 88 teclas?", &["piano"]),
    ("¿Cuál es la bebida más consumida del mundo después del agua?", &["te", "té"]),
    ("¿Qué día viene después del martes?", &["miercoles", "miércoles"]),
    ("¿Cuál es la estación más fría del año?", &["invierno"]),
    ("¿Cómo se dice 'hola' en inglés?", &["hello", "hi"]),
    ("¿Cuál es el número pi aproximado con dos decimales?", &["3.14", "3,14"]),
    ("¿Cuál es el continente más pequeño?", &["oceania", "oceanía"]),
    ("¿Qué gas respiramos para vivir?", &["oxigeno", "oxígeno"]),
    ("¿Cuál es la montaña más alta del mundo?", &["everest"]),
    ("¿Qué animal es conocido como el rey de la selva?", &["leon", "león"]),
    ("¿Cuándo se celebra Navidad?", &["25 de diciembre", "diciembre"]),
    ("¿Cuál es el nombre del famoso cuadro de Leonardo da Vinci?", &["la mona lisa", "mona lisa", "gioconda"]),
    ("¿Cómo se llama el autor de Don Quijote?", &["cervantes", "miguel de cervantes"]),
    ("¿Cuál es el deporte más popular del mundo?", &["futbol", "fútbol"]),
    ("¿Cuántos jugadores tiene un equipo de fútbol en el campo?", &["11", "once"]),
    ("¿Qué huele a campo recién cortado?", &["hierba", "pasto"]),
    ("¿Cuál es la fruta que se dice que mantiene alejado al médico?", &["manzana"]),
    ("¿Cómo se llama la estrella más cercana a la Tierra?", &["sol"]),
    ("¿Cuántos días tiene febrero en un año bisiesto?", &["29"]),
    ("¿Cuál es el color que resulta de mezclar rojo y amarillo?", &["naranja", "anaranjado"]),
    ("¿Cómo se llama el famoso detective de Sherlock Holmes?", &["sherlock", "sherlock holmes", "holmes"]),
    ("¿Qué animal duerme más horas al día?", &["koala", "oso perezoso", "perezoso"]),
];

fn normalize_answer(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' => Some('u'),
            'ñ' => Some('n'),
            'ç' => Some('c'),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

fn scoreboard(scores: &std::collections::HashMap<serenity::UserId, i32>) -> String {
    let mut rows: Vec<_> = scores.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1));
    if rows.is_empty() {
        return "Nadie consiguió puntos.".to_string();
    }
    rows.iter()
        .take(5)
        .map(|(id, points)| format!("<@{id}> — {points} puntos"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Adivina la palabra en el chat: 60 segundos por palabra y todos pueden participar
#[poise::command(
    slash_command,
    prefix_command,
    aliases("palabras", "wordchat"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Adivina palabras en el chat con todos")
)]
pub async fn palabra_chat(
    ctx: crate::discord::Context<'_>,
    #[description = "Rondas, entre 1 y 10"] #[description_localized("es-ES", "Rondas, entre 1 y 10")] rondas: Option<u8>,
) -> Result<()> {
    if !channel_allowed(ctx, "palabra_chat").await? {
        return Ok(());
    }
    let rounds = rondas.unwrap_or(5).clamp(1, 10);
    let mut scores: std::collections::HashMap<serenity::UserId, i32> = std::collections::HashMap::new();

    for round in 1..=rounds {
        let (word, hints) = GENERAL_WORDS[rand::thread_rng().gen_range(0..GENERAL_WORDS.len())];
        let masked = word.chars().map(|_| "\\_").collect::<Vec<_>>().join(" ");
        let embed = responses::embed_colored("🔤 Adivina la Palabra", responses::PRIMARY_COLOR)
            .description(format!(
                "**Ronda {round}/{rounds}**\n\n**Palabra**: {masked}\n**Longitud**: {} letras",
                word.chars().count()
            ))
            .field("💡 Pista", hints[0], false)
            .footer(serenity::CreateEmbedFooter::new("Tienes 60 segundos. ¡Puede adivinar cualquiera!"));
        responses::reply_embed(ctx, embed).await?;

        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        let mut solved = false;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let collector = ctx
                .channel_id()
                .await_reply(ctx.serenity_context().shard.clone())
                .timeout(remaining);
            let Some(message) = collector.next().await else {
                break;
            };
            if message.author.bot {
                continue;
            }
            if normalize_answer(&message.content) == normalize_answer(word) {
                let entry = scores.entry(message.author.id).or_insert(0);
                *entry += 10;
                responses::reply_embed(
                    ctx,
                    responses::embed_colored("🎉 ¡Correcto!", responses::colors::SUCCESS)
                        .description(format!(
                            "{} adivinó **{word}** (+10 puntos).",
                            message.author.mention()
                        )),
                )
                .await?;
                solved = true;
                break;
            }
        }
        if !solved {
            responses::reply_embed(
                ctx,
                responses::error_embed("⏰ Tiempo agotado", format!("La palabra era **{word}**.")),
            )
            .await?;
        }
    }

    responses::reply_embed(
        ctx,
        responses::embed_colored("🏆 Resultado final", responses::colors::WARNING)
            .description(scoreboard(&scores)),
    )
    .await
}

/// Adivina un número en el chat: 60 segundos por ronda y todos pueden participar
#[poise::command(
    slash_command,
    prefix_command,
    aliases("numeros", "guesschat"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Adivina un número entre todos")
)]
pub async fn adivina_chat(
    ctx: crate::discord::Context<'_>,
    #[description = "Rondas, entre 1 y 5"] #[description_localized("es-ES", "Rondas, entre 1 y 5")] rondas: Option<u8>,
) -> Result<()> {
    if !channel_allowed(ctx, "adivina_chat").await? {
        return Ok(());
    }
    let rounds = rondas.unwrap_or(3).clamp(1, 5);
    let mut scores: std::collections::HashMap<serenity::UserId, i32> = std::collections::HashMap::new();

    for round in 1..=rounds {
        let secret = rand::thread_rng().gen_range(1..=100);
        responses::reply_embed(
            ctx,
            responses::embed_colored("🎲 Adivina el Número", responses::PRIMARY_COLOR)
                .description(format!(
                    "**Ronda {round}/{rounds}**\nHe pensado un número del 1 al 100.\nTienes 60 segundos. ¡Puede adivinar cualquiera!"
                )),
        )
        .await?;

        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        let mut solved = false;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let collector = ctx
                .channel_id()
                .await_reply(ctx.serenity_context().shard.clone())
                .timeout(remaining);
            let Some(message) = collector.next().await else {
                break;
            };
            if message.author.bot {
                continue;
            }
            if let Ok(guess) = message.content.trim().parse::<u32>() {
                if guess == secret {
                    let entry = scores.entry(message.author.id).or_insert(0);
                    *entry += 10;
                    responses::reply_embed(
                        ctx,
                        responses::embed_colored("🎉 ¡Correcto!", responses::colors::SUCCESS)
                            .description(format!(
                                "{} acertó el número **{secret}** (+10 puntos).",
                                message.author.mention()
                            )),
                    )
                    .await?;
                    solved = true;
                    break;
                }
            }
        }
        if !solved {
            responses::reply_embed(
                ctx,
                responses::error_embed("⏰ Tiempo agotado", format!("El número era **{secret}**.")),
            )
            .await?;
        }
    }

    responses::reply_embed(
        ctx,
        responses::embed_colored("🏆 Resultado final", responses::colors::WARNING)
            .description(scoreboard(&scores)),
    )
    .await
}

/// Ahorcado en grupo: todos pueden enviar letras
#[poise::command(
    slash_command,
    prefix_command,
    aliases("hangmangroup", "ahorcadochat"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Juega al ahorcado con todos en el chat")
)]
pub async fn ahorcado_chat(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !channel_allowed(ctx, "ahorcado_chat").await? {
        return Ok(());
    }
    let word = AHORCADO_WORDS[rand::thread_rng().gen_range(0..AHORCADO_WORDS.len())];
    let mut shown: Vec<char> = word.chars().map(|_| '_').collect();
    let mut used: Vec<char> = Vec::new();
    let mut left = 6i32;
    let mut scores: std::collections::HashMap<serenity::UserId, i32> = std::collections::HashMap::new();

    while left > 0 && shown.contains(&'_') {
        responses::reply_embed(
            ctx,
            responses::embed_colored("🎪 Ahorcado en grupo", responses::PRIMARY_COLOR)
                .description(format!(
                    "**Palabra**: {}\n**Errores restantes**: {left}",
                    shown.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
                ))
                .field(
                    "📝 Letras usadas",
                    if used.is_empty() {
                        "—".into()
                    } else {
                        used.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
                    },
                    false,
                )
                .footer(serenity::CreateEmbedFooter::new(
                    "Escribe una letra o la palabra completa. 60 segundos por turno.",
                )),
        )
        .await?;

        let collector = ctx
            .channel_id()
            .await_reply(ctx.serenity_context().shard.clone())
            .timeout(Duration::from_secs(60));
        let Some(message) = collector.next().await else {
            break;
        };
        if message.author.bot {
            continue;
        }
        let guess = normalize_answer(&message.content);
        if guess == normalize_answer(word) {
            let entry = scores.entry(message.author.id).or_insert(0);
            *entry += 10;
            shown = word.chars().collect();
            break;
        }
        if guess.chars().count() != 1 || !guess.chars().all(|c| c.is_alphabetic()) {
            continue;
        }
        let letter = guess.chars().next().unwrap();
        if used.contains(&letter) {
            continue;
        }
        used.push(letter);
        if word.to_lowercase().contains(letter) {
            let entry = scores.entry(message.author.id).or_insert(0);
            *entry += 2;
            for (i, ch) in word.to_lowercase().chars().enumerate() {
                if ch == letter {
                    shown[i] = letter;
                }
            }
        } else {
            left -= 1;
        }
    }

    let outcome = if !shown.contains(&'_') {
        format!("¡Adivinaron **{word}**!")
    } else {
        format!("La palabra era **{word}**.")
    };
    responses::reply_embed(
        ctx,
        responses::embed_colored("🏆 Ahorcado en grupo", responses::colors::WARNING)
            .description(format!("{outcome}\n\n{}", scoreboard(&scores))),
    )
    .await
}

/// Trivia de cultura general: 60 segundos por pregunta y todos pueden responder
#[poise::command(
    slash_command,
    prefix_command,
    aliases("preguntas"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Trivia general, 60 segundos por pregunta")
)]
pub async fn trivia(ctx: crate::discord::Context<'_>) -> Result<()> {
    if !channel_allowed(ctx, "trivia").await? {
        return Ok(());
    }
    let mut scores: std::collections::HashMap<serenity::UserId, i32> = std::collections::HashMap::new();
    let mut indices: Vec<usize> = (0..TRIVIA_QUESTIONS.len()).collect();
    indices.sort_by_key(|_| rand::random::<u64>());
    for question in indices.into_iter().take(5) {
        let (text, answers) = TRIVIA_QUESTIONS[question];
        responses::reply_embed(
            ctx,
            responses::embed_colored("🧠 Trivia", responses::PRIMARY_COLOR)
                .description(text)
                .footer(serenity::CreateEmbedFooter::new(
                    "Tienes 60 segundos. ¡Responde cualquiera!",
                )),
        )
        .await?;

        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        let mut solved = false;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let collector = ctx
                .channel_id()
                .await_reply(ctx.serenity_context().shard.clone())
                .timeout(remaining);
            let Some(message) = collector.next().await else {
                break;
            };
            if message.author.bot {
                continue;
            }
            let answer = normalize_answer(&message.content);
            if answers.iter().any(|a| normalize_answer(a) == answer) {
                solved = true;
                let entry = scores.entry(message.author.id).or_insert(0);
                *entry += 10;
                responses::reply_embed(
                    ctx,
                    responses::embed_colored("🎉 ¡Correcto!", responses::colors::SUCCESS)
                        .description(format!(
                            "{} acertó: **{text}** (+10 puntos).",
                            message.author.mention()
                        )),
                )
                .await?;
                break;
            }
        }
        if !solved {
            responses::reply_embed(
                ctx,
                responses::error_embed(
                    "⏰ Tiempo agotado",
                    format!("La respuesta era **{}**.", answers[0]),
                ),
            )
            .await?;
        }
    }

    responses::reply_embed(
        ctx,
        responses::embed_colored("🏆 Resultado final", responses::colors::WARNING)
            .description(scoreboard(&scores)),
    )
    .await
}

/// Reta a otro usuario a piedra, papel o tijera con botones
#[poise::command(
    slash_command,
    prefix_command,
    aliases("pptreto", "duelo"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Reta a otro usuario a piedra, papel o tijera")
)]
pub async fn rps_reto(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario al que retas"] #[description_localized("es-ES", "Usuario al que retas")] oponente: serenity::Member,
    #[description = "Tu jugada: piedra, papel o tijera"] #[description_localized("es-ES", "Tu jugada: piedra, papel o tijera")] eleccion: String,
) -> Result<()> {
    if oponente.user.bot || oponente.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ Elige a otro usuario.").await;
    }
    let chosen = match eleccion.to_lowercase().as_str() {
        "piedra" | "rock" => 0usize,
        "papel" | "paper" => 1,
        "tijera" | "scissors" => 2,
        _ => return responses::reply_ephemeral(ctx, "❌ Elige piedra, papel o tijera.").await,
    };
    let options = ["piedra", "papel", "tijera"];
    let emojis = ["✊", "✋", "✌️"];
    let components = vec![serenity::CreateActionRow::Buttons(
        (0..3)
            .map(|i| {
                serenity::CreateButton::new(format!("rpsreto:{i}"))
                    .label(options[i])
                    .emoji(serenity::ReactionType::Unicode(emojis[i].into()))
                    .style(serenity::ButtonStyle::Primary)
            })
            .collect(),
    )];
    let message = ctx
        .channel_id()
        .send_message(
            ctx.serenity_context(),
            serenity::CreateMessage::new()
                .content(format!(
                    "{} te reta a piedra, papel o tijera. Tu jugada, {} ⏱️ 60 s",
                    ctx.author().mention(),
                    oponente.mention()
                ))
                .components(components),
        )
        .await
        .map_err(BotError::Discord)?;
    let message_id = message.id;

    let collector = serenity::ComponentInteractionCollector::new(ctx.serenity_context().shard.clone())
        .message_id(message_id)
        .timeout(Duration::from_secs(60));
    let Some(interaction) = collector.next().await else {
        let _ = ctx.http().edit_message(
            ctx.channel_id(),
            message_id,
            &serenity::EditMessage::new()
                .content("⏰ El rival no respondió a tiempo.")
                .components(vec![]),
            Vec::new(),
        )
        .await;
        return Ok(());
    };
    if interaction.user.id != oponente.user.id {
        let _ = interaction
            .create_response(
                ctx.serenity_context(),
                serenity::CreateInteractionResponse::Message(
                    serenity::CreateInteractionResponseMessage::new()
                        .content("❌ No es tu turno.")
                        .ephemeral(true),
                ),
            )
            .await;
        return Ok(());
    }
    let pick = interaction
        .data
        .custom_id
        .strip_prefix("rpsreto:")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(3);
    if pick > 2 {
        return Ok(());
    }
    let result = if chosen == pick {
        "🤝 ¡Empate!"
    } else if (chosen == 0 && pick == 2) || (chosen == 1 && pick == 0) || (chosen == 2 && pick == 1) {
        "🎉 ¡Ganó el retador!"
    } else {
        "🎉 ¡Ganó el rival!"
    };
    let _ = interaction
        .create_response(
            ctx.serenity_context(),
            serenity::CreateInteractionResponse::Acknowledge,
        )
        .await;
    let _ = ctx
        .http()
        .edit_message(
            ctx.channel_id(),
            message_id,
            &serenity::EditMessage::new()
                .content(format!(
                    "{result}\n{}: {} {}\n{}: {} {}",
                    ctx.author().mention(),
                    emojis[chosen],
                    options[chosen],
                    oponente.mention(),
                    emojis[pick],
                    options[pick]
                ))
                .components(vec![]),
            Vec::new(),
        )
        .await;
    Ok(())
}

#[derive(Clone, Copy)]
struct UnoCard {
    color: usize,
    number: u8,
}

const UNO_EMOJIS: [&str; 4] = ["🔴", "🟡", "🟢", "🔵"];

/// UNO simplificado entre dos usuarios, con botones
#[poise::command(
    slash_command,
    prefix_command,
    aliases("unol"),
    user_cooldown = 30,
    category = "Diversión",
    description_localized("es-ES", "Juega UNO simplificado con otro usuario")
)]
pub async fn uno(
    ctx: crate::discord::Context<'_>,
    #[description = "Oponente"] #[description_localized("es-ES", "Oponente")] oponente: serenity::Member,
) -> Result<()> {
    if oponente.user.bot || oponente.user.id == ctx.author().id {
        return responses::reply_ephemeral(ctx, "❌ Elige a otro usuario.").await;
    }
    let ids = [ctx.author().id, oponente.user.id];

    let mut deck: Vec<UnoCard> = Vec::new();
    for color in 0..4 {
        for number in 1..=7u8 {
            deck.push(UnoCard { color, number });
            deck.push(UnoCard { color, number });
        }
    }
    deck.sort_by_key(|_| rand::random::<u64>());

    let mut hands: [Vec<UnoCard>; 2] = [Vec::new(), Vec::new()];
    for _ in 0..5 {
        for hand in &mut hands {
            if let Some(card) = deck.pop() {
                hand.push(card);
            }
        }
    }
    let top = deck.pop().unwrap_or(UnoCard { color: 0, number: 1 });
    let mut current_top = top;
    let mut turn = 0usize;
    let mut winner: Option<usize> = None;

    let build_embed = |top: UnoCard, turn: usize, hands: &[Vec<UnoCard>; 2]| {
        responses::embed_colored("🃏 UNO Lite", responses::PRIMARY_COLOR)
            .description(format!(
                "**Turno:** {}\n\n**Carta en la mesa:** {} {}\n\nTus cartas ({}):",
                ids[turn].mention(),
                UNO_EMOJIS[top.color],
                top.number,
                hands[turn].len()
            ))
            .field("👤 Rival", format!("{} cartas", hands[1 - turn].len()), false)
            .footer(serenity::CreateEmbedFooter::new(
                "Juega una carta del mismo color o número, o roba una.",
            ))
    };
    let build_components = |hand: &[UnoCard]| -> Vec<serenity::CreateActionRow> {
        let mut buttons: Vec<serenity::CreateButton> = hand
            .iter()
            .enumerate()
            .map(|(index, card)| {
                serenity::CreateButton::new(format!("uno:{index}"))
                    .label(format!("{} {}", UNO_EMOJIS[card.color], card.number))
                    .style(serenity::ButtonStyle::Primary)
            })
            .collect();
        buttons.push(
            serenity::CreateButton::new("uno:draw")
                .label("🃏 Robar")
                .style(serenity::ButtonStyle::Secondary),
        );
        vec![serenity::CreateActionRow::Buttons(buttons)]
    };

    let message = ctx
        .channel_id()
        .send_message(
            ctx.serenity_context(),
            serenity::CreateMessage::new()
                .content(format!("{} vs {}", ctx.author().mention(), oponente.mention()))
                .embed(build_embed(current_top, turn, &hands))
                .components(build_components(&hands[turn])),
        )
        .await
        .map_err(BotError::Discord)?;
    let message_id = message.id;

    while winner.is_none() {
        let collector = serenity::ComponentInteractionCollector::new(ctx.serenity_context().shard.clone())
            .message_id(message_id)
            .timeout(Duration::from_secs(300));
        let Some(interaction) = collector.next().await else {
            break;
        };
        if interaction.user.id != ids[turn] {
            let _ = interaction
                .create_response(
                    ctx.serenity_context(),
                    serenity::CreateInteractionResponse::Message(
                        serenity::CreateInteractionResponseMessage::new()
                            .content("❌ No es tu turno.")
                            .ephemeral(true),
                    ),
                )
                .await;
            continue;
        }
        let custom_id = interaction.data.custom_id.clone();
        if custom_id == "uno:draw" {
            if hands[turn].len() < 20 {
                if let Some(card) = deck.pop() {
                    hands[turn].push(card);
                }
            }
            turn = 1 - turn;
        } else if let Some(index) = custom_id.strip_prefix("uno:").and_then(|s| s.parse::<usize>().ok()) {
            if index >= hands[turn].len() {
                continue;
            }
            let card = hands[turn][index];
            if card.color == current_top.color || card.number == current_top.number {
                current_top = card;
                hands[turn].remove(index);
                if hands[turn].is_empty() {
                    winner = Some(turn);
                } else {
                    turn = 1 - turn;
                }
            } else {
                let _ = interaction
                    .create_response(
                        ctx.serenity_context(),
                        serenity::CreateInteractionResponse::Message(
                            serenity::CreateInteractionResponseMessage::new()
                                .content("❌ Esa carta no sirve: usa el mismo color o número.")
                                .ephemeral(true),
                        ),
                    )
                    .await;
                continue;
            }
        } else {
            continue;
        }

        let embed = if let Some(w) = winner {
            responses::embed_colored("🎉 ¡Victoria!", responses::colors::SUCCESS)
                .description(format!("{} se quedó sin cartas. ¡Ganó!", ids[w].mention()))
        } else {
            build_embed(current_top, turn, &hands)
        };
        let edit = serenity::EditMessage::new().embed(embed);
        let edit = if winner.is_some() {
            edit.components(vec![])
        } else {
            edit.components(build_components(&hands[turn]))
        };
        let _ = interaction
            .create_response(
                ctx.serenity_context(),
                serenity::CreateInteractionResponse::Acknowledge,
            )
            .await;
        let _ = ctx
            .http()
            .edit_message(ctx.channel_id(), message_id, &edit, Vec::new())
            .await;
    }
    Ok(())
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![
        dado(),
        eight_ball(),
        moneda(),
        elegir(),
        porcentaje(),
        ship(),
        tictactoe(),
        rps(),
        rps_reto(),
        adivina(),
        adivina_chat(),
        ahorcado(),
        ahorcado_chat(),
        palabra(),
        palabra_chat(),
        verdad_reto(),
        trivia(),
        uno(),
        meme(),
    ]
}
