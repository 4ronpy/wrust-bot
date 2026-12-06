use poise::serenity_prelude as serenity;
use std::time::Duration;

use crate::app::Data;
use crate::discord::responses;
use crate::persistence::staff as staff_repo;

pub async fn ignored_reminders_loop(data: Data) {
    loop {
        tokio::time::sleep(Duration::from_secs(30 * 60)).await;
        let now = chrono::Utc::now();
        let expired: Vec<(u64, crate::app::PendingReminder)> = {
            let pending = data.pending_reminders.lock().unwrap();
            pending
                .iter()
                .filter(|(_, reminder)| (now - reminder.created_at).num_hours() >= 2)
                .map(|(id, reminder)| (*id, reminder.clone()))
                .collect()
        };
        if expired.is_empty() {
            continue;
        }

        let logs_channel = staff_repo::config_i64(&data.pool, "logs_channel")
            .await
            .ok()
            .flatten();
        for (reminder_id, reminder) in expired {
            let mut delivered = false;
            if let Some(channel_id) = logs_channel {
                let channel = serenity::ChannelId::new(channel_id as u64);
                let embed = responses::embed_colored("📋 Reporte IGNORADO", 0xFF0000)
                    .description(format!(
                        "El recordatorio de `?{}` no fue completado en más de 2 horas.",
                        reminder.command
                    ))
                    .field("🔍 Command ID", format!("`{}`", reminder.command_id), true)
                    .field("👤 Staff", format!("<@{}>", reminder.user_id), true)
                    .field(
                        "🎯 Usuario Afectado",
                        reminder.target_user.clone().unwrap_or_else(|| "N/A".into()),
                        true,
                    )
                    .field(
                        "📝 Razón",
                        reminder.reason.clone().unwrap_or_else(|| "N/A".into()),
                        false,
                    )
                    .footer(serenity::CreateEmbedFooter::new(format!(
                        "Reminder ID: {reminder_id}"
                    )));
                match channel
                    .send_message(
                        &*data.discord_http,
                        serenity::CreateMessage::new().embed(embed),
                    )
                    .await
                {
                    Ok(_) => delivered = true,
                    Err(error) => tracing::warn!(
                        error = %error,
                        reminder_id,
                        "failed to deliver ignored-report reminder"
                    ),
                }
            }
            if delivered {
                data.pending_reminders.lock().unwrap().remove(&reminder_id);
            }
        }
    }
}
