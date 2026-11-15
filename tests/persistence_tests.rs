use rustbot::persistence::pool::{migrate, DbPool};
use rustbot::persistence::repositories::{
    ChannelConfigRepository, CommandUsageRepository, SpotifyStateRepository, StaffConfigRepository,
};
use rustbot::test_helpers::maybe_test_pool;

async fn setup() -> Option<DbPool> {
    let pool = maybe_test_pool().await?;
    migrate(pool.inner())
        .await
        .expect("isolated test database migration must succeed");
    Some(pool)
}

#[tokio::test]
async fn channel_config_round_trip() {
    let pool = match setup().await {
        Some(p) => p,
        None => {
            eprintln!("SKIP: no test database available");
            return;
        }
    };

    let channel_id = 123456789_i64;
    ChannelConfigRepository::set_enabled(&pool, channel_id, false)
        .await
        .expect("set enabled");
    let cfg = ChannelConfigRepository::get(&pool, channel_id)
        .await
        .expect("get config")
        .expect("config exists");
    assert!(!cfg.enabled);
}

#[tokio::test]
async fn command_usage_count_window() {
    let pool = match setup().await {
        Some(p) => p,
        None => {
            eprintln!("SKIP: no test database available");
            return;
        }
    };

    // Use a unique command name to avoid counting leftovers from previous runs.
    let command_name = format!("ping_{}", uuid::Uuid::new_v4());
    CommandUsageRepository::record(&pool, 1, "basic", &command_name, 100)
        .await
        .expect("record usage");
    let since = chrono::Utc::now() - chrono::Duration::hours(1);
    let count = CommandUsageRepository::count_in_window(&pool, 1, &command_name, since)
        .await
        .expect("count");
    assert_eq!(count, 1);
}

#[tokio::test]
async fn staff_config_upsert() {
    let pool = match setup().await {
        Some(p) => p,
        None => {
            eprintln!("SKIP: no test database available");
            return;
        }
    };

    let key = format!("test_key_{}", uuid::Uuid::new_v4());
    StaffConfigRepository::set(&pool, &key, "first")
        .await
        .expect("set");
    StaffConfigRepository::set(&pool, &key, "second")
        .await
        .expect("update");
    let value = StaffConfigRepository::get(&pool, &key)
        .await
        .expect("get")
        .expect("value");
    assert_eq!(value, "second");
}

#[tokio::test]
async fn schema_isolated_to_bot2_and_shared() {
    let pool = match setup().await {
        Some(p) => p,
        None => {
            eprintln!("SKIP: no test database available");
            return;
        }
    };

    let isolated: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.tables \
         WHERE table_schema IN ('bot2','shared')",
    )
    .fetch_one(pool.as_ref())
    .await
    .expect("count isolated tables");
    assert_eq!(isolated, 18, "18 RustBot tables must exist in bot2/shared");

    let leaked: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name IN (\
           'channel_configs','command_usage','dyno_commands','hug_stats',\
           'interaction_blocks','kiss_recoveries','kiss_stats',\
           'marriage_recoveries','marriage_state','report_logs',\
           'spotify_oauth_state','spotify_tokens','spotify_whitelist',\
           'staff_config','staff_metrics','staff_reports',\
           'ticket_activity_logs','tickets')",
    )
    .fetch_one(pool.as_ref())
    .await
    .expect("count leaked tables");
    assert_eq!(leaked, 0, "RustBot tables must not be created in public");

    let bot1: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.schemata WHERE schema_name = 'bot1'",
    )
    .fetch_one(pool.as_ref())
    .await
    .expect("count bot1 schema");
    assert_eq!(bot1, 0, "RustBot must not create or use bot1");
}

#[tokio::test]
async fn oauth_state_consumed_once() {
    let pool = match setup().await {
        Some(p) => p,
        None => {
            eprintln!("SKIP: no test database available");
            return;
        }
    };

    let state = format!("state_{}", uuid::Uuid::new_v4());
    let user_id = 987654321_i64;
    let now = 1_700_000_000_i64;

    SpotifyStateRepository::create(&pool, &state, user_id, now + 300)
        .await
        .expect("create state");

    let first = SpotifyStateRepository::consume(&pool, &state, now)
        .await
        .expect("consume");
    assert_eq!(first, Some(user_id));

    let second = SpotifyStateRepository::consume(&pool, &state, now)
        .await
        .expect("consume again");
    assert_eq!(second, None);
}
