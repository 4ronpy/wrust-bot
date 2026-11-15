-- RustBot isolated staging baseline.
-- Creates only the schemas owned by RustBot: shared and bot2.
-- Never creates or writes to bot1 (Python/WestBot).

CREATE SCHEMA IF NOT EXISTS shared;
CREATE SCHEMA IF NOT EXISTS bot2;

-- ===========================================================================
-- shared: explicitly authorised data shared with the Python bot
-- ===========================================================================

CREATE TABLE IF NOT EXISTS shared.hug_stats (
    pair_key text NOT NULL,
    sender_id bigint NOT NULL,
    target_id bigint NOT NULL,
    total_hugs integer DEFAULT 0
);

CREATE TABLE IF NOT EXISTS shared.interaction_blocks (
    guild_id bigint NOT NULL,
    owner_user_id bigint NOT NULL,
    blocked_user_id bigint NOT NULL,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS shared.kiss_recoveries (
    pair_key text NOT NULL,
    recovery_month text NOT NULL,
    uses_used integer DEFAULT 0
);

CREATE TABLE IF NOT EXISTS shared.kiss_stats (
    pair_key text NOT NULL,
    sender_id bigint NOT NULL,
    target_id bigint NOT NULL,
    total_kisses integer DEFAULT 0,
    current_streak integer DEFAULT 0,
    last_kiss_date date,
    last_channel_id bigint
);

CREATE TABLE IF NOT EXISTS shared.marriage_recoveries (
    pair_key text NOT NULL,
    recovery_month text NOT NULL,
    uses_used integer DEFAULT 0
);

CREATE TABLE IF NOT EXISTS shared.marriage_state (
    pair_key text NOT NULL,
    sender_id bigint NOT NULL,
    target_id bigint NOT NULL,
    marriage_unlocked boolean DEFAULT false,
    unlocked_at text,
    married_at text,
    married_by bigint,
    divorced_at text,
    love_phrase text
);

ALTER TABLE ONLY shared.hug_stats
    ADD CONSTRAINT hug_stats_pkey PRIMARY KEY (pair_key);
ALTER TABLE ONLY shared.interaction_blocks
    ADD CONSTRAINT interaction_blocks_pkey PRIMARY KEY (guild_id, owner_user_id, blocked_user_id);
ALTER TABLE ONLY shared.kiss_recoveries
    ADD CONSTRAINT kiss_recoveries_pkey PRIMARY KEY (pair_key);
ALTER TABLE ONLY shared.kiss_stats
    ADD CONSTRAINT kiss_stats_pkey PRIMARY KEY (pair_key);
ALTER TABLE ONLY shared.marriage_recoveries
    ADD CONSTRAINT marriage_recoveries_pkey PRIMARY KEY (pair_key);
ALTER TABLE ONLY shared.marriage_state
    ADD CONSTRAINT marriage_state_pkey PRIMARY KEY (pair_key);

CREATE INDEX IF NOT EXISTS idx_interaction_blocks_target
    ON shared.interaction_blocks USING btree (guild_id, blocked_user_id);

-- ===========================================================================
-- bot2: RustBot-exclusive data
-- ===========================================================================

CREATE TABLE IF NOT EXISTS bot2.channel_configs (
    channel_id bigint NOT NULL,
    enabled boolean DEFAULT true,
    limits text DEFAULT '{}',
    disabled_commands text DEFAULT '[]',
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.command_usage (
    id serial NOT NULL,
    channel_id bigint,
    command_type text,
    command_name text,
    user_id bigint,
    used_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.dyno_commands (
    id serial NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    command text NOT NULL,
    command_type text NOT NULL,
    channel_id bigint NOT NULL,
    channel_name text NOT NULL,
    message_id bigint,
    "timestamp" timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    reported boolean DEFAULT false,
    report_message_id bigint,
    report_channel_id bigint,
    target_user text,
    reason text,
    evidence_url text
);

CREATE TABLE IF NOT EXISTS bot2.report_logs (
    id serial NOT NULL,
    report_id integer,
    staff_id bigint,
    staff_name text,
    action_type text,
    reason text,
    "timestamp" text
);

CREATE TABLE IF NOT EXISTS bot2.spotify_oauth_state (
    state text NOT NULL,
    user_id bigint NOT NULL,
    expires_at bigint NOT NULL,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.spotify_tokens (
    user_id bigint NOT NULL,
    access_token text NOT NULL,
    refresh_token text NOT NULL,
    scope text,
    expires_at bigint NOT NULL,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.spotify_whitelist (
    user_id bigint NOT NULL,
    added_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.staff_config (
    key text NOT NULL,
    value text NOT NULL,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.staff_metrics (
    id serial NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    date date NOT NULL,
    messages_sent integer DEFAULT 0,
    commands_used integer DEFAULT 0,
    warns_issued integer DEFAULT 0,
    mutes_issued integer DEFAULT 0,
    bans_issued integer DEFAULT 0,
    kicks_issued integer DEFAULT 0,
    timeouts_issued integer DEFAULT 0,
    other_commands integer DEFAULT 0,
    tickets_handled integer DEFAULT 0,
    tickets_participated integer DEFAULT 0,
    reports_made integer DEFAULT 0,
    voice_time integer DEFAULT 0,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.staff_reports (
    id serial NOT NULL,
    user_id bigint NOT NULL,
    username text NOT NULL,
    command_id integer NOT NULL,
    report_type text NOT NULL,
    target_user text,
    reason text NOT NULL,
    evidence_url text,
    report_message_id bigint,
    report_channel_id bigint,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS bot2.ticket_activity_logs (
    id serial NOT NULL,
    ticket_id integer,
    staff_id bigint,
    staff_name text,
    activity_type text,
    description text,
    "timestamp" text
);

CREATE TABLE IF NOT EXISTS bot2.tickets (
    id serial NOT NULL,
    ticket_id bigint NOT NULL,
    channel_id bigint NOT NULL,
    channel_name text NOT NULL,
    creator_id bigint NOT NULL,
    creator_name text NOT NULL,
    first_responder_id bigint,
    first_responder_name text,
    participants text,
    created_at timestamp without time zone DEFAULT CURRENT_TIMESTAMP,
    closed_at timestamp without time zone,
    status text DEFAULT 'open',
    category text,
    messages_count integer DEFAULT 0
);

ALTER TABLE ONLY bot2.channel_configs
    ADD CONSTRAINT channel_configs_pkey PRIMARY KEY (channel_id);
ALTER TABLE ONLY bot2.command_usage
    ADD CONSTRAINT command_usage_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.dyno_commands
    ADD CONSTRAINT dyno_commands_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.report_logs
    ADD CONSTRAINT report_logs_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.spotify_oauth_state
    ADD CONSTRAINT spotify_oauth_state_pkey PRIMARY KEY (state);
ALTER TABLE ONLY bot2.spotify_tokens
    ADD CONSTRAINT spotify_tokens_pkey PRIMARY KEY (user_id);
ALTER TABLE ONLY bot2.spotify_whitelist
    ADD CONSTRAINT spotify_whitelist_pkey PRIMARY KEY (user_id);
ALTER TABLE ONLY bot2.staff_config
    ADD CONSTRAINT staff_config_pkey PRIMARY KEY (key);
ALTER TABLE ONLY bot2.staff_metrics
    ADD CONSTRAINT staff_metrics_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.staff_reports
    ADD CONSTRAINT staff_reports_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.ticket_activity_logs
    ADD CONSTRAINT ticket_activity_logs_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.tickets
    ADD CONSTRAINT tickets_pkey PRIMARY KEY (id);
ALTER TABLE ONLY bot2.tickets
    ADD CONSTRAINT tickets_ticket_id_key UNIQUE (ticket_id);

CREATE INDEX IF NOT EXISTS idx_dyno_commands_reported
    ON bot2.dyno_commands USING btree (reported, user_id);
CREATE INDEX IF NOT EXISTS idx_dyno_commands_user
    ON bot2.dyno_commands USING btree (user_id, "timestamp");
CREATE INDEX IF NOT EXISTS idx_staff_metrics_user_date
    ON bot2.staff_metrics USING btree (user_id, date);
CREATE INDEX IF NOT EXISTS idx_staff_reports_command
    ON bot2.staff_reports USING btree (command_id);
CREATE INDEX IF NOT EXISTS idx_staff_reports_user
    ON bot2.staff_reports USING btree (user_id, created_at);
CREATE INDEX IF NOT EXISTS idx_tickets_responder
    ON bot2.tickets USING btree (first_responder_id);
