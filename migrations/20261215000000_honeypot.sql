-- Honeypot module (RustBot-exclusive data in bot2).
-- Never touches bot1 or shared.

CREATE TABLE IF NOT EXISTS bot2.honeypot_channels (
    channel_id bigint NOT NULL PRIMARY KEY,
    guild_id bigint NOT NULL,
    action text NOT NULL DEFAULT 'softban',
    delete_days integer NOT NULL DEFAULT 1,
    timeout_hours integer NOT NULL DEFAULT 24,
    role_id bigint,
    created_by bigint,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_honeypot_channels_guild
    ON bot2.honeypot_channels USING btree (guild_id);

CREATE TABLE IF NOT EXISTS bot2.honeypot_events (
    id bigserial PRIMARY KEY,
    guild_id bigint NOT NULL,
    channel_id bigint NOT NULL,
    channel_name text NOT NULL,
    message_id bigint NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    action text NOT NULL,
    action_result text,
    message_content text,
    image_data bytea,
    image_filename text,
    image_content_type text,
    evidence_url text,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    log_channel_id bigint,
    log_message_id bigint,
    sanction text,
    report_reason text,
    reported_by bigint,
    reported_at timestamp without time zone,
    evidence_cleared boolean NOT NULL DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_honeypot_events_guild_created
    ON bot2.honeypot_events USING btree (guild_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_honeypot_events_user_created
    ON bot2.honeypot_events USING btree (guild_id, user_id, created_at DESC);
