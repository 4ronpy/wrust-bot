use crate::error::{BotError, Result};
use regex::Regex;
use std::sync::OnceLock;
use url::Url;

/// Reusable URL validator for external requests (GIFs, avatars, evidence).
///
/// Prevents SSRF by rejecting non-public schemes, private hosts and URLs
/// without an explicit host.
pub fn validate_public_url(input: &str) -> Result<Url> {
    static HTTP_RE: OnceLock<Regex> = OnceLock::new();
    let re = HTTP_RE.get_or_init(|| Regex::new(r"^(https?)://").expect("regex ok"));

    if !re.is_match(input) {
        return Err(BotError::InvalidInput("URL must use http or https".into()));
    }

    let url = Url::parse(input).map_err(|_| BotError::InvalidInput("URL no válida".into()))?;

    let host = url
        .host_str()
        .ok_or_else(|| BotError::InvalidInput("URL sin host".into()))?
        .to_lowercase();

    if host == "localhost"
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || host.starts_with("172.")
        || host == "[::1]"
    {
        return Err(BotError::InvalidInput(
            "URL apunta a una dirección privada".into(),
        ));
    }

    Ok(url)
}

/// Validates a Discord snowflake string and returns the u64 value.
pub fn parse_snowflake(input: &str) -> Result<u64> {
    input
        .trim()
        .parse::<u64>()
        .map_err(|_| BotError::InvalidInput("ID de Discord no válido".into()))
}

/// Validates that a string is non-empty and within length limits.
pub fn validate_length(input: &str, min: usize, max: usize) -> Result<()> {
    let len = input.chars().count();
    if len < min || len > max {
        return Err(BotError::InvalidInput(format!(
            "longitud fuera de rango ({min}-{max})"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_private_urls() {
        assert!(validate_public_url("http://localhost/foo").is_err());
        assert!(validate_public_url("http://127.0.0.1/").is_err());
        assert!(validate_public_url("http://10.0.0.1/").is_err());
        assert!(validate_public_url("http://192.168.1.1/").is_err());
    }

    #[test]
    fn accepts_public_https() {
        assert!(validate_public_url("https://cdn.discordapp.com/x.png").is_ok());
    }

    #[test]
    fn rejects_file_and_ftp() {
        assert!(validate_public_url("file:///etc/passwd").is_err());
        assert!(validate_public_url("ftp://example.com/x").is_err());
    }

    #[test]
    fn parses_valid_snowflake() {
        assert_eq!(
            parse_snowflake("689868392358084629").unwrap(),
            689868392358084629
        );
    }

    #[test]
    fn rejects_invalid_snowflake() {
        assert!(parse_snowflake("not-a-number").is_err());
    }
}
