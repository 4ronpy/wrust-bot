use crate::persistence::pool::DbPool;
use std::env;
use url::Url;

/// URL for the isolated PostgreSQL test database.
pub fn test_database_url() -> Option<String> {
    let value = env::var("RUSTBOT_TEST_DATABASE_URL").ok()?;

    // Never fall back to the deployment DATABASE_URL. Integration tests must
    // target an explicitly isolated, loopback-only database.
    if !is_isolated_test_url(&value) {
        eprintln!(
            "SKIP: RUSTBOT_TEST_DATABASE_URL must use loopback and a database name containing `test`; DATABASE_URL is never used"
        );
        return None;
    }
    Some(value)
}

fn is_isolated_test_url(value: &str) -> bool {
    let Ok(parsed) = Url::parse(value) else {
        return false;
    };
    let local_host = matches!(parsed.host_str(), Some("localhost" | "127.0.0.1" | "::1"));
    let test_database = parsed
        .path()
        .trim_start_matches('/')
        .to_lowercase()
        .contains("test");
    local_host && test_database
}

/// Create a test pool if a database URL is configured; otherwise return None.
pub async fn maybe_test_pool() -> Option<DbPool> {
    let url = test_database_url()?;
    Some(
        DbPool::connect_test(&url)
            .await
            .expect("configured isolated test database must be reachable"),
    )
}

#[cfg(test)]
mod tests {
    use super::is_isolated_test_url;

    #[test]
    fn only_loopback_test_databases_are_accepted() {
        assert!(is_isolated_test_url(
            "postgres://user:pass@localhost/db_test"
        ));
        assert!(is_isolated_test_url(
            "postgres://user:pass@127.0.0.1/test_db"
        ));
        assert!(!is_isolated_test_url(
            "postgres://user:pass@db.example.com/db_test"
        ));
        assert!(!is_isolated_test_url(
            "postgres://user:pass@localhost/production"
        ));
        assert!(!is_isolated_test_url("not-a-url"));
    }
}
