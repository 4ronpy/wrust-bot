use std::fmt;
use thiserror::Error;

/// Top-level bot error type.
///
/// Each variant represents an error class that the command handler can map to
/// a safe public message. We intentionally avoid embedding tokens, SQL, or
/// external payloads in the display text.
#[derive(Error)]
pub enum BotError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("database error")]
    Database(#[from] sqlx::Error),

    #[error("HTTP request failed")]
    Http(#[from] reqwest::Error),

    #[error("Discord client error")]
    Discord(#[from] serenity::Error),

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("not found")]
    NotFound,

    #[error("permission denied")]
    PermissionDenied,

    #[error("rate limited")]
    RateLimited,

    #[error("internal error")]
    Internal,
}

impl BotError {
    /// Message shown to end users. Never includes technical details.
    pub fn public_message(&self) -> String {
        match self {
            BotError::Config(_) => "La configuración del bot no es válida.".into(),
            BotError::Database(_) => "Error al acceder a la base de datos.".into(),
            BotError::Http(_) => "Error al contactar un servicio externo.".into(),
            BotError::Discord(_) => "Error de Discord.".into(),
            BotError::InvalidInput(msg) => format!("Entrada no válida: {msg}"),
            BotError::NotFound => "No encontrado.".into(),
            BotError::PermissionDenied => "No tienes permiso para hacer eso.".into(),
            BotError::RateLimited => "Demasiadas solicitudes; espera un momento.".into(),
            BotError::Internal => "Error interno del bot.".into(),
        }
    }

    /// Detail written to internal logs only. Never sent to users.
    pub fn log_detail(&self) -> String {
        match self {
            BotError::Database(error) => format!("database error: {error}"),
            BotError::Http(error) => {
                let status = error
                    .status()
                    .map(|status| status.as_u16().to_string())
                    .unwrap_or_else(|| "none".into());
                let host = error
                    .url()
                    .and_then(|url| url.host_str().map(str::to_string))
                    .unwrap_or_else(|| "none".into());
                format!("http error: status={status} host={host}")
            }
            BotError::Discord(error) => format!("discord error: {error}"),
            BotError::InvalidInput(message) => format!("invalid input: {message}"),
            _ => self.to_string(),
        }
    }

    /// Whether the error is likely transient and the caller may retry.
    pub fn is_transient(&self) -> bool {
        matches!(
            self,
            BotError::Http(_) | BotError::Database(_) | BotError::RateLimited
        )
    }
}

/// Internal result alias used across the crate.
pub type Result<T, E = BotError> = std::result::Result<T, E>;

// Manual Debug to avoid leaking details while preserving error classification.
impl fmt::Debug for BotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let class = match self {
            BotError::Config(_) => "configuration",
            BotError::Database(_) => "database",
            BotError::Http(_) => "http",
            BotError::Discord(_) => "discord",
            BotError::InvalidInput(_) => "invalid_input",
            BotError::NotFound => "not_found",
            BotError::PermissionDenied => "permission_denied",
            BotError::RateLimited => "rate_limited",
            BotError::Internal => "internal",
        };
        f.debug_struct("BotError").field("class", &class).finish()
    }
}
