use axum::{
    extract::{Query, State},
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::integrations::spotify::{save_tokens, SpotifyClient};
use crate::persistence::pool::DbPool;
use crate::persistence::repositories::SpotifyStateRepository;

#[derive(Clone)]
pub struct CallbackState {
    pub pool: DbPool,
    pub spotify: SpotifyClient,
}

#[derive(Debug, Deserialize)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub fn router(state: Arc<CallbackState>, callback_path: &str) -> Router {
    let callback_path = if callback_path.is_empty() {
        "/callback"
    } else {
        callback_path
    };
    Router::new()
        .route("/health", get(health))
        .route(callback_path, get(callback))
        .with_state(state)
}

async fn health() -> impl IntoResponse {
    Html("ok")
}

async fn callback(
    State(state): State<Arc<CallbackState>>,
    Query(query): Query<CallbackQuery>,
) -> impl IntoResponse {
    if let Some(error) = query.error {
        return Html(format!("Error: {}", html_escape(&error)));
    }
    let (Some(code), Some(state_value)) = (query.code, query.state) else {
        return Html("Missing code/state".to_string());
    };

    let now = chrono::Utc::now().timestamp();
    let user_id = match SpotifyStateRepository::consume(&state.pool, &state_value, now).await {
        Ok(Some(id)) => id,
        _ => return Html("Invalid or expired state".to_string()),
    };

    match state.spotify.exchange_code(&code).await {
        Ok(tokens) => match save_tokens(&state.pool, user_id, tokens).await {
            Ok(()) => Html("Spotify connected. You can return to Discord.".to_string()),
            Err(_) => Html("Token storage failed".to_string()),
        },
        Err(_) => Html("Token exchange failed".to_string()),
    }
}

fn html_escape(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::html_escape;

    #[test]
    fn error_page_escapes_untrusted_input() {
        let escaped = html_escape("<img src=x onerror=alert(1)>&\"'");
        assert!(!escaped.contains("<img"));
        assert!(escaped.contains("&lt;img"));
        assert!(escaped.contains("&amp;"));
        assert!(escaped.contains("&quot;"));
        assert!(escaped.contains("&#39;"));
    }
}
