use rustbot::persistence::pool::{migrate, DbPool};
use rustbot::persistence::staff as repo;
use rustbot::test_helpers::maybe_test_pool;

async fn setup() -> Option<DbPool> {
    let pool = maybe_test_pool().await?;
    migrate(pool.inner())
        .await
        .expect("isolated test database migration must succeed");
    Some(pool)
}

fn uid() -> i64 {
    (uuid::Uuid::new_v4().as_u128() as i64) & i64::MAX
}

#[tokio::test]
async fn metrics_are_aggregated_and_ranked() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let user = uid();
    repo::add_activity(&pool, user, "tester", repo::MetricField::MessagesSent, 3)
        .await
        .unwrap();
    repo::add_activity(&pool, user, "tester", repo::MetricField::MessagesSent, 2)
        .await
        .unwrap();
    repo::add_activity(&pool, user, "tester", repo::MetricField::CommandsUsed, 4)
        .await
        .unwrap();

    let metrics = repo::detailed_metrics(&pool, user, 30).await.unwrap();
    assert_eq!(metrics.total_messages, 5);
    assert_eq!(metrics.total_commands, 4);
    assert_eq!(metrics.active_days, 1);

    let leaderboard = repo::leaderboard(&pool, "messages_sent", 30, 100)
        .await
        .unwrap();
    assert!(leaderboard
        .iter()
        .any(|(name, total)| name == "tester" && *total >= 5));
}

#[tokio::test]
async fn dyno_command_report_flow() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let user = uid();
    let id = repo::log_dyno_command(
        &pool,
        user,
        "moderator",
        "warn",
        10,
        "mod-log",
        Some(99),
        Some("target (ID: 123)"),
        Some("spam"),
    )
    .await
    .unwrap();

    let pending = repo::unreported_commands(&pool, user, 10).await.unwrap();
    assert!(pending.iter().any(|cmd| cmd.id == id));

    let report_id = repo::create_report(
        &pool,
        user,
        "moderator",
        id,
        "moderation",
        Some("target (ID: 123)"),
        "spam",
        Some("attachment://proof.png"),
        Some(200),
        Some(10),
    )
    .await
    .unwrap();
    assert!(report_id > 0);

    let pending = repo::unreported_commands(&pool, user, 10).await.unwrap();
    assert!(!pending.iter().any(|cmd| cmd.id == id));

    let reports = repo::staff_reports(&pool, user, 30).await.unwrap();
    assert!(reports.iter().any(|r| r.id == report_id));

    repo::clear_stats(&pool, user).await.unwrap();
    let metrics = repo::detailed_metrics(&pool, user, 30).await.unwrap();
    assert!(metrics.is_empty());
}

#[tokio::test]
async fn ticket_responder_and_participant() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let channel = uid();
    let staff = uid();
    repo::create_ticket(
        &pool,
        channel,
        channel,
        "ticket-1",
        0,
        "Unknown",
        Some("tickets"),
    )
    .await
    .unwrap();
    assert!(
        repo::update_ticket_responder(&pool, channel, staff, "staff")
            .await
            .unwrap()
    );
    assert!(
        !repo::update_ticket_responder(&pool, channel, staff + 1, "other")
            .await
            .unwrap()
    );
    assert!(repo::add_ticket_participant(&pool, channel, staff, "staff")
        .await
        .unwrap());
    assert!(
        !repo::add_ticket_participant(&pool, channel, staff, "staff")
            .await
            .unwrap()
    );
    let info = repo::ticket_info(&pool, channel).await.unwrap().unwrap();
    assert_eq!(info.responder_id, Some(staff));
    assert!(info.participants.contains(&staff));
}
