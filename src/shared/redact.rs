use std::fmt;

/// Redact a secret to a fixed-length masked string.
pub fn secret(value: impl AsRef<str>) -> Redacted {
    Redacted(value.as_ref().to_string())
}

#[derive(Clone)]
pub struct Redacted(String);

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<redacted len={}>", self.0.len())
    }
}

impl fmt::Display for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "***")
    }
}

/// Never log any portion of a Discord token.
pub fn discord_token(_token: &str) -> String {
    "<redacted>".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacted_display_is_masked() {
        assert_eq!(secret("super-secret").to_string(), "***");
    }

    #[test]
    fn token_redaction_hides_all_parts() {
        let t = "MTEx.very.long.token";
        let redacted = discord_token(t);
        assert_eq!(redacted, "<redacted>");
        assert!(!redacted.contains("MTEx"));
        assert!(!redacted.contains("token"));
    }
}
