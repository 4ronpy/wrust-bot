use chrono::{NaiveDate, NaiveDateTime, Utc};
use sqlx::Row;

use crate::error::Result;
use crate::persistence::pool::DbPool;
use crate::shared::snowflake::pair_key;

pub const MAX_MONTHLY_RECOVERIES: i32 = 3;
pub const UNLOCK_STREAK: i32 = 15;

#[derive(Debug, Clone, Default)]
pub struct KissStats {
    pub total_kisses: i32,
    pub current_streak: i32,
    pub last_kiss_date: Option<NaiveDate>,
    pub last_channel_id: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct HugStats {
    pub total_hugs: i32,
}

#[derive(Debug, Clone, Default)]
pub struct MarriageState {
    pub sender_id: Option<i64>,
    pub target_id: Option<i64>,
    pub unlocked: bool,
    pub unlocked_at: Option<String>,
    pub married_at: Option<String>,
    pub married_by: Option<i64>,
    pub divorced_at: Option<String>,
    pub love_phrase: Option<String>,
}

impl MarriageState {
    pub fn is_married(&self) -> bool {
        self.married_at.is_some()
    }
}

#[derive(Debug, Clone)]
pub struct BlockEntry {
    pub blocked_user_id: i64,
    pub created_at: Option<NaiveDateTime>,
}

pub async fn kiss_stats(pool: &DbPool, a: i64, b: i64) -> Result<KissStats> {
    let key = pair_key(a as u64, b as u64);
    let row = sqlx::query(
        "SELECT total_kisses, current_streak, last_kiss_date, last_channel_id \
         FROM shared.kiss_stats WHERE pair_key = $1",
    )
    .bind(&key)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(row
        .map(|r| KissStats {
            total_kisses: r
                .try_get::<Option<i32>, _>("total_kisses")
                .ok()
                .flatten()
                .unwrap_or(0),
            current_streak: r
                .try_get::<Option<i32>, _>("current_streak")
                .ok()
                .flatten()
                .unwrap_or(0),
            last_kiss_date: r
                .try_get::<Option<NaiveDate>, _>("last_kiss_date")
                .ok()
                .flatten(),
            last_channel_id: r
                .try_get::<Option<i64>, _>("last_channel_id")
                .ok()
                .flatten(),
        })
        .unwrap_or_default())
}

/// Atomic kiss increment with daily streak calculation inside a transaction and
/// an advisory lock per pair. This preserves the Python semantics without
/// changing the shared table schema.
pub async fn update_kiss_stats(
    pool: &DbPool,
    sender: i64,
    target: i64,
    today: NaiveDate,
    channel_id: Option<i64>,
) -> Result<KissStats> {
    let key = pair_key(sender as u64, target as u64);
    let user_a = sender.min(target);
    let user_b = sender.max(target);

    let mut tx = pool.as_ref().begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&key)
        .execute(&mut *tx)
        .await?;

    let row = sqlx::query(
        "SELECT total_kisses, current_streak, last_kiss_date FROM shared.kiss_stats WHERE pair_key = $1 FOR UPDATE",
    )
    .bind(&key)
    .fetch_optional(&mut *tx)
    .await?;

    let (mut total, mut streak, last) = match row {
        Some(r) => (
            r.try_get::<Option<i32>, _>("total_kisses")
                .ok()
                .flatten()
                .unwrap_or(0),
            r.try_get::<Option<i32>, _>("current_streak")
                .ok()
                .flatten()
                .unwrap_or(0),
            r.try_get::<Option<NaiveDate>, _>("last_kiss_date")
                .ok()
                .flatten(),
        ),
        None => (0, 0, None),
    };

    total += 1;
    match last {
        None => streak = 1,
        Some(previous) => {
            let diff = (today - previous).num_days();
            if diff == 1 {
                streak += 1;
            } else if diff != 0 {
                streak = 1;
            }
        }
    }

    sqlx::query(
        "INSERT INTO shared.kiss_stats \
         (pair_key, sender_id, target_id, total_kisses, current_streak, last_kiss_date, last_channel_id) \
         VALUES ($1,$2,$3,$4,$5,$6,$7) \
         ON CONFLICT (pair_key) DO UPDATE SET \
           total_kisses = EXCLUDED.total_kisses, \
           current_streak = EXCLUDED.current_streak, \
           last_kiss_date = EXCLUDED.last_kiss_date, \
           last_channel_id = COALESCE(EXCLUDED.last_channel_id, kiss_stats.last_channel_id)",
    )
    .bind(&key)
    .bind(user_a)
    .bind(user_b)
    .bind(total)
    .bind(streak)
    .bind(today)
    .bind(channel_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(KissStats {
        total_kisses: total,
        current_streak: streak,
        last_kiss_date: Some(today),
        last_channel_id: channel_id,
    })
}

pub async fn force_set_streak(
    pool: &DbPool,
    a: i64,
    b: i64,
    streak: i32,
    today: NaiveDate,
) -> Result<()> {
    let key = pair_key(a as u64, b as u64);
    let user_a = a.min(b);
    let user_b = a.max(b);
    sqlx::query(
        "INSERT INTO shared.kiss_stats (pair_key, sender_id, target_id, total_kisses, current_streak, last_kiss_date) \
         VALUES ($1,$2,$3,0,$4,$5) \
         ON CONFLICT (pair_key) DO UPDATE SET current_streak = EXCLUDED.current_streak, \
           last_kiss_date = EXCLUDED.last_kiss_date",
    )
    .bind(&key)
    .bind(user_a)
    .bind(user_b)
    .bind(streak)
    .bind(today)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn force_set_kisses(pool: &DbPool, a: i64, b: i64, total: i32) -> Result<()> {
    let key = pair_key(a as u64, b as u64);
    let user_a = a.min(b);
    let user_b = a.max(b);
    sqlx::query(
        "INSERT INTO shared.kiss_stats (pair_key, sender_id, target_id, total_kisses, current_streak) \
         VALUES ($1,$2,$3,$4,0) \
         ON CONFLICT (pair_key) DO UPDATE SET total_kisses = EXCLUDED.total_kisses",
    )
    .bind(&key)
    .bind(user_a)
    .bind(user_b)
    .bind(total)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn reset_recoveries(pool: &DbPool, a: i64, b: i64) -> Result<()> {
    let key = pair_key(a as u64, b as u64);
    sqlx::query("DELETE FROM shared.kiss_recoveries WHERE pair_key = $1")
        .bind(&key)
        .execute(pool.as_ref())
        .await?;
    Ok(())
}

pub async fn hug_stats(pool: &DbPool, a: i64, b: i64) -> Result<HugStats> {
    let key = pair_key(a as u64, b as u64);
    let row = sqlx::query("SELECT total_hugs FROM shared.hug_stats WHERE pair_key = $1")
        .bind(&key)
        .fetch_optional(pool.as_ref())
        .await?;
    Ok(HugStats {
        total_hugs: row
            .and_then(|r| r.try_get::<Option<i32>, _>("total_hugs").ok().flatten())
            .unwrap_or(0),
    })
}

pub async fn update_hug_stats(pool: &DbPool, sender: i64, target: i64) -> Result<HugStats> {
    let key = pair_key(sender as u64, target as u64);
    let user_a = sender.min(target);
    let user_b = sender.max(target);
    let total: Option<i32> = sqlx::query_scalar(
        "INSERT INTO shared.hug_stats (pair_key, sender_id, target_id, total_hugs) \
         VALUES ($1,$2,$3,1) \
         ON CONFLICT (pair_key) DO UPDATE SET total_hugs = COALESCE(hug_stats.total_hugs,0) + 1 \
         RETURNING total_hugs",
    )
    .bind(&key)
    .bind(user_a)
    .bind(user_b)
    .fetch_one(pool.as_ref())
    .await?;
    Ok(HugStats {
        total_hugs: total.unwrap_or(1),
    })
}

pub async fn block_user(pool: &DbPool, guild: i64, owner: i64, blocked: i64) -> Result<bool> {
    let result = sqlx::query(
        "INSERT INTO shared.interaction_blocks (guild_id, owner_user_id, blocked_user_id) \
         VALUES ($1,$2,$3) ON CONFLICT DO NOTHING",
    )
    .bind(guild)
    .bind(owner)
    .bind(blocked)
    .execute(pool.as_ref())
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn unblock_user(pool: &DbPool, guild: i64, owner: i64, blocked: i64) -> Result<bool> {
    let result = sqlx::query(
        "DELETE FROM shared.interaction_blocks WHERE guild_id=$1 AND owner_user_id=$2 AND blocked_user_id=$3",
    )
    .bind(guild)
    .bind(owner)
    .bind(blocked)
    .execute(pool.as_ref())
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn is_blocked(pool: &DbPool, guild: i64, owner: i64, blocked: i64) -> Result<bool> {
    let row = sqlx::query(
        "SELECT 1 FROM shared.interaction_blocks WHERE guild_id=$1 AND owner_user_id=$2 AND blocked_user_id=$3 LIMIT 1",
    )
    .bind(guild)
    .bind(owner)
    .bind(blocked)
    .fetch_optional(pool.as_ref())
    .await?;
    Ok(row.is_some())
}

pub async fn is_blocked_either(pool: &DbPool, guild: i64, a: i64, b: i64) -> Result<bool> {
    Ok(is_blocked(pool, guild, a, b).await? || is_blocked(pool, guild, b, a).await?)
}

pub async fn list_blocks(pool: &DbPool, guild: i64, owner: i64) -> Result<Vec<BlockEntry>> {
    let rows = sqlx::query(
        "SELECT blocked_user_id, created_at FROM shared.interaction_blocks \
         WHERE guild_id=$1 AND owner_user_id=$2 ORDER BY created_at DESC",
    )
    .bind(guild)
    .bind(owner)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| BlockEntry {
            blocked_user_id: r.try_get("blocked_user_id").unwrap_or(0),
            created_at: r
                .try_get::<Option<NaiveDateTime>, _>("created_at")
                .ok()
                .flatten(),
        })
        .collect())
}

pub async fn marriage_state(pool: &DbPool, a: i64, b: i64) -> Result<MarriageState> {
    let key = pair_key(a as u64, b as u64);
    let row = sqlx::query(
        "SELECT sender_id, target_id, marriage_unlocked, unlocked_at, married_at, married_by, divorced_at, love_phrase \
         FROM shared.marriage_state WHERE pair_key = $1",
    )
    .bind(&key)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(row.map(row_to_marriage).unwrap_or_default())
}

fn row_to_marriage(r: sqlx::postgres::PgRow) -> MarriageState {
    MarriageState {
        sender_id: r.try_get::<Option<i64>, _>("sender_id").ok().flatten(),
        target_id: r.try_get::<Option<i64>, _>("target_id").ok().flatten(),
        unlocked: r
            .try_get::<Option<bool>, _>("marriage_unlocked")
            .ok()
            .flatten()
            .unwrap_or(false),
        unlocked_at: r.try_get("unlocked_at").ok(),
        married_at: r.try_get("married_at").ok(),
        married_by: r.try_get("married_by").ok(),
        divorced_at: r.try_get("divorced_at").ok(),
        love_phrase: r.try_get("love_phrase").ok(),
    }
}

pub async fn sync_unlock(
    pool: &DbPool,
    a: i64,
    b: i64,
    current_streak: i32,
    today: &str,
) -> Result<MarriageState> {
    let key = pair_key(a as u64, b as u64);
    let unlocked = current_streak >= UNLOCK_STREAK;
    sqlx::query(
        "INSERT INTO shared.marriage_state (pair_key, sender_id, target_id, marriage_unlocked, unlocked_at) \
         VALUES ($1,$2,$3,$4,$5) \
         ON CONFLICT (pair_key) DO UPDATE SET \
           sender_id = EXCLUDED.sender_id, \
           target_id = EXCLUDED.target_id, \
           marriage_unlocked = GREATEST(marriage_state.marriage_unlocked, EXCLUDED.marriage_unlocked), \
           unlocked_at = COALESCE(marriage_state.unlocked_at, EXCLUDED.unlocked_at)",
    )
    .bind(&key)
    .bind(a.min(b))
    .bind(a.max(b))
    .bind(unlocked)
    .bind(if unlocked { Some(today) } else { None })
    .execute(pool.as_ref())
    .await?;

    marriage_state(pool, a, b).await
}

pub async fn mark_married(
    pool: &DbPool,
    a: i64,
    b: i64,
    married_by: Option<i64>,
    married_at: &str,
) -> Result<MarriageState> {
    let key = pair_key(a as u64, b as u64);
    sqlx::query(
        "INSERT INTO shared.marriage_state (pair_key, sender_id, target_id, marriage_unlocked, married_at, married_by, divorced_at) \
         VALUES ($1,$2,$3,TRUE,$4,$5,NULL) \
         ON CONFLICT (pair_key) DO UPDATE SET \
           married_at = COALESCE(marriage_state.married_at, EXCLUDED.married_at), \
           married_by = COALESCE(marriage_state.married_by, EXCLUDED.married_by), \
           divorced_at = NULL, \
           marriage_unlocked = TRUE",
    )
    .bind(&key)
    .bind(a.min(b))
    .bind(a.max(b))
    .bind(married_at)
    .bind(married_by)
    .execute(pool.as_ref())
    .await?;
    marriage_state(pool, a, b).await
}

pub async fn divorce_pair(
    pool: &DbPool,
    a: i64,
    b: i64,
    divorced_by: Option<i64>,
    divorced_at: &str,
) -> Result<MarriageState> {
    let key = pair_key(a as u64, b as u64);
    let _ = divorced_by;
    sqlx::query(
        "INSERT INTO shared.marriage_state (pair_key, sender_id, target_id, marriage_unlocked, married_at, married_by, divorced_at) \
         VALUES ($1,$2,$3,TRUE,NULL,NULL,$4) \
         ON CONFLICT (pair_key) DO UPDATE SET \
           married_at = NULL, married_by = NULL, \
           divorced_at = EXCLUDED.divorced_at, marriage_unlocked = TRUE",
    )
    .bind(&key)
    .bind(a.min(b))
    .bind(a.max(b))
    .bind(divorced_at)
    .execute(pool.as_ref())
    .await?;
    marriage_state(pool, a, b).await
}

pub async fn get_partner(pool: &DbPool, user_id: i64) -> Result<Option<i64>> {
    let row = sqlx::query(
        "SELECT sender_id, target_id FROM shared.marriage_state \
         WHERE (sender_id=$1 OR target_id=$1) \
           AND married_at IS NOT NULL AND (divorced_at IS NULL OR divorced_at='') \
         ORDER BY married_at DESC LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(row.and_then(|r| {
        let sender: i64 = r.try_get("sender_id").ok()?;
        let target: i64 = r.try_get("target_id").ok()?;
        Some(if sender == user_id { target } else { sender })
    }))
}

pub async fn all_married_pairs(pool: &DbPool) -> Result<Vec<(i64, i64)>> {
    let rows = sqlx::query(
        "SELECT sender_id, target_id FROM shared.marriage_state \
         WHERE married_at IS NOT NULL AND (divorced_at IS NULL OR divorced_at='')",
    )
    .fetch_all(pool.as_ref())
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            Some((
                r.try_get::<i64, _>("sender_id").ok()?,
                r.try_get::<i64, _>("target_id").ok()?,
            ))
        })
        .collect())
}

pub async fn set_love_phrase(pool: &DbPool, a: i64, b: i64, phrase: &str) -> Result<()> {
    let key = pair_key(a as u64, b as u64);
    sqlx::query(
        "INSERT INTO shared.marriage_state (pair_key, sender_id, target_id, marriage_unlocked, love_phrase) \
         VALUES ($1,$2,$3,FALSE,$4) \
         ON CONFLICT (pair_key) DO UPDATE SET love_phrase = EXCLUDED.love_phrase",
    )
    .bind(&key)
    .bind(a.min(b))
    .bind(a.max(b))
    .bind(phrase)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn recovery_state(pool: &DbPool, a: i64, b: i64, month: &str) -> Result<(i32, i32)> {
    let key = pair_key(a as u64, b as u64);
    let row = sqlx::query(
        "SELECT recovery_month, uses_used FROM shared.kiss_recoveries WHERE pair_key=$1",
    )
    .bind(&key)
    .fetch_optional(pool.as_ref())
    .await?;
    let used = match row {
        Some(r) => {
            let stored_month: String = r.try_get("recovery_month").unwrap_or_default();
            if stored_month != month {
                0
            } else {
                r.try_get::<Option<i32>, _>("uses_used")
                    .ok()
                    .flatten()
                    .unwrap_or(0)
            }
        }
        None => 0,
    };
    Ok((used, (MAX_MONTHLY_RECOVERIES - used).max(0)))
}

pub async fn recover_streak(
    pool: &DbPool,
    a: i64,
    b: i64,
    today: NaiveDate,
    amount: i32,
) -> Result<Option<(i32, i32)>> {
    let key = pair_key(a as u64, b as u64);
    let month = today.format("%Y-%m").to_string();
    let user_a = a.min(b);
    let user_b = a.max(b);

    let mut tx = pool.as_ref().begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&key)
        .execute(&mut *tx)
        .await?;

    let stats = sqlx::query(
        "SELECT total_kisses, current_streak FROM shared.kiss_stats WHERE pair_key=$1 FOR UPDATE",
    )
    .bind(&key)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(stats) = stats else {
        return Ok(None);
    };
    let total: i32 = stats
        .try_get::<Option<i32>, _>("total_kisses")
        .ok()
        .flatten()
        .unwrap_or(0);
    let streak: i32 = stats
        .try_get::<Option<i32>, _>("current_streak")
        .ok()
        .flatten()
        .unwrap_or(0);

    let rec = sqlx::query(
        "SELECT recovery_month, uses_used FROM shared.kiss_recoveries WHERE pair_key=$1 FOR UPDATE",
    )
    .bind(&key)
    .fetch_optional(&mut *tx)
    .await?;
    let mut used = 0;
    if let Some(r) = rec {
        let stored: String = r.try_get("recovery_month").unwrap_or_default();
        if stored == month {
            used = r
                .try_get::<Option<i32>, _>("uses_used")
                .ok()
                .flatten()
                .unwrap_or(0);
        }
    }

    if used >= MAX_MONTHLY_RECOVERIES {
        tx.commit().await?;
        return Ok(Some((streak, 0)));
    }

    let new_streak = streak + amount.max(1);
    let new_used = used + 1;

    sqlx::query(
        "UPDATE shared.kiss_stats SET current_streak=$1, last_kiss_date=$2 WHERE pair_key=$3",
    )
    .bind(new_streak)
    .bind(today)
    .bind(&key)
    .execute(&mut *tx)
    .await?;
    let _ = (user_a, user_b, total);

    sqlx::query(
        "INSERT INTO shared.kiss_recoveries (pair_key, recovery_month, uses_used) VALUES ($1,$2,$3) \
         ON CONFLICT (pair_key) DO UPDATE SET recovery_month=EXCLUDED.recovery_month, uses_used=EXCLUDED.uses_used",
    )
    .bind(&key)
    .bind(&month)
    .bind(new_used)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Some((
        new_streak,
        (MAX_MONTHLY_RECOVERIES - new_used).max(0),
    )))
}

pub fn bogota_date() -> NaiveDate {
    // UTC-5 fixed offset, matching the Python code.
    let now = Utc::now();
    (now - chrono::Duration::hours(5)).date_naive()
}

pub fn bogota_today() -> String {
    bogota_date().format("%Y-%m-%d").to_string()
}

pub fn current_month() -> String {
    bogota_date().format("%Y-%m").to_string()
}
