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
    const WORDS: &[&str] = &[
        "PYTHON",
        "DISCORD",
        "PROGRAMAR",
        "COMPUTADORA",
        "VIDEOJUEGO",
        "INTERNET",
        "SERVIDOR",
        "CODIGO",
        "DESARROLLAR",
        "SOFTWARE",
        "APLICACION",
        "WEBSITE",
        "ALGORITMO",
        "FUNCION",
        "VARIABLE",
        "ELEFANTE",
        "JIRAFA",
        "COCODRILO",
        "MARIPOSA",
        "DELFIN",
        "PINGUINO",
        "TORTUGA",
        "TIGRE",
        "KOALA",
        "CANGURO",
        "BIBLIOTECA",
        "MONTAÑA",
        "OCEANO",
        "CASTILLO",
        "VEHICULO",
        "TELESCOPIO",
        "DINOSAURIO",
        "GALAXIA",
        "PLANETA",
        "VOLCAN",
        "CHOCOLATE",
        "HAMBURGUESA",
        "PIZZA",
        "HELADO",
        "LIMONADA",
        "AVENTURA",
        "MISTERIO",
        "AMISTAD",
        "LIBERTAD",
        "IMAGINACION",
    ];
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
    const WORDS: &[(&str, &[&str])] = &[
        (
            "ELEFANTE",
            &[
                "🐘 Animal grande con trompa",
                "🦴 Tiene colmillos de marfil",
                "🌍 Vive en África y Asia",
            ],
        ),
        (
            "PIZZA",
            &[
                "🍕 Comida italiana redonda",
                "🧀 Lleva queso derretido",
                "🍅 Se hace con masa y tomate",
            ],
        ),
        (
            "GUITARRA",
            &[
                "🎸 Instrumento musical",
                "🎵 Tiene 6 cuerdas",
                "🎤 Se usa en rock y pop",
            ],
        ),
        (
            "OCEANO",
            &[
                "🌊 Masa de agua salada",
                "🐟 Hogar de peces y ballenas",
                "🏖️ Rodea los continentes",
            ],
        ),
        (
            "COMPUTADORA",
            &[
                "💻 Máquina electrónica",
                "⌨️ Se usa con teclado y mouse",
                "💾 Procesa información",
            ],
        ),
        (
            "DINOSAURIO",
            &[
                "🦕 Reptil extinto",
                "🦴 Vivió hace millones de años",
                "🎬 Sale en Jurassic Park",
            ],
        ),
        (
            "CHOCOLATE",
            &[
                "🍫 Dulce de color marrón",
                "🌰 Se hace del cacao",
                "❤️ Regalo romántico común",
            ],
        ),
        (
            "TELEFONO",
            &[
                "📱 Dispositivo de comunicación",
                "📞 Se usa para llamar",
                "📲 Puede ser móvil",
            ],
        ),
        (
            "MARIPOSA",
            &[
                "🦋 Insecto que vuela",
                "🌸 Le gustan las flores",
                "🐛 Antes era oruga",
            ],
        ),
        (
            "VOLCAN",
            &[
                "🌋 Montaña que erupciona",
                "🔥 Expulsa lava caliente",
                "💨 Puede ser muy peligroso",
            ],
        ),
        (
            "RAINBOW",
            &[
                "🌈 Arco de colores",
                "☔ Aparece después de la lluvia",
                "🎨 Tiene 7 colores principales",
            ],
        ),
        (
            "CASTILLO",
            &[
                "🏰 Construcción medieval",
                "👑 Hogar de reyes y reinas",
                "🛡️ Tiene torres y murallas",
            ],
        ),
        (
            "UNICORNIO",
            &[
                "🦄 Criatura mágica",
                "✨ Tiene un cuerno en la frente",
                "🌈 Aparece en cuentos de hadas",
            ],
        ),
        (
            "COHETE",
            &[
                "🚀 Vehículo espacial",
                "⭐ Viaja al espacio",
                "🛸 Usa combustible para volar",
            ],
        ),
        (
            "BIBLIOTECA",
            &[
                "📚 Lugar lleno de libros",
                "🤫 Hay que estar en silencio",
                "📖 Se puede leer y estudiar",
            ],
        ),
    ];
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
) -> Result<()> {
    if !channel_allowed(ctx, "verdad_reto").await? {
        return Ok(());
    }
    let target = usuario
        .map(|m| m.mention().to_string())
        .unwrap_or_else(|| ctx.author().mention().to_string());
    let truths = [
        "¿Cuál ha sido tu mayor vergüenza en público?",
        "¿Qué hábito raro tienes que casi nadie conoce?",
        "¿Qué es lo más infantil que sigues haciendo?",
        "¿Qué mentira has dicho que más te pesa?",
        "¿Qué secreto absurdo guardas desde hace años?",
    ];
    let dares = [
        "Canta el coro de tu canción favorita en el chat (sin audio).",
        "Escribe un cumplido al azar para la última persona que habló.",
        "Cambia tu apodo por algo divertido durante 5 minutos.",
        "Cuenta un chiste malo ahora mismo.",
        "Habla solo con emojis por los próximos 3 mensajes.",
    ];
    let is_truth = rand::thread_rng().gen_bool(0.5);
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
        adivina(),
        ahorcado(),
        palabra(),
        verdad_reto(),
        meme(),
    ]
}
