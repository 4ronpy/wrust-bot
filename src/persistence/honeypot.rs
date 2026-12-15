use chrono::NaiveDateTime;
use sqlx::Row;

use crate::error::Result;
use crate::persistence::pool::DbPool;

#[derive(Debug, Clone)]
pub struct HoneypotChannel {
    pub channel_id: i64,
    pub guild_id: i64,
    pub action: String,
    pub delete_days: i32,
    pub timeout_hours: i32,
    pub role_id: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct NewHoneypotEvent<'a> {
    pub guild_id: i64,
    pub channel_id: i64,
    pub channel_name: &'a str,
    pub message_id: i64,
    pub user_id: i64,
    pub username: &'a str,
    pub action: &'a str,
    pub message_content: Option<&'a str>,
    pub image_data: Option<&'a [u8]>,
    pub image_filename: Option<&'a str>,
    pub image_content_type: Option<&'a str>,
}

#[derive(Debug, Clone)]
pub struct HoneypotEvent {
    pub id: i64,
    pub guild_id: i64,
    pub channel_id: i64,
    pub channel_name: String,
    pub message_id: i64,
    pub user_id: i64,
    pub username: String,
    pub action: String,
    pub action_result: Option<String>,
    pub message_content: Option<String>,
    pub image_data: Option<Vec<u8>>,
    pub image_filename: Option<String>,
    pub image_content_type: Option<String>,
    pub evidence_url: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub log_channel_id: Option<i64>,
    pub log_message_id: Option<i64>,
    pub sanction: Option<String>,
    pub report_reason: Option<String>,
    pub reported_by: Option<i64>,
    pub reported_at: Option<NaiveDateTime>,
    pub evidence_cleared: bool,
}

pub async fn schema_ready(pool: &DbPool) -> Result<bool> {
    let ready = sqlx::query_scalar::<_, bool>(
        "SELECT to_regclass('public.honeypot_channels') IS NOT NULL \
            AND to_regclass('public.honeypot_events') IS NOT NULL",
    )
    .fetch_one(pool.as_ref())
    .await?;
    Ok(ready)
}

pub async fn get_channel(
    pool: &DbPool,
    guild_id: i64,
    channel_id: i64,
) -> Result<Option<HoneypotChannel>> {
    let row = sqlx::query(
        "SELECT channel_id, guild_id, action, delete_days, timeout_hours, role_id \
         FROM public.honeypot_channels WHERE guild_id=$1 AND channel_id=$2",
    )
    .bind(guild_id)
    .bind(channel_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(row.map(map_channel))
}

pub async fn list_channels(pool: &DbPool, guild_id: i64) -> Result<Vec<HoneypotChannel>> {
    let rows = sqlx::query(
        "SELECT channel_id, guild_id, action, delete_days, timeout_hours, role_id \
         FROM public.honeypot_channels WHERE guild_id=$1 ORDER BY created_at ASC",
    )
    .bind(guild_id)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(rows.into_iter().map(map_channel).collect())
}

fn map_channel(row: sqlx::postgres::PgRow) -> HoneypotChannel {
    HoneypotChannel {
        channel_id: row.try_get("channel_id").unwrap_or(0),
        guild_id: row.try_get("guild_id").unwrap_or(0),
        action: row.try_get("action").unwrap_or_else(|_| "softban".into()),
        delete_days: row.try_get("delete_days").unwrap_or(1),
        timeout_hours: row.try_get("timeout_hours").unwrap_or(24),
        role_id: row.try_get::<Option<i64>, _>("role_id").ok().flatten(),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn upsert_channel(
    pool: &DbPool,
    guild_id: i64,
    channel_id: i64,
    action: &str,
    delete_days: i32,
    timeout_hours: i32,
    role_id: Option<i64>,
    created_by: i64,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO public.honeypot_channels \
         (channel_id, guild_id, action, delete_days, timeout_hours, role_id, created_by, updated_at) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,CURRENT_TIMESTAMP) \
         ON CONFLICT (channel_id) DO UPDATE SET \
           guild_id=EXCLUDED.guild_id, action=EXCLUDED.action, \
           delete_days=EXCLUDED.delete_days, timeout_hours=EXCLUDED.timeout_hours, \
           role_id=EXCLUDED.role_id, updated_at=CURRENT_TIMESTAMP",
    )
    .bind(channel_id)
    .bind(guild_id)
    .bind(action)
    .bind(delete_days)
    .bind(timeout_hours)
    .bind(role_id)
    .bind(created_by)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn delete_channel(pool: &DbPool, guild_id: i64, channel_id: i64) -> Result<bool> {
    let result = sqlx::query(
        "DELETE FROM public.honeypot_channels WHERE guild_id=$1 AND channel_id=$2",
    )
    .bind(guild_id)
    .bind(channel_id)
    .execute(pool.as_ref())
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_all_channels(pool: &DbPool, guild_id: i64) -> Result<u64> {
    let result = sqlx::query("DELETE FROM public.honeypot_channels WHERE guild_id=$1")
        .bind(guild_id)
        .execute(pool.as_ref())
        .await?;
    Ok(result.rows_affected())
}

pub async fn create_event(pool: &DbPool, event: &NewHoneypotEvent<'_>) -> Result<i64> {
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO public.honeypot_events \
         (guild_id, channel_id, channel_name, message_id, user_id, username, action, \
          message_content, image_data, image_filename, image_content_type) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING id",
    )
    .bind(event.guild_id)
    .bind(event.channel_id)
    .bind(event.channel_name)
    .bind(event.message_id)
    .bind(event.user_id)
    .bind(event.username)
    .bind(event.action)
    .bind(event.message_content)
    .bind(event.image_data)
    .bind(event.image_filename)
    .bind(event.image_content_type)
    .fetch_one(pool.as_ref())
    .await?;
    Ok(id)
}

pub async fn recent_event_exists(
    pool: &DbPool,
    guild_id: i64,
    user_id: i64,
    seconds: i32,
) -> Result<bool> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM public.honeypot_events \
         WHERE guild_id=$1 AND user_id=$2 \
           AND created_at > CURRENT_TIMESTAMP - ($3::int * INTERVAL '1 second'))",
    )
    .bind(guild_id)
    .bind(user_id)
    .bind(seconds)
    .fetch_one(pool.as_ref())
    .await?;
    Ok(exists)
}

pub async fn set_event_action_result(pool: &DbPool, event_id: i64, result: &str) -> Result<()> {
    sqlx::query("UPDATE public.honeypot_events SET action_result=$1 WHERE id=$2")
        .bind(result)
        .bind(event_id)
        .execute(pool.as_ref())
        .await?;
    Ok(())
}

pub async fn update_event_log(
    pool: &DbPool,
    event_id: i64,
    log_channel_id: i64,
    log_message_id: i64,
    action_result: &str,
    evidence_url: Option<&str>,
) -> Result<()> {
    sqlx::query(
        "UPDATE public.honeypot_events \
         SET log_channel_id=$1, log_message_id=$2, action_result=$3, \
             evidence_url=COALESCE($4, evidence_url) \
         WHERE id=$5",
    )
    .bind(log_channel_id)
    .bind(log_message_id)
    .bind(action_result)
    .bind(evidence_url)
    .bind(event_id)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn get_event(pool: &DbPool, event_id: i64) -> Result<Option<HoneypotEvent>> {
    let row = sqlx::query(
        "SELECT id, guild_id, channel_id, channel_name, message_id, user_id, username, \
                action, action_result, message_content, image_data, image_filename, \
                image_content_type, evidence_url, created_at, log_channel_id, log_message_id, \
                sanction, report_reason, reported_by, reported_at, evidence_cleared \
         FROM public.honeypot_events WHERE id=$1",
    )
    .bind(event_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(row.map(|row| HoneypotEvent {
        id: row.try_get("id").unwrap_or(0),
        guild_id: row.try_get("guild_id").unwrap_or(0),
        channel_id: row.try_get("channel_id").unwrap_or(0),
        channel_name: row.try_get("channel_name").unwrap_or_default(),
        message_id: row.try_get("message_id").unwrap_or(0),
        user_id: row.try_get("user_id").unwrap_or(0),
        username: row.try_get("username").unwrap_or_default(),
        action: row.try_get("action").unwrap_or_default(),
        action_result: row
            .try_get::<Option<String>, _>("action_result")
            .ok()
            .flatten(),
        message_content: row
            .try_get::<Option<String>, _>("message_content")
            .ok()
            .flatten(),
        image_data: row
            .try_get::<Option<Vec<u8>>, _>("image_data")
            .ok()
            .flatten(),
        image_filename: row
            .try_get::<Option<String>, _>("image_filename")
            .ok()
            .flatten(),
        image_content_type: row
            .try_get::<Option<String>, _>("image_content_type")
            .ok()
            .flatten(),
        evidence_url: row
            .try_get::<Option<String>, _>("evidence_url")
            .ok()
            .flatten(),
        created_at: row.try_get("created_at").ok(),
        log_channel_id: row
            .try_get::<Option<i64>, _>("log_channel_id")
            .ok()
            .flatten(),
        log_message_id: row
            .try_get::<Option<i64>, _>("log_message_id")
            .ok()
            .flatten(),
        sanction: row.try_get::<Option<String>, _>("sanction").ok().flatten(),
        report_reason: row
            .try_get::<Option<String>, _>("report_reason")
            .ok()
            .flatten(),
        reported_by: row
            .try_get::<Option<i64>, _>("reported_by")
            .ok()
            .flatten(),
        reported_at: row.try_get("reported_at").ok(),
        evidence_cleared: row.try_get("evidence_cleared").unwrap_or(false),
    }))
}

pub async fn record_event_report(
    pool: &DbPool,
    event_id: i64,
    sanction: &str,
    reason: &str,
    reported_by: i64,
) -> Result<()> {
    sqlx::query(
        "UPDATE public.honeypot_events \
         SET sanction=$1, report_reason=$2, reported_by=$3, reported_at=CURRENT_TIMESTAMP \
         WHERE id=$4",
    )
    .bind(sanction)
    .bind(reason)
    .bind(reported_by)
    .bind(event_id)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn clear_event_image(pool: &DbPool, event_id: i64) -> Result<()> {
    sqlx::query(
        "UPDATE public.honeypot_events \
         SET image_data=NULL, evidence_cleared=TRUE \
         WHERE id=$1",
    )
    .bind(event_id)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}
