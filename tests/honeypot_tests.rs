use rustbot::persistence::honeypot as repo;
use rustbot::persistence::pool::{migrate, DbPool};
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
async fn honeypot_channel_crud() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let guild = uid();
    let channel = uid();
    repo::upsert_channel(&pool, guild, channel, "timeout", 2, 24, None, 1)
        .await
        .unwrap();
    let config = repo::get_channel(&pool, guild, channel)
        .await
        .unwrap()
        .expect("channel config");
    assert_eq!(config.action, "timeout");
    assert_eq!(config.delete_days, 2);
    assert_eq!(config.timeout_hours, 24);
    assert!(config.role_id.is_none());

    repo::upsert_channel(&pool, guild, channel, "role", 0, 24, Some(999), 1)
        .await
        .unwrap();
    let config = repo::get_channel(&pool, guild, channel)
        .await
        .unwrap()
        .expect("updated config");
    assert_eq!(config.action, "role");
    assert_eq!(config.role_id, Some(999));
    assert_eq!(repo::list_channels(&pool, guild).await.unwrap().len(), 1);

    assert!(repo::delete_channel(&pool, guild, channel).await.unwrap());
    assert!(repo::get_channel(&pool, guild, channel)
        .await
        .unwrap()
        .is_none());
    assert_eq!(repo::delete_all_channels(&pool, guild).await.unwrap(), 0);
}

#[tokio::test]
async fn honeypot_event_evidence_roundtrip_and_cleanup() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let guild = uid();
    let user = uid();
    let event_id = repo::create_event(
        &pool,
        &repo::NewHoneypotEvent {
            guild_id: guild,
            channel_id: uid(),
            channel_name: "honeypot",
            message_id: 123,
            user_id: user,
            username: "spammer",
            action: "timeout",
            message_content: Some("texto de muestra"),
            image_data: Some(&b"fake-png-bytes"[..]),
            image_filename: Some("evidence.png"),
            image_content_type: Some("image/png"),
        },
    )
    .await
    .unwrap();

    let event = repo::get_event(&pool, event_id)
        .await
        .unwrap()
        .expect("event");
    assert_eq!(event.message_content.as_deref(), Some("texto de muestra"));
    assert_eq!(event.image_data.as_deref(), Some(&b"fake-png-bytes"[..]));
    assert!(repo::recent_event_exists(&pool, guild, user, 60)
        .await
        .unwrap());

    repo::update_event_log(
        &pool,
        event_id,
        1,
        2,
        "Timeout aplicado",
        Some("https://cdn.discordapp.com/attachments/x/evidence.png"),
    )
    .await
    .unwrap();
    repo::clear_event_image(&pool, event_id).await.unwrap();
    repo::record_event_report(&pool, event_id, "timeout", "spam", 9)
        .await
        .unwrap();

    let event = repo::get_event(&pool, event_id)
        .await
        .unwrap()
        .expect("reported event");
    assert!(event.image_data.is_none());
    assert!(event.evidence_cleared);
    assert_eq!(
        event.evidence_url.as_deref(),
        Some("https://cdn.discordapp.com/attachments/x/evidence.png")
    );
    assert_eq!(event.sanction.as_deref(), Some("timeout"));
    assert_eq!(event.report_reason.as_deref(), Some("spam"));
    assert_eq!(event.reported_by, Some(9));
    assert!(event.reported_at.is_some());
}
