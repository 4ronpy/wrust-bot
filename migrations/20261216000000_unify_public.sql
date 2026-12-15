-- Unify all RustBot tables into the standard public schema.
-- Safe for existing databases that already have tables in public and for
-- databases where previous migrations created tables in bot2/shared.

DO $$
DECLARE
    tbl text;
    src_schema text;
    has_rows boolean;
    tables text[] := ARRAY[
        'hug_stats',
        'interaction_blocks',
        'kiss_recoveries',
        'kiss_stats',
        'marriage_recoveries',
        'marriage_state',
        'channel_configs',
        'command_usage',
        'dyno_commands',
        'report_logs',
        'spotify_oauth_state',
        'spotify_tokens',
        'spotify_whitelist',
        'staff_config',
        'staff_metrics',
        'staff_reports',
        'ticket_activity_logs',
        'tickets',
        'honeypot_channels',
        'honeypot_events'
    ];
BEGIN
    FOREACH tbl IN ARRAY tables LOOP
        FOR src_schema IN
            SELECT schemaname
            FROM pg_tables
            WHERE tablename = tbl
              AND schemaname IN ('bot2', 'shared')
        LOOP
            IF to_regclass(format('public.%I', tbl)) IS NULL THEN
                EXECUTE format('ALTER TABLE %I.%I SET SCHEMA public', src_schema, tbl);
            ELSE
                EXECUTE format(
                    'SELECT EXISTS (SELECT 1 FROM %I.%I)',
                    src_schema,
                    tbl
                ) INTO has_rows;

                IF NOT has_rows THEN
                    EXECUTE format('DROP TABLE %I.%I', src_schema, tbl);
                ELSE
                    RAISE EXCEPTION
                        'Both %.% and public.% exist and contain data; manual merge required',
                        src_schema,
                        tbl,
                        tbl;
                END IF;
            END IF;
        END LOOP;
    END LOOP;
END $$;

-- Ensure the honeypot tables exist in public even if prior migrations were
-- skipped or created them in a legacy schema.
CREATE TABLE IF NOT EXISTS public.honeypot_channels (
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
    ON public.honeypot_channels USING btree (guild_id);

CREATE TABLE IF NOT EXISTS public.honeypot_events (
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
    evidence_cleared boolean NOT NULL DEFAULT false
);

CREATE INDEX IF NOT EXISTS idx_honeypot_events_guild_created
    ON public.honeypot_events USING btree (guild_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_honeypot_events_user_created
    ON public.honeypot_events USING btree (guild_id, user_id, created_at DESC);
