use crate::error::{BotError, Result};
use regex::Regex;
use std::net::IpAddr;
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

    if host == "localhost" || host.ends_with(".localhost") {
        return Err(BotError::InvalidInput(
            "URL apunta a una dirección privada".into(),
        ));
    }
    if let Some(ip) = parse_host_ip(&host) {
        if !is_public_ip(ip) {
            return Err(BotError::InvalidInput(
                "URL apunta a una dirección privada".into(),
            ));
        }
    }

    Ok(url)
}

/// Validates a URL and every address it resolves to, so a public hostname
/// cannot point at private infrastructure after DNS resolution.
pub async fn validate_public_url_async(input: &str) -> Result<Url> {
    let url = validate_public_url(input)?;
    let Some(host) = url.host_str().map(str::to_string) else {
        return Err(BotError::InvalidInput("URL sin host".into()));
    };
    if parse_host_ip(&host).is_some() {
        return Ok(url);
    }

    let port = url.port_or_known_default().unwrap_or(443);
    let resolved = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|_| BotError::InvalidInput("No se pudo resolver el host".into()))?;
    let mut found = false;
    for address in resolved {
        found = true;
        if !is_public_ip(address.ip()) {
            return Err(BotError::InvalidInput(
                "URL apunta a una dirección privada".into(),
            ));
        }
    }
    if !found {
        return Err(BotError::InvalidInput(
            "URL apunta a una dirección privada".into(),
        ));
    }
    Ok(url)
}

fn parse_host_ip(host: &str) -> Option<IpAddr> {
    host.parse::<IpAddr>().ok().or_else(|| {
        host.strip_prefix('[')?
            .strip_suffix(']')?
            .parse::<IpAddr>()
            .ok()
    })
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            if a == 0 || a == 10 || a == 127 || a >= 224 {
                return false;
            }
            if a == 100 && (64..=127).contains(&b) {
                return false;
            }
            if a == 169 && b == 254 {
                return false;
            }
            if a == 172 && (16..=31).contains(&b) {
                return false;
            }
            if a == 192 && b == 168 {
                return false;
            }
            if a == 192 && b == 0 && c == 0 {
                return false;
            }
            if a == 198 && (b == 18 || b == 19) {
                return false;
            }
            if a == 198 && b == 51 && c == 100 {
                return false;
            }
            true
        }
        IpAddr::V6(v6) => {
            if v6.is_loopback() || v6.is_unspecified() {
                return false;
            }
            if let Some(v4) = v6.to_ipv4() {
                return is_public_ip(IpAddr::V4(v4));
            }
            let segments = v6.segments();
            if segments[0] & 0xfe00 == 0xfc00 || segments[0] & 0xffc0 == 0xfe80 {
                return false;
            }
            segments[0] & 0xff00 != 0xff00
        }
    }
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
        assert!(validate_public_url("https://172.217.16.14/x.png").is_ok());
    }

    #[test]
    fn rejects_other_private_ranges() {
        assert!(validate_public_url("http://172.16.0.1/").is_err());
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_public_url("http://0.0.0.0/").is_err());
        assert!(validate_public_url("http://[::1]/").is_err());
        assert!(validate_public_url("http://[::ffff:127.0.0.1]/").is_err());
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
