use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

use crate::error::{BotError, Result};

/// Database pool wrapper. Holds a `sqlx::PgPool` and exposes lifecycle helpers.
#[derive(Debug, Clone)]
pub struct DbPool {
    inner: PgPool,
}

impl DbPool {
    /// Create a pool from a PostgreSQL URL.
    pub async fn connect(database_url: &str) -> Result<Self> {
        let inner = PgPoolOptions::new()
            .max_connections(16)
            .min_connections(2)
            .acquire_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(300))
            .connect(database_url)
            .await?;

        Ok(Self { inner })
    }

    /// Create a pool for tests with a small footprint.
    pub async fn connect_test(database_url: &str) -> Result<Self> {
        let inner = PgPoolOptions::new()
            .max_connections(2)
            .min_connections(1)
            .acquire_timeout(Duration::from_secs(5))
            .connect(database_url)
            .await?;

        Ok(Self { inner })
    }

    /// Access the underlying pool.
    pub fn inner(&self) -> &PgPool {
        &self.inner
    }

    /// Close the pool gracefully.
    pub async fn close(&self) {
        self.inner.close().await;
    }
}

impl AsRef<PgPool> for DbPool {
    fn as_ref(&self) -> &PgPool {
        &self.inner
    }
}

impl From<PgPool> for DbPool {
    fn from(inner: PgPool) -> Self {
        Self { inner }
    }
}

/// Run pending SQLx migrations. This must be invoked explicitly and never
/// automatically when the bot connects to Discord.
pub async fn migrate(pool: &PgPool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|e| BotError::Config(format!("migration failed: {e}")))?;
    Ok(())
}
