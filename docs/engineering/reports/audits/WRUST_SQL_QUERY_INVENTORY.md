# WRust SQL Query Inventory

## Metadata

- Date: 2026-12-16.
- Related task: WRUST-001 — Data Architecture & Tenant Isolation Audit.
- Git revision: `a7ecde64b7e775e611d00ab1011f958ef84c6940`; working tree with uncommitted documentation changes.
- Method: static search of `sqlx::query*` calls and helper-generated SQL in `src/persistence/`, then trace to call sites in `src/discord/` and `src/jobs/`.
- Count criterion: one entry per distinct SQL string/statement text, including dynamically formatted variants with different predicates; repeated call sites of an identical string are listed in the same entry. Total unique statements: **79**.

## Discovery methodology

Patterns searched: `sqlx::query`, `sqlx::query_scalar`, `sqlx::query_as`, `query!`-macros, `QueryBuilder`, `AssertSqlSafe`, `format!` SQL, table names and repository function names. All 5 persistence modules were read in full; no compile-time checked macros (`query!`) were found. All SQL is runtime strings bound with parameters. Dynamic field names come from fixed enums/whitelists, not user input.

## Query summary

| Category | QRY range | Count | Main risk |
|---|---|---|---|
| Staff | 001-025 | 25 | No `guild_id` in predicates (DATA-001/002/003/004) |
| Configuration | 022-025, 026-029 | 8 | Global key space and global channel config |
| Channel/usage | 026-032 | 7 | Channel identity used as implicit guild boundary |
| Social | 041-066 | 26 | Global identity intentional; block semantics UNKNOWN |
| Honeypot | 067-079 | 13 | Updates by event id rely on call-site guild checks |
| Spotify/other | 033-040 | 8 | Credential storage; user scope |

Configuration queries appear in both `staff.rs` and `repositories.rs` as distinct SQL strings and are counted once each.

## Staff queries

| ID | File:lines | Function | Operation | Entities | Predicates / origin | Scope | Risk / finding |
|---|---|---|---|---|---|---|---|
| QRY-001 | staff.rs:125 | add_activity | advisory lock | ENT-012 | key `staff_metrics:{user_id}:{today}` | USER | global lock key; DATA-003 |
| QRY-002 | staff.rs:130-136 | add_activity | SELECT id | ENT-012 | user_id, date | USER | no guild; DATA-003 |
| QRY-003 | staff.rs:140-148 | add_activity | UPDATE (dynamic field) | ENT-012 | id | USER | field from enum; no guild |
| QRY-004 | staff.rs:150-159 | add_activity | INSERT (dynamic field) | ENT-012 | user_id, date | USER | no guild; DATA-003 |
| QRY-005 | staff.rs:201-216 | log_dyno_command | INSERT RETURNING | ENT-009 | user_id from event/command | USER | no guild; DATA-004 |
| QRY-006 | staff.rs:228-235 | unreported_commands | SELECT | ENT-009 | user_id, reported=FALSE | USER | cross-guild read; DATA-003 |
| QRY-007 | staff.rs:253-272 | detailed_metrics | SELECT aggregate | ENT-012 | user_id, date>=start | USER | mixes guilds; DATA-003 |
| QRY-008 | staff.rs:310-318 | leaderboard | SELECT aggregate (dynamic field) | ENT-012 | date>=start; GROUP BY user_id, username | GLOBAL | global ranking; DATA-003 |
| QRY-009 | staff.rs:345-360 | create_report | INSERT RETURNING | ENT-013 | user_id, command_id | USER | no guild |
| QRY-010 | staff.rs:362-369 | create_report | UPDATE | ENT-009 | id | USER | no guild |
| QRY-011 | staff.rs:378-387 | staff_reports | SELECT JOIN | ENT-013, ENT-009 | r.user_id, r.created_at; JOIN on command_id | USER | no guild filter in JOIN; DATA-003 |
| QRY-012 | staff.rs:409-412 | clear_stats | DELETE | ENT-012 | user_id | USER | deletes all guilds; DATA-001 |
| QRY-013 | staff.rs:413-416 | clear_stats | DELETE | ENT-009 | user_id | USER | deletes all guilds; DATA-001 |
| QRY-014 | staff.rs:417-420 | clear_stats | DELETE | ENT-013 | user_id | USER | deletes all guilds; DATA-001 |
| QRY-015 | staff.rs:421-424 | clear_stats | DELETE | ENT-010 | staff_id | USER | deletes all guilds; DATA-001 |
| QRY-016 | staff.rs:438-449 | create_ticket | INSERT ON CONFLICT | ENT-015 | ticket_id | GUILD-by-channel | no guild_id column |
| QRY-017 | staff.rs:454-461 | ticket_info | SELECT | ENT-015 | channel_id | GUILD-by-channel | channel id unique globally |
| QRY-018 | staff.rs:491-499 | update_ticket_responder | UPDATE | ENT-015 | channel_id, responder NULL | GUILD-by-channel | single statement; atomic |
| QRY-019 | staff.rs:521-526 | add_ticket_participant | SELECT FOR UPDATE | ENT-015 | channel_id | GUILD-by-channel | row lock; correct pattern |
| QRY-020 | staff.rs:540-544 | add_ticket_participant | UPDATE | ENT-015 | channel_id | GUILD-by-channel | inside tx with QRY-019 |
| QRY-021 | staff.rs:567-578 | log_ticket_activity | INSERT | ENT-014 | ticket_id, staff_id | GUILD-by-ticket | no guild_id column |
| QRY-022 | staff.rs:583-586 | get_config_json | SELECT | ENT-011 | key | GLOBAL | global config; DATA-002 |
| QRY-023 | staff.rs:592-599 | set_config_json | UPSERT | ENT-011 | key | GLOBAL | global overwrite; DATA-002 |
| QRY-024 | repositories.rs:236-241 | StaffConfigRepository::get | SELECT | ENT-011 | key | GLOBAL | duplicate access path |
| QRY-025 | repositories.rs:246-253 | StaffConfigRepository::set | UPSERT | ENT-011 | key | GLOBAL | duplicate access path |

Call sites: QRY-012..015 reached from `commands/staff.rs:517-528` (ADMINISTRATOR) and `events.rs:997-1014` (confirmation checks requester only).

## Social queries

| ID | File:lines | Function | Operation | Entities | Predicates / origin | Scope | Risk / finding |
|---|---|---|---|---|---|---|---|
| QRY-041 | relationships.rs:50-56 | kiss_stats | SELECT | ENT-002 | pair_key | PAIR global | ADR-0005 aligned |
| QRY-042 | relationships.rs:97-100 | update_kiss_stats | advisory lock | ENT-002 | pair_key | PAIR global | correct serialization |
| QRY-043 | relationships.rs:102-107 | update_kiss_stats | SELECT FOR UPDATE | ENT-002 | pair_key | PAIR global | correct |
| QRY-044 | relationships.rs:139-157 | update_kiss_stats | UPSERT | ENT-002 | pair_key; last_channel_id metadata | PAIR global | no guild in identity |
| QRY-045 | relationships.rs:179-191 | force_set_streak | UPSERT | ENT-002 | pair_key | PAIR global | owner-only overwrite; DATA-012 |
| QRY-046 | relationships.rs:199-209 | force_set_kisses | UPSERT | ENT-002 | pair_key | PAIR global | owner-only overwrite; DATA-012 |
| QRY-047 | relationships.rs:215-218 | reset_recoveries | DELETE | ENT-003 | pair_key | PAIR global | owner-only; no transaction with streak reset |
| QRY-048 | relationships.rs:224-227 | hug_stats | SELECT | ENT-001 | pair_key | PAIR global | aligned |
| QRY-049 | relationships.rs:239-249 | update_hug_stats | UPSERT RETURNING | ENT-001 | pair_key | PAIR global | atomic increment |
| QRY-050 | relationships.rs:256-265 | block_user | INSERT ON CONFLICT | ENT-006 | guild_id, owner, blocked | GUILD | semantics UNKNOWN; DATA-010 |
| QRY-051 | relationships.rs:269-277 | unblock_user | DELETE | ENT-006 | full key | GUILD | scoped correctly |
| QRY-052 | relationships.rs:281-289 | is_blocked / is_blocked_either | SELECT | ENT-006 | full key | GUILD | called twice for symmetry; one canonical query |
| QRY-053 | relationships.rs:297-304 | list_blocks | SELECT | ENT-006 | guild_id, owner | GUILD | scoped correctly |
| QRY-054 | relationships.rs:320-326 | marriage_state | SELECT | ENT-004 | pair_key | PAIR global | aligned |
| QRY-055 | relationships.rs:357-372 | sync_unlock | UPSERT | ENT-004 | pair_key | PAIR global | GREATEST preserves unlock |
| QRY-056 | relationships.rs:385-400 | mark_married | UPSERT | ENT-004 | pair_key | PAIR global | COALESCE preserves first date |
| QRY-057 | relationships.rs:413-425 | divorce_pair | UPSERT | ENT-004 | pair_key | PAIR global | clears married_at |
| QRY-058 | relationships.rs:430-438 | get_partner | SELECT | ENT-004 | sender_id/target_id, married_at | PAIR global | no pair_key literal but equivalent identity |
| QRY-059 | relationships.rs:448-453 | all_married_pairs | SELECT | ENT-004 | married_at | GLOBAL | intentional global listing |
| QRY-060 | relationships.rs:467-477 | set_love_phrase | UPSERT | ENT-004 | pair_key | PAIR global | aligned |
| QRY-061 | relationships.rs:483-488 | recovery_state | SELECT | ENT-003 | pair_key | PAIR global | month compared in Rust |
| QRY-062 | relationships.rs:519-522 | recover_streak | advisory lock | ENT-002/003 | pair_key | PAIR global | correct |
| QRY-063 | relationships.rs:524-529 | recover_streak | SELECT FOR UPDATE | ENT-002 | pair_key | PAIR global | correct |
| QRY-064 | relationships.rs:544-549 | recover_streak | SELECT FOR UPDATE | ENT-003 | pair_key | PAIR global | correct |
| QRY-065 | relationships.rs:570-577 | recover_streak | UPDATE | ENT-002 | pair_key | PAIR global | inside tx |
| QRY-066 | relationships.rs:580-588 | recover_streak | UPSERT | ENT-003 | pair_key | PAIR global | inside tx |

No social query uses `guild_id` except the block family (ENT-006), whose semantics are unconfirmed.

## Configuration queries

See QRY-022/023 (staff key/value), QRY-024/025 (duplicate repository), QRY-026-029 (channel config below), and honeypot config QRY-022/023 call sites in `commands/honeypot.rs:617-653,729-819`. Keys located: `staff_roles`, `coordinator_roles`, `support_channel`, `moderation_channel`, `logs_channel`, `ticket_categories`, `dyno_prefix`, `honeypot_log_channel`, `honeypot_log_role`, `honeypot_appeal_url`. None contains a guild identifier (DATA-002, DATA-005).

## Operational state queries

No SQL persists AFK, pending reminders or report drafts. Their only persistence-touching paths are config reads for delivery channels: QRY-022 (`logs_channel`, `support_channel`) at `jobs/reminders.rs:24` and `events.rs:324,566`. See MEM-001..003 in the data inventory.

## Other persistence queries

| ID | File:lines | Function | Operation | Entities | Notes |
|---|---|---|---|---|---|
| QRY-026 | repositories.rs:11-17 | ChannelConfigRepository::get | SELECT | ENT-007 | by channel_id |
| QRY-027 | repositories.rs:23-31 | set_enabled | UPSERT | ENT-007 | by channel_id |
| QRY-028 | repositories.rs:36-45 | set_limits | UPSERT | ENT-007 | by channel_id |
| QRY-029 | repositories.rs:54-63 | set_disabled_commands | UPSERT | ENT-007 | by channel_id |
| QRY-030 | repositories.rs:181-191 | CommandUsageRepository::record | INSERT | ENT-008 | channel_id, user_id |
| QRY-031 | repositories.rs:200-209 | count_type_in_window | SELECT COUNT | ENT-008 | channel_id, type, `used_at > since` |
| QRY-032 | repositories.rs:218-227 | count_in_window | SELECT COUNT | ENT-008 | channel_id, name, `used_at >= since` |
| QRY-033 | repositories.rs:265-273 | SpotifyStateRepository::create | INSERT | ENT-016 | state PK |
| QRY-034 | repositories.rs:279-287 | SpotifyStateRepository::consume | DELETE RETURNING | ENT-016 | atomic single statement |
| QRY-035 | repositories.rs:318-335 | SpotifyTokenRepository::upsert | UPSERT | ENT-017 | stores tokens in DB; DATA-015 |
| QRY-036 | repositories.rs:339-345 | SpotifyTokenRepository::get | SELECT | ENT-017 | by user_id |
| QRY-037 | repositories.rs:357-361 | SpotifyTokenRepository::delete | DELETE | ENT-017 | by user_id |
| QRY-038 | repositories.rs:399-406 | SpotifyWhitelistRepository::add | INSERT ON CONFLICT | ENT-018 | by user_id |
| QRY-039 | repositories.rs:409-414 | SpotifyWhitelistRepository::remove | DELETE | ENT-018 | by user_id |
| QRY-040 | repositories.rs:417-422 | SpotifyWhitelistRepository::list | SELECT | ENT-018 | global list |
| QRY-067 | honeypot.rs:59-65 | schema_ready | SELECT to_regclass | ENT-019/020 | runtime schema detection |
| QRY-068 | honeypot.rs:73-80 | get_channel | SELECT | ENT-019 | guild_id + channel_id |
| QRY-069 | honeypot.rs:86-92 | list_channels | SELECT | ENT-019 | guild_id |
| QRY-070 | honeypot.rs:119-136 | upsert_channel | UPSERT | ENT-019 | channel_id conflict; guild_id overwritten |
| QRY-071 | honeypot.rs:141-148 | delete_channel | DELETE | ENT-019 | guild_id + channel_id |
| QRY-072 | honeypot.rs:152-156 | delete_all_channels | DELETE | ENT-019 | guild_id |
| QRY-073 | honeypot.rs:160-178 | create_event | INSERT RETURNING | ENT-020 | includes guild_id |
| QRY-074 | honeypot.rs:188-197 | recent_event_exists | SELECT EXISTS | ENT-020 | guild_id + user_id + time |
| QRY-075 | honeypot.rs:201-207 | set_event_action_result | UPDATE | ENT-020 | id only |
| QRY-076 | honeypot.rs:218-230 | update_event_log | UPDATE | ENT-020 | id only |
| QRY-077 | honeypot.rs:235-244 | get_event | SELECT | ENT-020 | id only |
| QRY-078 | honeypot.rs:309-319 | record_event_report | UPDATE | ENT-020 | id only |
| QRY-079 | honeypot.rs:324-332 | clear_event_image | UPDATE | ENT-020 | id only |

QRY-075..079 rely on call-site checks: `event_matches_guild` at `src/discord/honeypot.rs:900-905,950,1053,1272` (DATA-016, NO_ISSUE_IDENTIFIED).

## Dynamic or unresolved SQL

- QRY-003/004 and QRY-008: column names injected via `format!` from `MetricField::as_str()` and a whitelist in `leaderboard`; not user-controlled (AssertSqlSafe used).
- Migration `20261216000000_unify_public.sql:47-76`: `cols` computed from `information_schema.columns`, then interpolated with `format`. Unresolved at analysis time because it depends on physical schemas; see MIG-001/002.
- No `QueryBuilder`, `query!`, `query_as!`, `query_scalar!` compile-time macros or loaded SQL files were located.

## Transaction boundaries

- Explicit transactions: `add_activity` (QRY-001-004), `create_report` (QRY-009/010), `clear_stats` (QRY-012-015), `add_ticket_participant` (QRY-019/020), `update_kiss_stats` (QRY-042-046), `recover_streak` (QRY-062-068).
- Single-statement atomic operations: QRY-016, QRY-018, QRY-034, QRY-035, QRY-038, QRY-049, QRY-050, QRY-055-057, QRY-060, QRY-070-079.
- Multi-transaction sequences: `log_dyno_command` (QRY-005 then two `add_activity` transactions), `create_report` (QRY-009/010 tx then `add_activity`), `update_ticket_responder` / `add_ticket_participant` (SQL tx then `add_activity`). Failure between steps leaves partial state (DATA-006).
- Advisory locks: QRY-001 (per user+day), QRY-042 and QRY-062 (per pair), all `pg_advisory_xact_lock`.

## Query-to-entity mapping

ENT-001: QRY-048/049. ENT-002: QRY-041-046, QRY-061-066. ENT-003: QRY-045, QRY-061, QRY-064, QRY-066. ENT-004: QRY-054-060. ENT-005: none. ENT-006: QRY-050-053. ENT-007: QRY-026-029. ENT-008: QRY-030-032. ENT-009: QRY-005/006/010/011/013. ENT-010: QRY-015. ENT-011: QRY-022-025. ENT-012: QRY-001-004/007/008/012. ENT-013: QRY-009/011/014. ENT-014: QRY-021. ENT-015: QRY-016-020. ENT-016: QRY-033/034. ENT-017: QRY-035-037. ENT-018: QRY-038-040. ENT-019: QRY-067-072. ENT-020: QRY-073-079.

## Findings references

DATA-001: QRY-012-015. DATA-002: QRY-022-025 plus config call sites. DATA-003: QRY-001-011. DATA-004: QRY-005-015. DATA-005: QRY-022/023 honeypot keys. DATA-006: QRY-005/009/018/020. DATA-010: QRY-050-053. DATA-011: QRY-041-049/QRY-054-066. DATA-012: QRY-045-047. DATA-016: QRY-075-079.

Nota vigente (2026-12-16, ADR-0011): QRY-045-047 (`force_set_streak`, `force_set_kisses`, `reset_recoveries`) están sujetos a la prohibición de comandos globales destructivos en producción, sin excepciones para el propietario. La auditoría observó que están restringidos al propietario; no afirma que estén deshabilitados. Su contención corresponde a WRUST-004.

## Coverage

All `sqlx::query*` occurrences found by the initial search (90 matches including imports and tests) were reviewed; 79 unique statements were inventoried. Call sites were traced for staff, social and honeypot flows. Routes not fully traced: some command bodies outside the prioritized flows and external library internals.

## Limitations

No SQL was executed. No proof of physical tables, constraints or plans. Line numbers correspond to the inspected working tree. Dynamic migration SQL cannot be resolved without a physical schema.
