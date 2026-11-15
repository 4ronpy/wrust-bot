use chrono::{Duration, NaiveDate};
use rustbot::persistence::pool::{migrate, DbPool};
use rustbot::persistence::relationships as rel;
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
async fn kiss_streak_and_recovery() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let a = uid();
    let b = uid();
    let day1 = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    let day2 = day1 + Duration::days(1);
    let day4 = day1 + Duration::days(3);

    let first = rel::update_kiss_stats(&pool, a, b, day1, Some(10))
        .await
        .unwrap();
    assert_eq!(first.total_kisses, 1);
    assert_eq!(first.current_streak, 1);

    let same_day = rel::update_kiss_stats(&pool, a, b, day1, Some(10))
        .await
        .unwrap();
    assert_eq!(same_day.total_kisses, 2);
    assert_eq!(same_day.current_streak, 1);

    let next_day = rel::update_kiss_stats(&pool, a, b, day2, Some(10))
        .await
        .unwrap();
    assert_eq!(next_day.current_streak, 2);

    let gap = rel::update_kiss_stats(&pool, a, b, day4, Some(10))
        .await
        .unwrap();
    assert_eq!(gap.current_streak, 1);

    let recovered = rel::recover_streak(&pool, a, b, day4, 1)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(recovered.0, 2);
    assert_eq!(recovered.1, 2);

    let stats = rel::kiss_stats(&pool, a, b).await.unwrap();
    assert_eq!(stats.total_kisses, 4);
}

#[tokio::test]
async fn hug_is_order_independent() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let a = uid();
    let b = uid();
    let first = rel::update_hug_stats(&pool, a, b).await.unwrap();
    let second = rel::update_hug_stats(&pool, b, a).await.unwrap();
    assert_eq!(first.total_hugs, 1);
    assert_eq!(second.total_hugs, 2);
    assert_eq!(rel::hug_stats(&pool, a, b).await.unwrap().total_hugs, 2);
}

#[tokio::test]
async fn blocks_are_per_guild_and_directional() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let guild = uid();
    let a = uid();
    let b = uid();
    assert!(rel::block_user(&pool, guild, a, b).await.unwrap());
    assert!(!rel::block_user(&pool, guild, a, b).await.unwrap());
    assert!(rel::is_blocked(&pool, guild, a, b).await.unwrap());
    assert!(!rel::is_blocked(&pool, guild, b, a).await.unwrap());
    assert!(rel::is_blocked_either(&pool, guild, b, a).await.unwrap());
    assert_eq!(rel::list_blocks(&pool, guild, a).await.unwrap().len(), 1);
    assert!(rel::unblock_user(&pool, guild, a, b).await.unwrap());
    assert!(!rel::is_blocked(&pool, guild, a, b).await.unwrap());
}

#[tokio::test]
async fn marriage_unlock_marry_and_divorce() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let a = uid();
    let b = uid();
    let state = rel::sync_unlock(&pool, a, b, 14, "2026-01-01")
        .await
        .unwrap();
    assert!(!state.unlocked);
    let state = rel::sync_unlock(&pool, a, b, 15, "2026-01-02")
        .await
        .unwrap();
    assert!(state.unlocked);
    assert!(!state.is_married());

    let state = rel::mark_married(&pool, a, b, Some(a), "2026-01-03")
        .await
        .unwrap();
    assert!(state.is_married());
    assert_eq!(rel::get_partner(&pool, a).await.unwrap(), Some(b));
    assert_eq!(
        rel::all_married_pairs(&pool)
            .await
            .unwrap()
            .iter()
            .filter(|(x, y)| *x == a.min(b) && *y == a.max(b))
            .count(),
        1
    );

    let state = rel::divorce_pair(&pool, a, b, Some(a), "2026-01-04")
        .await
        .unwrap();
    assert!(!state.is_married());
    assert_eq!(rel::get_partner(&pool, a).await.unwrap(), None);
}

#[tokio::test]
async fn love_phrase_persists() {
    let Some(pool) = setup().await else {
        eprintln!("SKIP: no test database available");
        return;
    };
    let a = uid();
    let b = uid();
    rel::set_love_phrase(&pool, a, b, "Siempre juntos")
        .await
        .unwrap();
    let state = rel::marriage_state(&pool, a, b).await.unwrap();
    assert_eq!(state.love_phrase.as_deref(), Some("Siempre juntos"));
}
