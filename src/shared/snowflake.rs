/// Helpers for Discord snowflake IDs.
pub fn to_i64(id: u64) -> i64 {
    id as i64
}

pub fn from_i64(id: i64) -> u64 {
    id as u64
}

/// Build a deterministic pair key matching the Python stores:
/// smaller ID first, larger second, separated by a colon.
pub fn pair_key(a: u64, b: u64) -> String {
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    format!("{a}_{b}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_key_is_order_independent() {
        assert_eq!(pair_key(3, 7), "3_7");
        assert_eq!(pair_key(7, 3), "3_7");
    }

    #[test]
    fn snowflake_roundtrip() {
        let id = 689868392358084629_u64;
        assert_eq!(from_i64(to_i64(id)), id);
    }
}
