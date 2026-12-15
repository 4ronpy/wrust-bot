use poise::serenity_prelude as serenity;
use serde_json::json;

use crate::app::Data;
use crate::discord::responses;
use crate::error::{BotError, Result};
use crate::integrations::spotify::{access_token, extract_playlist_id, save_tokens, Track};
use crate::persistence::repositories::{
    SpotifyStateRepository, SpotifyTokenRepository, SpotifyWhitelistRepository,
};

const SPOTIFY_GREEN: u32 = 0x1DB954;

fn client<'a>(
    ctx: &'a crate::discord::Context<'a>,
) -> Result<&'a crate::integrations::spotify::SpotifyClient> {
    ctx.data()
        .spotify
        .as_ref()
        .ok_or_else(|| BotError::InvalidInput("Spotify no está configurado en el servidor.".into()))
}

async fn login_allowed(ctx: crate::discord::Context<'_>) -> Result<bool> {
    if ctx.data().config.is_owner(ctx.author().id.get()) {
        return Ok(true);
    }
    SpotifyWhitelistRepository::is_allowed(&ctx.data().pool, ctx.author().id.get() as i64).await
}

fn track_embed(title: &str, track: &Track) -> serenity::CreateEmbed {
    let mut embed = responses::embed_colored(title, SPOTIFY_GREEN)
        .description(format!("**{}**\n{}", track.name, track.artists));
    if let Some(url) = &track.url {
        embed = embed.field("Spotify", url.clone(), false);
    }
    if let Some(image) = &track.image {
        embed = embed.thumbnail(image);
    }
    embed
}

async fn send_embed(ctx: crate::discord::Context<'_>, embed: serenity::CreateEmbed) -> Result<()> {
    responses::reply_embed_ephemeral(ctx, embed).await
}

async fn send_error(ctx: crate::discord::Context<'_>, message: impl Into<String>) -> Result<()> {
    send_embed(ctx, responses::error_embed("Spotify", message)).await
}

/// Comandos de Spotify
#[poise::command(
    slash_command,
    prefix_command,
    aliases("s"),
    subcommands(
        "conectar",
        "completar",
        "status",
        "desconectar",
        "play",
        "pause",
        "resume",
        "siguiente",
        "prev",
        "volume",
        "search",
        "queue",
        "playlist",
        "shuffle",
        "repeat",
        "whitelist"
    ),
    category = "Spotify",
    description_localized("es-ES", "Comandos de Spotify")
)]
pub async fn spotify(ctx: crate::discord::Context<'_>) -> Result<()> {
    send_embed(
        ctx,
        responses::embed_colored("Spotify", SPOTIFY_GREEN)
            .description("Usa `/spotify conectar` o `/spotify help` para ver los subcomandos."),
    )
    .await
}

/// Gestión de la whitelist de Spotify
#[poise::command(
    slash_command,
    prefix_command,
    subcommands("add", "remove", "list"),
    category = "Spotify",
    description_localized("es-ES", "Gestión de la whitelist de Spotify")
)]
pub async fn whitelist(ctx: crate::discord::Context<'_>) -> Result<()> {
    send_embed(
        ctx,
        responses::embed_colored("Spotify whitelist", SPOTIFY_GREEN)
            .description("Usa `/spotify whitelist add/remove/list`."),
    )
    .await
}

/// Añadir usuario a la whitelist
#[poise::command(
    slash_command,
    prefix_command,
    category = "Spotify",
    description_localized("es-ES", "Añadir usuario a la whitelist")
)]
pub async fn add(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario"] #[description_localized("es-ES", "Usuario")] user: serenity::User,
) -> Result<()> {
    if matches!(ctx, crate::discord::Context::Prefix(_)) {
        return send_error(ctx, "Usa `/spotify whitelist add` en slash.").await;
    }

    if !ctx.data().config.is_owner(ctx.author().id.get()) {
        return send_error(ctx, "Solo el owner puede usar esto.").await;
    }
    SpotifyWhitelistRepository::add(&ctx.data().pool, user.id.get() as i64).await?;
    send_embed(
        ctx,
        responses::success_embed("Spotify", format!("Agregado: {}", user.id)),
    )
    .await
}

/// Quitar usuario de la whitelist
#[poise::command(
    slash_command,
    prefix_command,
    category = "Spotify",
    description_localized("es-ES", "Quitar usuario de la whitelist")
)]
pub async fn remove(
    ctx: crate::discord::Context<'_>,
    #[description = "Usuario"] #[description_localized("es-ES", "Usuario")] user: serenity::User,
) -> Result<()> {
    if matches!(ctx, crate::discord::Context::Prefix(_)) {
        return send_error(ctx, "Usa `/spotify whitelist remove` en slash.").await;
    }

    if !ctx.data().config.is_owner(ctx.author().id.get()) {
        return send_error(ctx, "Solo el owner puede usar esto.").await;
    }
    SpotifyWhitelistRepository::remove(&ctx.data().pool, user.id.get() as i64).await?;
    send_embed(
        ctx,
        responses::success_embed("Spotify", format!("Removido: {}", user.id)),
    )
    .await
}

/// Listar whitelist
#[poise::command(
    slash_command,
    prefix_command,
    category = "Spotify",
    description_localized("es-ES", "Listar whitelist")
)]
pub async fn list(ctx: crate::discord::Context<'_>) -> Result<()> {
    if matches!(ctx, crate::discord::Context::Prefix(_)) {
        return send_error(ctx, "Usa `/spotify whitelist list` en slash.").await;
    }

    if !ctx.data().config.is_owner(ctx.author().id.get()) {
        return send_error(ctx, "Solo el owner puede usar esto.").await;
    }
    let users = SpotifyWhitelistRepository::list(&ctx.data().pool).await?;
    if users.is_empty() {
        return send_error(ctx, "Whitelist vacía.").await;
    }
    let lines = users
        .iter()
        .take(50)
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    send_embed(
        ctx,
        responses::embed_colored("Spotify whitelist", SPOTIFY_GREEN).description(lines),
    )
    .await
}

/// Vincular tu cuenta de Spotify
#[poise::command(
    slash_command,
    prefix_command,
    aliases("con", "login"),
    category = "Spotify",
    description_localized("es-ES", "Vincular tu cuenta de Spotify")
)]
pub async fn conectar(ctx: crate::discord::Context<'_>) -> Result<()> {
    if matches!(ctx, crate::discord::Context::Prefix(_)) {
        return send_error(
            ctx,
            "Usa `/spotify conectar` para vincular tu cuenta de forma segura.",
        )
        .await;
    }

    if !login_allowed(ctx).await? {
        return send_error(ctx, "Acceso en beta. No estás en la whitelist.").await;
    }
    let spotify = client(&ctx)?.clone();
    let state = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let expires = chrono::Utc::now().timestamp() + 180;
    SpotifyStateRepository::create(
        &ctx.data().pool,
        &state,
        ctx.author().id.get() as i64,
        expires,
    )
    .await?;
    let url = spotify.auth_url(&state);
    let embed = responses::embed_colored("Conectar Spotify", SPOTIFY_GREEN)
        .description(
            "**Paso 1:** Presiona **Abrir Spotify**.\n\
             **Paso 2:** Inicia sesión y autoriza.\n\
             **Paso 3:** En la página, presiona **Copiar**.\n\
             **Paso 4:** Aquí, usa `/spotify completar <code> <state>`.\n\n\
             ⚠️ **No compartas ese texto con nadie.** Es privado.",
        )
        .field("Enlace de autorización", url.clone(), false);
    let button = serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new_link(url).label("Abrir Spotify")
    ]);
    let reply = poise::CreateReply::default()
        .embed(embed)
        .components(vec![button])
        .ephemeral(true);
    ctx.send(reply).await.map_err(BotError::Discord)?;
    Ok(())
}

/// Finalizar la conexión con CODE y STATE
#[poise::command(
    slash_command,
    prefix_command,
    aliases("finish"),
    category = "Spotify",
    description_localized("es-ES", "Finalizar la conexión con CODE y STATE")
)]
pub async fn completar(
    ctx: crate::discord::Context<'_>,
    #[description = "CODE"] #[description_localized("es-ES", "CODE")] code: String,
    #[description = "STATE"] #[description_localized("es-ES", "STATE")] state: String,
) -> Result<()> {
    if matches!(ctx, crate::discord::Context::Prefix(_)) {
        return send_error(
            ctx,
            "Usa `/spotify completar` para finalizar de forma segura.",
        )
        .await;
    }

    if !login_allowed(ctx).await? {
        return send_error(ctx, "Acceso en beta. No estás en la whitelist.").await;
    }
    let now = chrono::Utc::now().timestamp();
    let user_id = SpotifyStateRepository::consume(&ctx.data().pool, &state, now)
        .await?
        .ok_or_else(|| {
            BotError::InvalidInput(
                "STATE inválido o expirado. Usa /spotify conectar otra vez.".into(),
            )
        })?;
    if user_id != ctx.author().id.get() as i64 {
        return send_error(ctx, "STATE inválido o expirado.").await;
    }
    let spotify = client(&ctx)?.clone();
    let tokens = spotify.exchange_code(&code).await?;
    save_tokens(&ctx.data().pool, user_id, tokens).await?;
    send_embed(
        ctx,
        responses::success_embed("Spotify", "Spotify conectado correctamente."),
    )
    .await
}

/// Estado de la conexión de Spotify
#[poise::command(
    slash_command,
    prefix_command,
    aliases("estado"),
    category = "Spotify",
    description_localized("es-ES", "Estado de la conexión de Spotify")
)]
pub async fn status(ctx: crate::discord::Context<'_>) -> Result<()> {
    let tokens =
        SpotifyTokenRepository::get(&ctx.data().pool, ctx.author().id.get() as i64).await?;
    let Some(tokens) = tokens else {
        return send_error(ctx, "No estás conectado.").await;
    };
    let expires = (tokens.expires_at - chrono::Utc::now().timestamp()).max(0) / 60;
    send_embed(
        ctx,
        responses::embed_colored("Spotify", SPOTIFY_GREEN).description(format!(
            "Cuenta conectada.\nToken expira en ~{expires} min.\nUsa /spotify desconectar para cerrar sesión."
        )),
    )
    .await
}

/// Desconectar Spotify
#[poise::command(
    slash_command,
    prefix_command,
    aliases("off", "logout"),
    category = "Spotify",
    description_localized("es-ES", "Desconectar Spotify")
)]
pub async fn desconectar(ctx: crate::discord::Context<'_>) -> Result<()> {
    SpotifyTokenRepository::delete(&ctx.data().pool, ctx.author().id.get() as i64).await?;
    send_embed(
        ctx,
        responses::success_embed("Spotify", "Spotify desconectado."),
    )
    .await
}

async fn token_for(
    ctx: crate::discord::Context<'_>,
) -> Result<(String, crate::integrations::spotify::SpotifyClient)> {
    let spotify = client(&ctx)?.clone();
    let token = access_token(&ctx.data().pool, &spotify, ctx.author().id.get() as i64).await?;
    Ok((token, spotify))
}

async fn play_query(ctx: crate::discord::Context<'_>, query: &str) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    let track = spotify
        .best_track(&token, query)
        .await?
        .ok_or_else(|| BotError::InvalidInput("No encontré resultados.".into()))?;
    spotify
        .request(
            &token,
            reqwest::Method::PUT,
            "/me/player/play",
            &[],
            Some(json!({ "uris": [track.uri] })),
        )
        .await?;
    send_embed(ctx, track_embed("Reproduciendo", &track)).await
}

/// Reproduce una canción
#[poise::command(
    slash_command,
    prefix_command,
    aliases("p"),
    category = "Spotify",
    description_localized("es-ES", "Reproduce una canción")
)]
pub async fn play(
    ctx: crate::discord::Context<'_>,
    #[description = "Búsqueda"] #[description_localized("es-ES", "Búsqueda")]
    #[rest]
    query: Option<String>,
) -> Result<()> {
    if let Some(query) = query {
        return play_query(ctx, &query).await;
    }
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(&token, reqwest::Method::PUT, "/me/player/play", &[], None)
        .await?;
    send_embed(ctx, responses::success_embed("Spotify", "Reproduciendo.")).await
}

/// Pausa la reproducción
#[poise::command(
    slash_command,
    prefix_command,
    aliases("pa", "stop"),
    category = "Spotify",
    description_localized("es-ES", "Pausa la reproducción")
)]
pub async fn pause(ctx: crate::discord::Context<'_>) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(&token, reqwest::Method::PUT, "/me/player/pause", &[], None)
        .await?;
    send_embed(ctx, responses::success_embed("Spotify", "Pausado.")).await
}

/// Reanuda la reproducción
#[poise::command(
    slash_command,
    prefix_command,
    aliases("r"),
    category = "Spotify",
    description_localized("es-ES", "Reanuda la reproducción")
)]
pub async fn resume(ctx: crate::discord::Context<'_>) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(&token, reqwest::Method::PUT, "/me/player/play", &[], None)
        .await?;
    send_embed(ctx, responses::success_embed("Spotify", "Reanudado.")).await
}

/// Siguiente pista
#[poise::command(
    slash_command,
    prefix_command,
    aliases("n", "next", "skip"),
    category = "Spotify",
    description_localized("es-ES", "Siguiente pista")
)]
pub async fn siguiente(ctx: crate::discord::Context<'_>) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(&token, reqwest::Method::POST, "/me/player/next", &[], None)
        .await?;
    send_embed(ctx, responses::success_embed("Spotify", "Siguiente pista.")).await
}

/// Pista anterior
#[poise::command(
    slash_command,
    prefix_command,
    aliases("b", "back"),
    category = "Spotify",
    description_localized("es-ES", "Pista anterior")
)]
pub async fn prev(ctx: crate::discord::Context<'_>) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(
            &token,
            reqwest::Method::POST,
            "/me/player/previous",
            &[],
            None,
        )
        .await?;
    send_embed(ctx, responses::success_embed("Spotify", "Pista anterior.")).await
}

/// Ajusta el volumen
#[poise::command(
    slash_command,
    prefix_command,
    aliases("v", "vol"),
    category = "Spotify",
    description_localized("es-ES", "Ajusta el volumen")
)]
pub async fn volume(
    ctx: crate::discord::Context<'_>,
    #[description = "Porcentaje 0-100"] #[description_localized("es-ES", "Porcentaje 0-100")] percent: i64,
) -> Result<()> {
    let percent = percent.clamp(0, 100);
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(
            &token,
            reqwest::Method::PUT,
            "/me/player/volume",
            &[("volume_percent", percent.to_string())],
            None,
        )
        .await?;
    send_embed(
        ctx,
        responses::success_embed("Spotify", format!("Volumen: {percent}%")),
    )
    .await
}

/// Busca canciones
#[poise::command(
    slash_command,
    prefix_command,
    aliases("sr"),
    category = "Spotify",
    description_localized("es-ES", "Busca canciones")
)]
pub async fn search(
    ctx: crate::discord::Context<'_>,
    #[description = "Búsqueda"] #[description_localized("es-ES", "Búsqueda")]
    #[rest]
    query: String,
) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    let tracks = spotify.search_tracks(&token, &query, 5).await?;
    if tracks.is_empty() {
        return send_error(ctx, "No encontré resultados.").await;
    }
    let lines = tracks
        .iter()
        .enumerate()
        .map(|(i, t)| {
            format!(
                "{}. {} - {}\n{}",
                i + 1,
                t.name,
                t.artists,
                t.url.clone().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut embed =
        responses::embed_colored("Resultados de Spotify", SPOTIFY_GREEN).description(lines);
    if let Some(image) = tracks.first().and_then(|t| t.image.clone()) {
        embed = embed.thumbnail(image);
    }
    send_embed(ctx, embed).await
}

/// Añade una canción a la cola
#[poise::command(
    slash_command,
    prefix_command,
    aliases("q"),
    category = "Spotify",
    description_localized("es-ES", "Añade una canción a la cola")
)]
pub async fn queue(
    ctx: crate::discord::Context<'_>,
    #[description = "Búsqueda"] #[description_localized("es-ES", "Búsqueda")]
    #[rest]
    query: String,
) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    let track = spotify
        .best_track(&token, &query)
        .await?
        .ok_or_else(|| BotError::InvalidInput("No encontré resultados.".into()))?;
    spotify
        .request(
            &token,
            reqwest::Method::POST,
            "/me/player/queue",
            &[("uri", track.uri.clone())],
            None,
        )
        .await?;
    send_embed(ctx, track_embed("En cola", &track)).await
}

/// Reproduce una playlist
#[poise::command(
    slash_command,
    prefix_command,
    aliases("pl"),
    category = "Spotify",
    description_localized("es-ES", "Reproduce una playlist")
)]
pub async fn playlist(
    ctx: crate::discord::Context<'_>,
    #[description = "Nombre, link o ID"] #[description_localized("es-ES", "Nombre, link o ID")]
    #[rest]
    playlist: String,
) -> Result<()> {
    let (token, spotify) = token_for(ctx).await?;
    let (playlist_id, info) = if let Some(id) = extract_playlist_id(&playlist) {
        let info = spotify
            .request(
                &token,
                reqwest::Method::GET,
                &format!("/playlists/{id}"),
                &[],
                None,
            )
            .await?;
        (id, info)
    } else {
        let payload = spotify
            .request(
                &token,
                reqwest::Method::GET,
                "/search",
                &[
                    ("q", playlist.clone()),
                    ("type", "playlist".into()),
                    ("limit", "8".into()),
                ],
                None,
            )
            .await?;
        let items = payload
            .get("playlists")
            .and_then(|p| p.get("items"))
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        let item = items
            .into_iter()
            .find(|item| item.get("uri").and_then(|u| u.as_str()).is_some())
            .ok_or_else(|| {
                BotError::InvalidInput("No encontré playlists con ese nombre.".into())
            })?;
        let id = item
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        (id, item)
    };
    let context_uri = info
        .get("uri")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("spotify:playlist:{playlist_id}"));
    spotify
        .request(
            &token,
            reqwest::Method::PUT,
            "/me/player/play",
            &[],
            Some(json!({ "context_uri": context_uri })),
        )
        .await?;
    let name = info
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Playlist");
    let owner = info
        .get("owner")
        .and_then(|o| o.get("display_name"))
        .and_then(|v| v.as_str())
        .unwrap_or("Spotify");
    send_embed(
        ctx,
        responses::embed_colored("Reproduciendo playlist", SPOTIFY_GREEN)
            .description(format!("**{name}**\npor {owner}")),
    )
    .await
}

/// Activa o desactiva shuffle
#[poise::command(
    slash_command,
    prefix_command,
    aliases("sh"),
    category = "Spotify",
    description_localized("es-ES", "Activa o desactiva shuffle")
)]
pub async fn shuffle(
    ctx: crate::discord::Context<'_>,
    #[description = "on/off"] #[description_localized("es-ES", "on/off")] state: String,
) -> Result<()> {
    let value = match state.to_lowercase().as_str() {
        "on" | "true" | "1" | "si" | "sí" | "yes" => "true",
        "off" | "false" | "0" | "no" => "false",
        _ => return send_error(ctx, "Usa on/off para shuffle.").await,
    };
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(
            &token,
            reqwest::Method::PUT,
            "/me/player/shuffle",
            &[("state", value.to_string())],
            None,
        )
        .await?;
    let label = if value == "true" {
        "Activado"
    } else {
        "Desactivado"
    };
    send_embed(
        ctx,
        responses::success_embed("Spotify", format!("Shuffle: {label}")),
    )
    .await
}

/// Configura repetición
#[poise::command(
    slash_command,
    prefix_command,
    aliases("rep"),
    category = "Spotify",
    description_localized("es-ES", "Configura repetición")
)]
pub async fn repeat(
    ctx: crate::discord::Context<'_>,
    #[description = "off/track/context"] #[description_localized("es-ES", "off/track/context")] mode: String,
) -> Result<()> {
    let value = mode.to_lowercase();
    if !["off", "track", "context"].contains(&value.as_str()) {
        return send_error(ctx, "Usa off, track o context.").await;
    }
    let (token, spotify) = token_for(ctx).await?;
    spotify
        .request(
            &token,
            reqwest::Method::PUT,
            "/me/player/repeat",
            &[("state", value.clone())],
            None,
        )
        .await?;
    send_embed(
        ctx,
        responses::success_embed("Spotify", format!("Repeat: {value}")),
    )
    .await
}

/// Reproduce una canción por búsqueda
#[poise::command(
    slash_command,
    prefix_command,
    category = "Spotify",
    description_localized("es-ES", "Reproduce una canción por búsqueda")
)]
pub async fn sp(
    ctx: crate::discord::Context<'_>,
    #[description = "Búsqueda"] #[description_localized("es-ES", "Búsqueda")]
    #[rest]
    query: String,
) -> Result<()> {
    play_query(ctx, &query).await
}

pub fn command_tree() -> Vec<poise::Command<Data, crate::error::BotError>> {
    vec![spotify(), sp()]
}
