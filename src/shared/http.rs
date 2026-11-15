use crate::error::{BotError, Result};
use crate::shared::validation::validate_public_url;

/// Shared HTTP client with safe defaults.
///
/// - Timeout to avoid hanging on misbehaving GIF or image providers.
/// - HTTPS only via reqwest `rustls-tls` feature.
pub fn http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .connect_timeout(std::time::Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))
        .build()
        .map_err(|e| BotError::Config(format!("HTTP client: {e}")))
}

/// Download a resource from a public URL with size limit.
pub async fn fetch_bytes(client: &reqwest::Client, url: &str, max_bytes: usize) -> Result<Vec<u8>> {
    let url = crate::shared::validation::validate_public_url(url)?;
    let response = client.get(url).send().await.map_err(BotError::Http)?;

    validate_public_url(response.url().as_str())?;
    let status = response.status();
    if !status.is_success() {
        return Err(BotError::InvalidInput(format!("HTTP {status}")));
    }

    let bytes = response.bytes().await.map_err(BotError::Http)?.to_vec();

    if bytes.len() > max_bytes {
        return Err(BotError::InvalidInput("archivo demasiado grande".into()));
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_private_url() {
        let client = http_client().unwrap();
        let result = fetch_bytes(&client, "http://localhost/secret", 1024).await;
        assert!(matches!(result, Err(BotError::InvalidInput(_))));
    }
}
