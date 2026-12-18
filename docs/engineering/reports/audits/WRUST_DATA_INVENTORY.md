# WRust Data Inventory

## Metadata

- Date: 2026-12-16.
- Related task: WRUST-001 — Data Architecture & Tenant Isolation Audit.
- Audit scope: static reconstruction from source and versioned migrations; no database access.
- Git revision: `a7ecde64b7e775e611d00ab1011f958ef84c6940`.
- Working tree status: modified `AGENTS.md`; untracked `WRUST_AUDIT.md`, `docs.zip` and `docs/engineering/`. The audit describes the inspected working tree, not only the committed revision.
- Methodology: text search across `src/`, `migrations/` and `tests/`; full read of persistence modules, migrations and shared state; targeted read of command/event call sites.
- Limitations: physical schema, row counts, executed migrations and historical data are unknown. No SQL was executed.

## Persistence surfaces

| Surface | Location | Mechanism | Notes |
|---|---|---|---|
| SQLx repositories | `src/persistence/staff.rs`, `relationships.rs`, `repositories.rs`, `honeypot.rs` | `sqlx::query*`, `AssertSqlSafe`, runtime `format!` with whitelisted field names | 79 unique SQL statements inventoried (see SQL inventory). |
| SQLx pool/migrations | `src/persistence/pool.rs:14-21,63-68` | `PgPoolOptions`, `sqlx::migrate!` | Explicit migration only (`rustbot migrate`, `RUN_MIGRATIONS=1`, config flag). |
| Versioned migrations | `migrations/20261115000000_westbot_baseline.sql`, `20261215000000_honeypot.sql`, `20261216000000_unify_public.sql` | DDL, DO block with dynamic SQL | 3 migrations inspected. |
| Test fixture | `tests/fixtures/staging_seed.sql` | Seed SQL | Not executed; referenced for context only. |
| Shared in-memory state | `src/app.rs:56-58` | `Arc<Mutex<HashMap<..>>>` | 3 maps: AFK, pending reminders, report drafts. |
| HTTP/integration caches | `src/integrations/gifs.rs:137` | local `HashMap` | Response deserialization, not durable state. |
| Files | none identified | — | No local file persistence for bot data. |

Inspected directories: `src/persistence`, `src/discord`, `src/jobs`, `src/integrations`, `src/shared`, `src/http`, `migrations`, `tests`. Excluded: `target/`, `.git/`, `docs.zip`, binary/compressed files, `.env` and credential values.

## Migration-derived schema

Reconstructed from migrations; **not** a confirmed physical schema.

- `20261115000000_westbot_baseline.sql`: creates `shared` and `bot2` with 18 tables (6 social in `shared`, 12 in `bot2`) plus primary keys and 7 indexes.
- `20261215000000_honeypot.sql`: creates `bot2.honeypot_channels` and `bot2.honeypot_events` with 3 indexes.
- `20261216000000_unify_public.sql`: iterates 20 table names; moves or merges `bot2`/`shared` tables into `public`, drops legacy tables, resyncs serial sequences, and re-creates honeypot tables/indexes conditionally.

## Active or expected tables

All tables referenced by Rust code are qualified as `public.*`. Expected count: 20 (matching the migration array).

| ID | Table | Expected schema | Referenced by code |
|---|---|---|---|
| ENT-001 | `hug_stats` | public | yes |
| ENT-002 | `kiss_stats` | public | yes |
| ENT-003 | `kiss_recoveries` | public | yes |
| ENT-004 | `marriage_state` | public | yes |
| ENT-005 | `marriage_recoveries` | public | no reference located |
| ENT-006 | `interaction_blocks` | public | yes |
| ENT-007 | `channel_configs` | public | yes |
| ENT-008 | `command_usage` | public | yes |
| ENT-009 | `dyno_commands` | public | yes |
| ENT-010 | `report_logs` | public | no direct INSERT located; DELETE in `clear_stats` |
| ENT-011 | `staff_config` | public | yes |
| ENT-012 | `staff_metrics` | public | yes |
| ENT-013 | `staff_reports` | public | yes |
| ENT-014 | `ticket_activity_logs` | public | yes |
| ENT-015 | `tickets` | public | yes |
| ENT-016 | `spotify_oauth_state` | public | yes |
| ENT-017 | `spotify_tokens` | public | yes |
| ENT-018 | `spotify_whitelist` | public | yes |
| ENT-019 | `honeypot_channels` | public | yes |
| ENT-020 | `honeypot_events` | public | yes |

## Historical tables and schemas

- `shared`: hug_stats, interaction_blocks, kiss_recoveries, kiss_stats, marriage_recoveries, marriage_state (baseline lines 12-71).
- `bot2`: the 12 tables at baseline lines 80-239 plus honeypot tables from `20261215000000_honeypot.sql:4-47`.
- `bot1`: explicitly never created or written by the baseline migration (line 3); its physical existence is unknown.
- `20261216000000_unify_public.sql:38-77` drops legacy tables after copy/move; whether this occurred physically is unknown.

## Entity classification

| ID | Table | Implemented scope | Approved/expected scope | Source |
|---|---|---|---|---|
| ENT-001 | hug_stats | PAIR / global (`pair_key`) | PAIR global | ADR-0005 |
| ENT-002 | kiss_stats | PAIR / global (`pair_key`) | PAIR global | ADR-0005 |
| ENT-003 | kiss_recoveries | PAIR / global (`pair_key`) | PAIR global | ADR-0005 |
| ENT-004 | marriage_state | PAIR / global (`pair_key`) | PAIR global | ADR-0005 |
| ENT-005 | marriage_recoveries | PAIR / global (`pair_key`) | PAIR global, unused | ADR-0005 |
| ENT-006 | interaction_blocks | guild + owner + blocked | UNKNOWN (block semantics not approved) | §5.3 |
| ENT-007 | channel_configs | GUILD by channel id (no `guild_id`) | GUILD | generic isolation |
| ENT-008 | command_usage | GUILD by channel id (no `guild_id`) | GUILD | generic isolation |
| ENT-009 | dyno_commands | USER (`user_id`) | GUILD_USER | ADR-0006 |
| ENT-010 | report_logs | USER (`staff_id`) | GUILD_USER | ADR-0006 |
| ENT-011 | staff_config | GLOBAL key/value | GUILD configuration | ADR-0006 |
| ENT-012 | staff_metrics | USER + date | GUILD_USER + date | ADR-0006 |
| ENT-013 | staff_reports | USER + command_id | GUILD_USER | ADR-0006 |
| ENT-014 | ticket_activity_logs | ticket + staff | GUILD | generic isolation |
| ENT-015 | tickets | ticket_id / channel_id | GUILD | generic isolation |
| ENT-016 | spotify_oauth_state | USER + state | USER | Oauth flow |
| ENT-017 | spotify_tokens | USER | USER | Oauth flow |
| ENT-018 | spotify_whitelist | USER (global list) | GLOBAL/USER | integration config |
| ENT-019 | honeypot_channels | GUILD (`guild_id`) | GUILD | ADR generic + code |
| ENT-020 | honeypot_events | GUILD (`guild_id`) | GUILD | ADR generic + code |

## Entity details

Entities with the largest discrepancies (full evidence in the main audit):

| ID | Logical identity | Physical PK | guild_id | user_id | pair_key | Reads / writes | Deletion policy |
|---|---|---|---|---|---|---|---|
| ENT-009 | guild + user + command | `id serial` | no | yes | no | QRY-005/006/011/013 | `clear_stats` by user only (QRY-013) |
| ENT-012 | guild + user + date | `id serial` | no | yes | no | QRY-001-004/007/008/012 | `clear_stats` by user only (QRY-012) |
| ENT-011 | guild + key | `key` | no | no | no | QRY-022/023/024/025 | none located; upsert overwrites |
| ENT-002 | pair | `pair_key` | no | no (sender/target metadata) | yes | QRY-041-046, QRY-061-066 | QRY-047 clears recoveries |
| ENT-004 | pair | `pair_key` | no | no | yes | QRY-054-060 | divorce clears `married_at` |
| ENT-006 | guild + owner + blocked | `(guild_id, owner_user_id, blocked_user_id)` | yes | yes | no | QRY-050-053 | QRY-051 by full key |

Nota vigente (2026-12-16, ADR-0011): ENT-002 y ENT-003 pueden verse afectadas por comandos de prueba con efectos globales (DATA-012). Esa ruta está prohibida en producción sin excepciones, incluido el propietario. La observación original de WRUST-001 se conserva; no se afirma que los comandos estén ya deshabilitados. Su contención corresponde a WRUST-004.

## Constraints and relationships

- Social tables: PK `pair_key` (baseline lines 60-71). No foreign keys on participant IDs (Discord users are external references).
- Staff tables: surrogate `id serial` PKs (baseline lines 230-239), no UNIQUE on `(guild_id, user_id, date)` because no `guild_id` exists.
- `tickets`: PK `id`, UNIQUE `ticket_id` (baseline 236-239).
- `staff_config`: PK `key` (baseline 228-229) — global key space.
- `honeypot_channels`: PK `channel_id` (baseline-style definition at unify 100-110), with `guild_id` column but no UNIQUE `(guild_id, channel_id)`; Discord channel IDs are globally unique, so collisions are unlikely but not guaranteed by schema.
- No RLS policies, triggers, views or CHECK constraints located in the inspected migrations.

## Index inventory

| Index | Table | Columns | Source |
|---|---|---|---|
| `idx_interaction_blocks_target` | interaction_blocks | (guild_id, blocked_user_id) | baseline:73-74 |
| `idx_dyno_commands_reported` | dyno_commands | (reported, user_id) | baseline:241-242 |
| `idx_dyno_commands_user` | dyno_commands | (user_id, timestamp) | baseline:243-244 |
| `idx_staff_metrics_user_date` | staff_metrics | (user_id, date) | baseline:245-246 |
| `idx_staff_reports_command` | staff_reports | (command_id) | baseline:247-248 |
| `idx_staff_reports_user` | staff_reports | (user_id, created_at) | baseline:249-250 |
| `idx_tickets_responder` | tickets | (first_responder_id) | baseline:251-252 |
| `idx_honeypot_channels_guild` | honeypot_channels | (guild_id) | honeypot:16-17 / unify:112-113 |
| `idx_honeypot_events_guild_created` | honeypot_events | (guild_id, created_at DESC) | honeypot:44-45 / unify:140-141 |
| `idx_honeypot_events_user_created` | honeypot_events | (guild_id, user_id, created_at DESC) | honeypot:46-47 / unify:142-143 |

PK/unique constraints also create indexes. No EXPLAIN, statistics or latency data were collected. Any new index (for example guild-scoped staff lookups) is a candidate pending measurement.

## In-memory state inventory

| ID | Name | Type / key | Scope | Persistence | Restart | Evidence |
|---|---|---|---|---|---|---|
| MEM-001 | `afk` | `Arc<Mutex<HashMap<u64, AfkEntry>>>`, key `user_id` | intended guild/user; implemented by user only | none | lost | `app.rs:12-16,56,87`; `commands/basic.rs:501`; `events.rs:245,253,278` |
| MEM-002 | `pending_reminders` | key = Discord message id | includes `guild_id: Option<u64>` | none | lost | `app.rs:19-31,57,88`; `events.rs:329,386,589`; `jobs/reminders.rs:12-19,68` |
| MEM-003 | `report_drafts` | key = `command_id` | includes `guild_id: Option<u64>` | none | lost | `app.rs:33-45,58,89`; `events.rs:371,655,1287,1436` |

No TTL or size limit was located for any map. All use `std::sync::Mutex::lock().unwrap()`.

## Unknown or ambiguous entities

- ENT-005 `marriage_recoveries`: defined in migrations, no code reference located; do not declare obsolete.
- ENT-006 `interaction_blocks`: guild-scoped while other social data is global; desired semantics not approved.
- ENT-010 `report_logs`: only a DELETE reference located; no INSERT path in inspected code.
- All historical physical state: schemas, rows, divergence and executed migrations unknown.
- AFK, reminders, drafts: desired durability not confirmed.

## Coverage

Covered: all files under `src/persistence/`, all three migrations, `src/app.rs`, `src/jobs/reminders.rs`, targeted call sites in `src/discord/commands/{staff,relationships,honeypot,moderation}.rs`, `src/discord/events.rs`, `src/discord/honeypot.rs`, `src/shared/snowflake.rs`, `src/persistence/pool.rs`. Search patterns: `sqlx::`, `query_as!`, `QueryBuilder`, `HashMap`, `Mutex`, `RwLock`, `DashMap`, table names, config key names, function names.

Not covered in depth: full body of large command files outside staff/social/honeypot flows, external library internals, integration/HR internals, `.env` values, CI configuration. Coverage is partial but sufficient for the prioritized tenant-isolation and migration questions.

## Limitations

Static reconstruction only. No database, production, network, compilation or test execution. Line references correspond to the inspected working tree; uncommitted changes exist. No claim of physical schema, data loss or runtime behavior reproduction is made.
