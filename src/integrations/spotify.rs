use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde_json::{json, Value};

use crate::error::{BotError, Result};
use crate::persistence::pool::DbPool;
use crate::persistence::repositories::{SpotifyToken, SpotifyTokenRepository};

const ACCOUNTS_BASE: &str = "https://accounts.spotify.com";
const API_BASE: &str = "https://api.spotify.com/v1";
pub const SCOPES: &[&str] = &[
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
    "user-read-recently-played",
];

#[derive(Debug, Clone)]
pub struct Track {
    pub name: String,
    pub uri: String,
    pub artists: String,
    pub url: Option<String>,
    pub image: Option<String>,
}

#[derive(Clone)]
pub struct SpotifyClient {
    http: reqwest::Client,
    client_id: String,
    client_secret: String,
    redirect_uri: String,
}

impl SpotifyClient {
    pub fn new(
        http: reqwest::Client,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> Self {
        Self {
            http,
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            redirect_uri: redirect_uri.into(),
        }
    }

    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }

    pub fn auth_url(&self, state: &str) -> String {
        let mut url =
            url::Url::parse(&format!("{ACCOUNTS_BASE}/authorize")).expect("spotify auth url");
        url.query_pairs_mut()
            .append_pair("client_id", &self.client_id)
            .append_pair("response_type", "code")
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("scope", &SCOPES.join(" "))
            .append_pair("state", state)
            .append_pair("show_dialog", "true");
        url.into()
    }

    fn basic_auth(&self) -> String {
        base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", self.client_id, self.client_secret))
    }

    pub async fn exchange_code(&self, code: &str) -> Result<TokenResponse> {
        let response = self
            .http
            .post(format!("{ACCOUNTS_BASE}/api/token"))
            .header("Authorization", format!("Basic {}", self.basic_auth()))
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", self.redirect_uri.as_str()),
            ])
            .send()
            .await?;

        let status = response.status();
        let payload: Value = match response.json().await {
            Ok(payload) => payload,
            Err(error) if status.is_success() => return Err(BotError::Http(error)),
            Err(_) => json!({}),
        };
        if !status.is_success() {
            return Err(BotError::InvalidInput(format!(
                "Spotify rechazó el código: {}",
                payload
                    .get("error_description")
                    .and_then(Value::as_str)
                    .unwrap_or("respuesta inválida")
            )));
        }

        TokenResponse::from_value(payload)
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenResponse> {
        let response = self
            .http
            .post(format!("{ACCOUNTS_BASE}/api/token"))
            .header("Authorization", format!("Basic {}", self.basic_auth()))
            .form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
            ])
            .send()
            .await?;

        let status = response.status();
        let payload: Value = match response.json().await {
            Ok(payload) => payload,
            Err(error) if status.is_success() => return Err(BotError::Http(error)),
            Err(_) => json!({}),
        };
        if !status.is_success() {
            return Err(BotError::InvalidInput(format!(
                "No se pudo refrescar Spotify: {}",
                payload
                    .get("error_description")
                    .and_then(Value::as_str)
                    .unwrap_or("respuesta inválida")
            )));
        }
        TokenResponse::from_value(payload)
    }

    pub async fn request(
        &self,
        access_token: &str,
        method: reqwest::Method,
        path: &str,
        params: &[(&str, String)],
        body: Option<Value>,
    ) -> Result<Value> {
        let mut request = self
            .http
            .request(method, format!("{API_BASE}{path}"))
            .bearer_auth(access_token)
            .query(params);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await?;
        let status = response.status();
        if status.as_u16() == 204 {
            return Ok(json!({}));
        }
        let payload: Value = match response.json().await {
            Ok(payload) => payload,
            Err(error) if status.is_success() => return Err(BotError::Http(error)),
            Err(_) => json!({}),
        };
        if status.as_u16() == 404 {
            return Err(BotError::InvalidInput(
                "No hay un dispositivo activo. Abre Spotify y reproduce algo.".into(),
            ));
        }
        if status.as_u16() == 401 {
            return Err(BotError::InvalidInput(
                "Tu sesión expiró. Usa /spotify conectar de nuevo.".into(),
            ));
        }
        if status.as_u16() == 403 {
            let message = payload
                .get("error")
                .and_then(|e| e.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if message.contains("Premium") {
                return Err(BotError::InvalidInput(
                    "Spotify Premium es requerido para controlar la reproducción.".into(),
                ));
            }
        }
        if !status.is_success() {
            let message = payload
                .get("error")
                .and_then(|e| e.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("Error de Spotify");
            return Err(BotError::InvalidInput(message.to_string()));
        }
        Ok(payload)
    }

    pub async fn search_tracks(
        &self,
        access_token: &str,
        query: &str,
        limit: u32,
    ) -> Result<Vec<Track>> {
        let payload = self
            .request(
                access_token,
                reqwest::Method::GET,
                "/search",
                &[
                    ("q", query.to_string()),
                    ("type", "track".into()),
                    ("limit", limit.to_string()),
                ],
                None,
            )
            .await?;
        Ok(payload
            .get("tracks")
            .and_then(|t| t.get("items"))
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(track_from_value).collect())
            .unwrap_or_default())
    }

    pub async fn best_track(&self, access_token: &str, query: &str) -> Result<Option<Track>> {
        let tracks = self.search_tracks(access_token, query, 8).await?;
        Ok(tracks.into_iter().max_by(|a, b| {
            score(query, a)
                .partial_cmp(&score(query, b))
                .unwrap_or(std::cmp::Ordering::Equal)
        }))
    }
}

fn score(query: &str, track: &Track) -> f64 {
    let haystack = format!("{} {}", track.name, track.artists).to_lowercase();
    let needle = query.to_lowercase();
    let base = similarity(&needle, &haystack);
    let mut bonus = 0.0;
    for token in needle.split_whitespace() {
        if !token.is_empty() && track.artists.to_lowercase().contains(token) {
            bonus = 0.15;
            break;
        }
    }
    base * 0.7 + bonus
}

fn similarity(a: &str, b: &str) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut matches = 0usize;
    let mut used = vec![false; b.len()];
    for ch in &a {
        if let Some(pos) = b
            .iter()
            .enumerate()
            .find(|(i, other)| !used[*i] && *other == ch)
            .map(|(i, _)| i)
        {
            used[pos] = true;
            matches += 1;
        }
    }
    (2.0 * matches as f64) / (a.len() + b.len()) as f64
}

fn track_from_value(value: &Value) -> Option<Track> {
    let name = value.get("name")?.as_str()?.to_string();
    let uri = value.get("uri")?.as_str()?.to_string();
    let artists = value
        .get("artists")
        .and_then(Value::as_array)
        .map(|artists| {
            artists
                .iter()
                .filter_map(|a| a.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let url = value
        .get("external_urls")
        .and_then(|u| u.get("spotify"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let image = value
        .get("album")
        .and_then(|a| a.get("images"))
        .and_then(Value::as_array)
        .and_then(|images| images.first())
        .and_then(|i| i.get("url"))
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(Track {
        name,
        uri,
        artists,
        url,
        image,
    })
}

pub fn extract_playlist_id(value: &str) -> Option<String> {
    let value = value.trim();
    if let Some(rest) = value.strip_prefix("spotify:playlist:") {
        return Some(rest.to_string());
    }
    if let Some(rest) = value.split(":playlist:").nth(1) {
        return Some(rest.to_string());
    }
    if let Some(rest) = value.split("open.spotify.com/playlist/").nth(1) {
        let id = rest.split(['?', '/']).next().unwrap_or_default();
        if id.len() >= 20 {
            return Some(id.to_string());
        }
        return None;
    }
    if value.len() >= 20
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Some(value.to_string());
    }
    None
}

pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub scope: Option<String>,
    pub expires_in: i64,
}

impl TokenResponse {
    fn from_value(payload: Value) -> Result<Self> {
        let access_token = payload
            .get("access_token")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if access_token.is_empty() {
            return Err(BotError::InvalidInput(
                "Spotify no devolvió un token de acceso válido.".into(),
            ));
        }
        Ok(Self {
            access_token,
            refresh_token: payload
                .get("refresh_token")
                .and_then(Value::as_str)
                .map(str::to_string),
            scope: payload
                .get("scope")
                .and_then(Value::as_str)
                .map(str::to_string),
            expires_in: payload
                .get("expires_in")
                .and_then(Value::as_i64)
                .unwrap_or(3600),
        })
    }
}

/// Returns a valid access token, refreshing and persisting it when necessary.
pub async fn access_token(pool: &DbPool, client: &SpotifyClient, user_id: i64) -> Result<String> {
    let Some(tokens) = SpotifyTokenRepository::get(pool, user_id).await? else {
        return Err(BotError::InvalidInput(
            "No estás conectado. Usa /spotify conectar.".into(),
        ));
    };

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    if tokens.expires_at <= now + 60 {
        let refreshed = client.refresh(&tokens.refresh_token).await?;
        let updated = SpotifyToken {
            user_id,
            access_token: refreshed.access_token.clone(),
            refresh_token: refreshed
                .refresh_token
                .clone()
                .unwrap_or(tokens.refresh_token),
            scope: refreshed.scope.clone().or(tokens.scope),
            expires_at: now + refreshed.expires_in,
        };
        SpotifyTokenRepository::upsert(pool, &updated).await?;
        Ok(refreshed.access_token)
    } else {
        Ok(tokens.access_token)
    }
}

pub async fn save_tokens(pool: &DbPool, user_id: i64, response: TokenResponse) -> Result<()> {
    if response.access_token.trim().is_empty() {
        return Err(BotError::InvalidInput(
            "Spotify no devolvió un token de acceso válido.".into(),
        ));
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    SpotifyTokenRepository::upsert(
        pool,
        &SpotifyToken {
            user_id,
            access_token: response.access_token,
            refresh_token: response.refresh_token.unwrap_or_default(),
            scope: response.scope,
            expires_at: now + response.expires_in,
        },
    )
    .await
}
