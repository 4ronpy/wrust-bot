/// Matches the Python progress bar used in relationship embeds.
pub fn progress_bar(percentage: i64, length: usize) -> String {
    let percentage = percentage.clamp(0, 100) as usize;
    let filled = length * percentage / 100;
    format!(
        "{}{}",
        "█".repeat(filled),
        "░".repeat(length.saturating_sub(filled))
    )
}
