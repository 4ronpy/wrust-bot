-- Synthetic staging fixtures for RustBot.
-- Only inserts into bot2/shared, never bot1 or public.
-- IDs are deliberately fake; do not use against production.
-- Run explicitly against an isolated staging database:
--   psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f tests/fixtures/staging_seed.sql

BEGIN;

INSERT INTO shared.hug_stats (pair_key, sender_id, target_id, total_hugs)
VALUES ('900000000000000001_900000000000000002', 900000000000000001, 900000000000000002, 3)
ON CONFLICT (pair_key) DO NOTHING;

INSERT INTO shared.kiss_stats
    (pair_key, sender_id, target_id, total_kisses, current_streak, last_kiss_date, last_channel_id)
VALUES
    ('900000000000000001_900000000000000002', 900000000000000001, 900000000000000002, 15, 15, CURRENT_DATE, 900000000000000010)
ON CONFLICT (pair_key) DO NOTHING;

INSERT INTO shared.kiss_recoveries (pair_key, recovery_month, uses_used)
VALUES ('900000000000000001_900000000000000002', to_char(CURRENT_DATE, 'YYYY-MM'), 1)
ON CONFLICT (pair_key) DO NOTHING;

INSERT INTO shared.marriage_state
    (pair_key, sender_id, target_id, marriage_unlocked, unlocked_at, married_at, married_by, love_phrase)
VALUES
    ('900000000000000001_900000000000000002', 900000000000000001, 900000000000000002, TRUE, CURRENT_DATE::text, CURRENT_DATE::text, 900000000000000001, 'Frase de prueba')
ON CONFLICT (pair_key) DO NOTHING;

INSERT INTO shared.marriage_recoveries (pair_key, recovery_month, uses_used)
VALUES ('900000000000000001_900000000000000002', to_char(CURRENT_DATE, 'YYYY-MM'), 0)
ON CONFLICT (pair_key) DO NOTHING;

INSERT INTO shared.interaction_blocks (guild_id, owner_user_id, blocked_user_id)
VALUES (900000000000000003, 900000000000000001, 900000000000000004)
ON CONFLICT DO NOTHING;

INSERT INTO bot2.channel_configs (channel_id, enabled, limits, disabled_commands)
VALUES (900000000000000010, TRUE, '{}', '[]')
ON CONFLICT (channel_id) DO NOTHING;

INSERT INTO bot2.staff_config (key, value)
VALUES ('support_channel', '900000000000000011'), ('logs_channel', '900000000000000012')
ON CONFLICT (key) DO NOTHING;

DELETE FROM bot2.staff_metrics
WHERE user_id = 900000000000000001 AND date = CURRENT_DATE;

INSERT INTO bot2.staff_metrics (user_id, username, date, messages_sent, commands_used)
VALUES (900000000000000001, 'staging-staff', CURRENT_DATE, 10, 2);

INSERT INTO bot2.tickets
    (ticket_id, channel_id, channel_name, creator_id, creator_name, participants, status)
VALUES
    (900000000000000020, 900000000000000020, 'ticket-staging', 900000000000000001, 'staging-staff', '[]', 'open')
ON CONFLICT (ticket_id) DO NOTHING;

COMMIT;
