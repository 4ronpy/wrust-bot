use chrono::{NaiveDate, NaiveDateTime, Utc};
use serde_json::Value;
use sqlx::Row;

use crate::error::{BotError, Result};
use crate::persistence::pool::DbPool;

#[derive(Debug, Clone, Copy)]
pub enum MetricField {
    MessagesSent,
    CommandsUsed,
    WarnsIssued,
    MutesIssued,
    BansIssued,
    KicksIssued,
    TimeoutsIssued,
    OtherCommands,
    TicketsHandled,
    TicketsParticipated,
    ReportsMade,
}

impl MetricField {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MessagesSent => "messages_sent",
            Self::CommandsUsed => "commands_used",
            Self::WarnsIssued => "warns_issued",
            Self::MutesIssued => "mutes_issued",
            Self::BansIssued => "bans_issued",
            Self::KicksIssued => "kicks_issued",
            Self::TimeoutsIssued => "timeouts_issued",
            Self::OtherCommands => "other_commands",
            Self::TicketsHandled => "tickets_handled",
            Self::TicketsParticipated => "tickets_participated",
            Self::ReportsMade => "reports_made",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DetailedMetrics {
    pub total_messages: i64,
    pub total_commands: i64,
    pub total_warns: i64,
    pub total_mutes: i64,
    pub total_bans: i64,
    pub total_kicks: i64,
    pub total_timeouts: i64,
    pub total_other: i64,
    pub total_tickets_handled: i64,
    pub total_tickets_participated: i64,
    pub total_reports: i64,
    pub active_days: i64,
}

impl DetailedMetrics {
    pub fn is_empty(&self) -> bool {
        self.total_messages == 0
            && self.total_commands == 0
            && self.total_warns == 0
            && self.total_mutes == 0
            && self.total_bans == 0
            && self.total_kicks == 0
            && self.total_timeouts == 0
            && self.total_other == 0
            && self.total_tickets_handled == 0
            && self.total_tickets_participated == 0
            && self.total_reports == 0
    }
}

#[derive(Debug, Clone)]
pub struct DynoCommand {
    pub id: i32,
    pub command: String,
    pub command_type: String,
    pub channel_name: String,
    pub target_user: Option<String>,
    pub reason: Option<String>,
    pub timestamp: Option<NaiveDateTime>,
}

#[derive(Debug, Clone)]
pub struct StaffReport {
    pub id: i32,
    pub command: String,
    pub command_type: String,
    pub channel_name: String,
    pub target_user: Option<String>,
    pub reason: Option<String>,
    pub evidence_url: Option<String>,
    pub report_message_id: Option<i64>,
    pub report_channel_id: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
    pub command_timestamp: Option<NaiveDateTime>,
}

#[derive(Debug, Clone)]
pub struct TicketInfo {
    pub ticket_id: i64,
    pub channel_name: String,
    pub creator_id: i64,
    pub creator_name: String,
    pub category: Option<String>,
    pub responder_id: Option<i64>,
    pub responder_name: Option<String>,
    pub participants: Vec<i64>,
    pub status: String,
    pub created_at: Option<NaiveDateTime>,
    pub closed_at: Option<NaiveDateTime>,
}

pub async fn add_activity(
    pool: &DbPool,
    user_id: i64,
    username: &str,
    field: MetricField,
    count: i32,
) -> Result<()> {
    let today = Utc::now().date_naive();
    let lock_key = format!("staff_metrics:{user_id}:{today}");

    let mut tx = pool.as_ref().begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await?;

    let existing: Option<i32> = sqlx::query_scalar(
        "SELECT id FROM public.staff_metrics WHERE user_id=$1 AND date=$2 ORDER BY id LIMIT 1",
    )
    .bind(user_id)
    .bind(today)
    .fetch_optional(&mut *tx)
    .await?;

    let field_name = field.as_str();
    if let Some(id) = existing {
        let sql = format!(
            "UPDATE public.staff_metrics SET {field_name} = COALESCE({field_name},0) + $1, username=$2, updated_at=CURRENT_TIMESTAMP WHERE id=$3"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(count)
            .bind(username)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    } else {
        let sql = format!(
            "INSERT INTO public.staff_metrics (user_id, username, date, {field_name}) VALUES ($1,$2,$3,$4)"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(user_id)
            .bind(username)
            .bind(today)
            .bind(count)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(())
}

pub fn command_type(command: &str) -> &'static str {
    match command.to_lowercase().as_str() {
        "warn" | "warning" => "warn",
        "mute" => "mute",
        "ban" | "tempban" | "softban" => "ban",
        "kick" => "kick",
        "timeout" => "timeout",
        _ => "other",
    }
}

pub fn metric_for_command(kind: &str) -> MetricField {
    match kind {
        "warn" => MetricField::WarnsIssued,
        "mute" => MetricField::MutesIssued,
        "ban" => MetricField::BansIssued,
        "kick" => MetricField::KicksIssued,
        "timeout" => MetricField::TimeoutsIssued,
        _ => MetricField::OtherCommands,
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn log_dyno_command(
    pool: &DbPool,
    user_id: i64,
    username: &str,
    command: &str,
    channel_id: i64,
    channel_name: &str,
    message_id: Option<i64>,
    target_user: Option<&str>,
    reason: Option<&str>,
) -> Result<i32> {
    let kind = command_type(command);
    let id: i32 = sqlx::query_scalar(
        "INSERT INTO public.dyno_commands \
         (user_id, username, command, command_type, channel_id, channel_name, message_id, target_user, reason) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
    )
    .bind(user_id)
    .bind(username)
    .bind(command)
    .bind(kind)
    .bind(channel_id)
    .bind(channel_name)
    .bind(message_id)
    .bind(target_user)
    .bind(reason)
    .fetch_one(pool.as_ref())
    .await?;

    add_activity(pool, user_id, username, metric_for_command(kind), 1).await?;
    add_activity(pool, user_id, username, MetricField::CommandsUsed, 1).await?;
    Ok(id)
}

pub async fn unreported_commands(
    pool: &DbPool,
    user_id: i64,
    limit: i64,
) -> Result<Vec<DynoCommand>> {
    let rows = sqlx::query(
        "SELECT id, command, command_type, channel_name, target_user, reason, timestamp \
         FROM public.dyno_commands WHERE user_id=$1 AND reported=FALSE ORDER BY timestamp DESC LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| DynoCommand {
            id: r.try_get("id").unwrap_or(0),
            command: r.try_get("command").unwrap_or_default(),
            command_type: r.try_get("command_type").unwrap_or_default(),
            channel_name: r.try_get("channel_name").unwrap_or_default(),
            target_user: r.try_get("target_user").ok(),
            reason: r.try_get("reason").ok(),
            timestamp: r.try_get("timestamp").ok(),
        })
        .collect())
}

pub async fn detailed_metrics(pool: &DbPool, user_id: i64, days: i64) -> Result<DetailedMetrics> {
    let start = Utc::now().date_naive() - chrono::Duration::days(days.max(1));
    let row = sqlx::query(
        "SELECT \
           COALESCE(SUM(messages_sent),0) AS total_messages, \
           COALESCE(SUM(commands_used),0) AS total_commands, \
           COALESCE(SUM(warns_issued),0) AS total_warns, \
           COALESCE(SUM(mutes_issued),0) AS total_mutes, \
           COALESCE(SUM(bans_issued),0) AS total_bans, \
           COALESCE(SUM(kicks_issued),0) AS total_kicks, \
           COALESCE(SUM(timeouts_issued),0) AS total_timeouts, \
           COALESCE(SUM(other_commands),0) AS total_other, \
           COALESCE(SUM(tickets_handled),0) AS total_tickets_handled, \
           COALESCE(SUM(tickets_participated),0) AS total_tickets_participated, \
           COALESCE(SUM(reports_made),0) AS total_reports, \
           COUNT(DISTINCT date) AS active_days \
         FROM public.staff_metrics WHERE user_id=$1 AND date >= $2",
    )
    .bind(user_id)
    .bind(start)
    .fetch_one(pool.as_ref())
    .await?;

    Ok(DetailedMetrics {
        total_messages: row.try_get("total_messages").unwrap_or(0),
        total_commands: row.try_get("total_commands").unwrap_or(0),
        total_warns: row.try_get("total_warns").unwrap_or(0),
        total_mutes: row.try_get("total_mutes").unwrap_or(0),
        total_bans: row.try_get("total_bans").unwrap_or(0),
        total_kicks: row.try_get("total_kicks").unwrap_or(0),
        total_timeouts: row.try_get("total_timeouts").unwrap_or(0),
        total_other: row.try_get("total_other").unwrap_or(0),
        total_tickets_handled: row.try_get("total_tickets_handled").unwrap_or(0),
        total_tickets_participated: row.try_get("total_tickets_participated").unwrap_or(0),
        total_reports: row.try_get("total_reports").unwrap_or(0),
        active_days: row.try_get("active_days").unwrap_or(0),
    })
}

pub async fn leaderboard(
    pool: &DbPool,
    metric: &str,
    days: i64,
    limit: i64,
) -> Result<Vec<(String, i64)>> {
    let field = match metric {
        "messages_sent" => "messages_sent",
        "commands_used" => "commands_used",
        "tickets_handled" => "tickets_handled",
        "tickets_participated" => "tickets_participated",
        "warns_issued" => "warns_issued",
        "mutes_issued" => "mutes_issued",
        "bans_issued" => "bans_issued",
        "kicks_issued" => "kicks_issued",
        "timeouts_issued" => "timeouts_issued",
        "reports_made" => "reports_made",
        _ => return Err(BotError::InvalidInput("métrica inválida".into())),
    };
    let start = Utc::now().date_naive() - chrono::Duration::days(days.max(1));
    let sql = format!(
        "SELECT username, COALESCE(SUM({field}),0) AS total FROM public.staff_metrics \
         WHERE date >= $1 GROUP BY user_id, username ORDER BY total DESC LIMIT $2"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(start)
        .bind(limit)
        .fetch_all(pool.as_ref())
        .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            (
                r.try_get::<String, _>("username").unwrap_or_default(),
                r.try_get::<i64, _>("total").unwrap_or(0),
            )
        })
        .collect())
}

#[allow(clippy::too_many_arguments)]
pub async fn create_report(
    pool: &DbPool,
    user_id: i64,
    username: &str,
    command_id: i32,
    report_type: &str,
    target_user: Option<&str>,
    reason: &str,
    evidence_url: Option<&str>,
    report_message_id: Option<i64>,
    report_channel_id: Option<i64>,
) -> Result<i32> {
    let mut tx = pool.as_ref().begin().await?;
    let report_id: i32 = sqlx::query_scalar(
        "INSERT INTO public.staff_reports \
         (user_id, username, command_id, report_type, target_user, reason, evidence_url, report_message_id, report_channel_id) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
    )
    .bind(user_id)
    .bind(username)
    .bind(command_id)
    .bind(report_type)
    .bind(target_user)
    .bind(reason)
    .bind(evidence_url)
    .bind(report_message_id)
    .bind(report_channel_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE public.dyno_commands SET reported=TRUE, report_message_id=$1, report_channel_id=$2 WHERE id=$3",
    )
    .bind(report_message_id)
    .bind(report_channel_id)
    .bind(command_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    add_activity(pool, user_id, username, MetricField::ReportsMade, 1).await?;
    Ok(report_id)
}

pub async fn staff_reports(pool: &DbPool, user_id: i64, days: i64) -> Result<Vec<StaffReport>> {
    let start = Utc::now() - chrono::Duration::days(days.max(1));
    let rows = sqlx::query(
        "SELECT r.id, d.command, d.command_type, d.channel_name, r.target_user, r.reason, \
                r.evidence_url, r.report_message_id, r.report_channel_id, r.created_at, d.timestamp AS command_timestamp \
         FROM public.staff_reports r JOIN public.dyno_commands d ON r.command_id = d.id \
         WHERE r.user_id=$1 AND r.created_at >= $2 ORDER BY r.created_at DESC",
    )
    .bind(user_id)
    .bind(start.naive_utc())
    .fetch_all(pool.as_ref())
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| StaffReport {
            id: r.try_get("id").unwrap_or(0),
            command: r.try_get("command").unwrap_or_default(),
            command_type: r.try_get("command_type").unwrap_or_default(),
            channel_name: r.try_get("channel_name").unwrap_or_default(),
            target_user: r.try_get("target_user").ok(),
            reason: r.try_get("reason").ok(),
            evidence_url: r.try_get("evidence_url").ok(),
            report_message_id: r.try_get("report_message_id").ok(),
            report_channel_id: r.try_get("report_channel_id").ok(),
            created_at: r.try_get("created_at").ok(),
            command_timestamp: r.try_get("command_timestamp").ok(),
        })
        .collect())
}

pub async fn clear_stats(pool: &DbPool, user_id: i64) -> Result<()> {
    let mut tx = pool.as_ref().begin().await?;
    sqlx::query("DELETE FROM public.staff_metrics WHERE user_id=$1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM public.dyno_commands WHERE user_id=$1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM public.staff_reports WHERE user_id=$1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM public.report_logs WHERE staff_id=$1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn create_ticket(
    pool: &DbPool,
    ticket_id: i64,
    channel_id: i64,
    channel_name: &str,
    creator_id: i64,
    creator_name: &str,
    category: Option<&str>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO public.tickets (ticket_id, channel_id, channel_name, creator_id, creator_name, category) \
         VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT (ticket_id) DO NOTHING",
    )
    .bind(ticket_id)
    .bind(channel_id)
    .bind(channel_name)
    .bind(creator_id)
    .bind(creator_name)
    .bind(category)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn ticket_info(pool: &DbPool, channel_id: i64) -> Result<Option<TicketInfo>> {
    let row = sqlx::query(
        "SELECT ticket_id, channel_name, creator_id, creator_name, category, \
                first_responder_id, first_responder_name, participants, status, created_at, closed_at \
         FROM public.tickets WHERE channel_id=$1 ORDER BY id DESC LIMIT 1",
    )
    .bind(channel_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(row.map(|r| TicketInfo {
        ticket_id: r.try_get("ticket_id").unwrap_or(0),
        channel_name: r.try_get("channel_name").unwrap_or_default(),
        creator_id: r.try_get("creator_id").unwrap_or(0),
        creator_name: r.try_get("creator_name").unwrap_or_default(),
        category: r.try_get("category").ok(),
        responder_id: r.try_get("first_responder_id").ok(),
        responder_name: r.try_get("first_responder_name").ok(),
        participants: r
            .try_get::<Option<String>, _>("participants")
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default(),
        status: r.try_get("status").unwrap_or_else(|_| "open".into()),
        created_at: r.try_get("created_at").ok(),
        closed_at: r.try_get("closed_at").ok(),
    }))
}

/// Set the first responder only if none exists, and return whether the update
/// happened.
pub async fn update_ticket_responder(
    pool: &DbPool,
    channel_id: i64,
    responder_id: i64,
    responder_name: &str,
) -> Result<bool> {
    let result = sqlx::query(
        "UPDATE public.tickets SET first_responder_id=$1, first_responder_name=$2 \
         WHERE channel_id=$3 AND first_responder_id IS NULL",
    )
    .bind(responder_id)
    .bind(responder_name)
    .bind(channel_id)
    .execute(pool.as_ref())
    .await?;

    if result.rows_affected() > 0 {
        add_activity(
            pool,
            responder_id,
            responder_name,
            MetricField::TicketsHandled,
            1,
        )
        .await?;
    }
    Ok(result.rows_affected() > 0)
}

pub async fn add_ticket_participant(
    pool: &DbPool,
    channel_id: i64,
    participant_id: i64,
    participant_name: &str,
) -> Result<bool> {
    let mut tx = pool.as_ref().begin().await?;
    let row = sqlx::query(
        "SELECT participants FROM public.tickets WHERE channel_id=$1 ORDER BY id DESC LIMIT 1 FOR UPDATE",
    )
    .bind(channel_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(row) = row else {
        return Ok(false);
    };
    let raw: Option<String> = row.try_get("participants").ok().flatten();
    let mut participants: Vec<i64> = raw
        .as_deref()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();

    let is_new = !participants.contains(&participant_id);
    if is_new {
        participants.push(participant_id);
        let json = serde_json::to_string(&participants).unwrap_or_else(|_| "[]".into());
        sqlx::query("UPDATE public.tickets SET participants=$1 WHERE channel_id=$2")
            .bind(json)
            .bind(channel_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    add_activity(
        pool,
        participant_id,
        participant_name,
        MetricField::TicketsParticipated,
        1,
    )
    .await?;
    Ok(is_new)
}

pub async fn log_ticket_activity(
    pool: &DbPool,
    ticket_id: i64,
    staff_id: i64,
    staff_name: &str,
    activity_type: &str,
    description: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO public.ticket_activity_logs (ticket_id, staff_id, staff_name, activity_type, description, timestamp) \
         VALUES ($1,$2,$3,$4,$5,$6)",
    )
    .bind(ticket_id as i32)
    .bind(staff_id)
    .bind(staff_name)
    .bind(activity_type)
    .bind(description)
    .bind(Utc::now().to_rfc3339())
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn get_config_json(pool: &DbPool, key: &str) -> Result<Option<Value>> {
    let raw = sqlx::query_scalar::<_, String>("SELECT value FROM public.staff_config WHERE key=$1")
        .bind(key)
        .fetch_optional(pool.as_ref())
        .await?;
    Ok(raw.map(|s| serde_json::from_str(&s).unwrap_or(Value::String(s))))
}

pub async fn set_config_json(pool: &DbPool, key: &str, value: &Value) -> Result<()> {
    let raw = serde_json::to_string(value).unwrap_or_else(|_| "null".into());
    sqlx::query(
        "INSERT INTO public.staff_config (key, value, updated_at) VALUES ($1,$2,CURRENT_TIMESTAMP) \
         ON CONFLICT (key) DO UPDATE SET value=EXCLUDED.value, updated_at=CURRENT_TIMESTAMP",
    )
    .bind(key)
    .bind(raw)
    .execute(pool.as_ref())
    .await?;
    Ok(())
}

pub async fn config_i64_list(pool: &DbPool, key: &str) -> Result<Vec<i64>> {
    Ok(get_config_json(pool, key)
        .await?
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default())
}

pub async fn config_i64(pool: &DbPool, key: &str) -> Result<Option<i64>> {
    Ok(get_config_json(pool, key).await?.and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            .or_else(|| v.as_u64().map(|n| n as i64))
    }))
}

pub async fn is_staff(pool: &DbPool, role_ids: &[u64]) -> Result<bool> {
    let staff_roles = config_i64_list(pool, "staff_roles").await?;
    Ok(role_ids
        .iter()
        .any(|id| staff_roles.contains(&(*id as i64))))
}

pub fn today() -> NaiveDate {
    Utc::now().date_naive()
}
