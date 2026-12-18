# WRUST-001 — Data Architecture & Tenant Isolation Audit

## 1. Metadata

- Date: 2026-12-16.
- Related task: WRUST-001 — Data Architecture & Tenant Isolation Audit.
- Auditor: OpenCode Go (static analysis only).
- Git revision: `a7ecde64b7e775e611d00ab1011f958ef84c6940`.
- Working tree: modified `AGENTS.md`; untracked `WRUST_AUDIT.md`, `docs.zip`, `docs/engineering/`. The audit describes the inspected working tree, not only the commit.
- Companion inventories: [WRUST_DATA_INVENTORY.md](WRUST_DATA_INVENTORY.md), [WRUST_SQL_QUERY_INVENTORY.md](WRUST_SQL_QUERY_INVENTORY.md).
- Evidence levels: STATIC_CONFIRMED, POTENTIAL, UNKNOWN, NO_ISSUE_IDENTIFIED.
- No database, production, network, compilation or test access.

## 2. Executive summary

- Entities inventoried: **20** (20 expected tables; 1 with no code reference located).
- Unique SQL statements inventoried: **79**, plus 1 migration-time dynamic SQL block that cannot be resolved without a physical schema.
- Migrations inspected: **3**.
- In-memory states identified: **3**.
- Findings: **20** — CRITICAL 1, HIGH 4, MEDIUM 8, LOW 2, INFO 5. Recalculado en la revisión posterior de WRUST-002 a partir de las 20 fichas individuales.
- Evidence: STATIC_CONFIRMED 12, POTENTIAL 5, UNKNOWN 1, NO_ISSUE_IDENTIFIED 2. NO_ISSUE_IDENTIFIED refers to reviewed surfaces, not to defects.
- Main staff problem: staff metrics, commands, reports and configuration have **no `guild_id`**; a guild administrator can delete another guild's statistics, and configuration changes in one guild apply globally.
- Social data: global identity via ordered `pair_key` is coherent with ADR-0005; no `guild_id` in social keys was found. Block entities are guild-scoped and their desired semantics remain UNKNOWN.
- Migration risk: `ON CONFLICT DO NOTHING` over a computed column intersection can silently omit divergent legacy rows, followed by legacy table drops; physical state is unknown.
- Pending decisions: staff provenance, scope of blocks/drafts/AFK/reminders, and authorization model for staff configuration.
- Immediate recommendation: freeze destructive staff operations (`clear_stats`) and configuration changes from multiple guilds until per-guild scope is designed; perform no migration against real data without a verified backup and isolated rehearsal.

## 3. Scope and methodology

Static inventory of persistence surfaces (Etapa A), migration reconstruction (B), entity classification (C), SQL inventory (D), call-site tracing (E), staff audit (F), social audit (G), migration reconciliation audit (H), in-memory audit (I), transactions/concurrency (J), future test design (K) and remediation planning (L). Full reads of the four persistence modules, three migrations, `app.rs`, `reminders.rs`, `pool.rs`, `snowflake.rs`; targeted reads of command and event call sites. Search patterns and exclusions are recorded in the companion inventories.

## 4. Approved architectural decisions

ADR-0001 (Serenity + Poise), ADR-0002 (modular monolith), ADR-0003 (PostgreSQL first), ADR-0004 (WRust-exclusive database, `public` schema), ADR-0005 (global social data), ADR-0006 (guild-scoped staff). They were applied as acceptance criteria, not re-evaluated. No new ADR was created during WRUST-001. Posteriormente, el propietario aprobó ADR-0011 (2026-12-16), que revoca la decisión anterior sobre OWN-005; esta revisión documental incorpora ese requisito sin alterar las conclusiones originales de la auditoría.

## 5. Current data architecture

```mermaid
flowchart TB
    Discord[Commands, events, components] --> App[Data: 3 in-memory HashMaps]
    Discord --> Repos[SQLx repositories]
    App --> Repos
    Repos --> Public[(PostgreSQL public: 20 expected tables)]
    Repos --> Config[(public.staff_config: global keys)]
    Jobs[Tokio loops] --> Repos
    Jobs --> App
    Migrate[rustbot migrate / RUN_MIGRATIONS] --> Public
```

Uncommitted honeypot work is present in the working tree; line references reflect it. WestBot compatibility is not implemented as a requirement; legacy schemas may still exist physically.

## 6. Entity scope classification

Implemented vs approved scope is tabulated in [WRUST_DATA_INVENTORY.md](WRUST_DATA_INVENTORY.md#entity-classification). Summary: 4 PAIR-global social entities aligned, 1 PAIR entity unused, 1 guild-scoped block entity with UNKNOWN desired semantics, 4 staff entities implemented USER/GLOBAL but approved GUILD_USER/GUILD, 3 channel/ticket entities scoped implicitly by globally unique channel/ticket IDs, 3 Spotify/USER entities, 2 honeypot/GUILD entities, and 2 config/usage entities.

## 7. Staff tenant isolation

```mermaid
flowchart LR
    subgraph Actual
      GA[Guild A admin] --> SC[(staff_config key)]
      GB[Guild B admin] --> SC
      SC --> IS[is_staff: global roles]
      GA --> CS[clear_stats by user_id]
      GB --> CS
      CS --> SM[(staff_metrics: no guild_id)]
    end
    subgraph Objetivo ADR-0006
      GA2[Guild A] --> SCA[(staff_config guild_id + key)]
      GB2[Guild B] --> SCB[(staff_config guild_id + key)]
      GA2 --> SMA[(staff_metrics guild_id + user_id + date)]
      GB2 --> SMB[(staff_metrics guild_id + user_id + date)]
    end
```

Current behavior: `staff_metrics`, `dyno_commands`, `staff_reports`, `report_logs`, `ticket_activity_logs` and `staff_config` contain no `guild_id`. `clear_stats` deletes by user across all guilds. `detailed_metrics` and `leaderboard` aggregate across guilds. Configuration keys (`staff_roles`, `support_channel`, `logs_channel`, etc.) are global. Verified discrepancies: DATA-001, DATA-002, DATA-003, DATA-004, DATA-005. Honeypot event update paths were checked and do perform guild verification at call sites (DATA-016).

## 8. Global social data integrity

```mermaid
flowchart LR
    U1[User X] --> PK[pair_key = min_uid_max_uid]
    U2[User Y] --> PK
    PK --> KS[(kiss_stats: global)]
    PK --> HS[(hug_stats: global)]
    PK --> MS[(marriage_state: global)]
    PK --> KR[(kiss_recoveries: global)]
    GA[Guild A] --> PK
    GB[Guild B] --> PK
```

`pair_key` is order-independent (`src/shared/snowflake.rs:12-15`), has no guild component, and is used consistently in kiss, hug and marriage tables. Increments use transactional advisory locks, `FOR UPDATE` and UPSERT (QRY-042-044, QRY-048-049, QRY-054-066). `last_channel_id` is metadata only; global identity is preserved. No discrepancy with ADR-0005 was found for these four features. Open questions: block semantics (guild-scoped) and owner-only global reset commands.

## 9. Migration history and public schema reconciliation

```mermaid
flowchart LR
    B1[bot1: not created by baseline] -.unknown.-> U
    SH[shared: 6 social tables] --> U[unify_public DO block]
    B2[bot2: 12 + 2 honeypot tables] --> U
    U -->|if public absent| MV[ALTER TABLE SET SCHEMA public]
    U -->|if public present| CP[INSERT columns in common ON CONFLICT DO NOTHING]
    CP --> DROP[DROP legacy table]
    MV --> PUB[(public: 20 expected tables)]
    DROP --> PUB
```

`20261216000000_unify_public.sql:44-76` chooses between moving and merging, computes the column intersection from `information_schema`, uses `ON CONFLICT DO NOTHING` and then drops the legacy table. No conflict logging, row-count validation or divergence detection exists in the SQL. Sequences are resynchronized at lines 80-94. No explicit transaction appears in the migration text; SQLx `migrate!` default behavior is not verified from this repository. Physical status is unknown.

## 10. Historical data provenance

Staff tables have no `guild_id`; therefore existing rows cannot be assigned to a guild from the inspected artifacts. Provenance classes: for staff metrics/reports/dyno commands, **unknown**; for tickets and ticket logs, **potentially recoverable** from global channel IDs (not verified against Discord); for honeypot, **available** (`guild_id` column). No arbitrary guild assignment or default guild is recommended. Reassigning historical staff rows is blocked on a decision and an authorized physical investigation.

## 11. In-memory state and durability

| ID | State | Key | Durability class | Restart | Multi-process |
|---|---|---|---|---|---|
| MEM-001 | AFK | `user_id` | UNKNOWN (no documented requirement) | lost | not shared; cross-guild key collision |
| MEM-002 | pending reminders | Discord message id | UNKNOWN (delivery guarantee not documented) | lost | not shared; duplicated work possible |
| MEM-003 | report drafts | command_id | DURABLE_REQUIRED (según ADR-0008; no implementado) | lost | not shared |

No TTL/size limits; `std::sync::Mutex::lock().unwrap()` used. `ignored_reminders_loop` deletes an entry only after successful delivery; with no configured `logs_channel` or repeated delivery failures, entries are retried every 30 minutes without a bound (`jobs/reminders.rs:8-71`). This corrects historical audit finding 22, which described removal after logging an error. Loops are spawned with discarded handles (`main.rs:151-152`); only Ctrl-C is handled (`main.rs:155-159`).

## 12. Transactions and concurrency

Verified good patterns: advisory locks plus `FOR UPDATE` for social counters and ticket participants; single-statement UPSERTs for increments; atomic OAuth state consumption. Risks: `log_dyno_command` and `create_report` commit persistence before `add_activity` in separate transactions, so a failure leaves command/report written but metrics unincremented (DATA-006). `leaderboard` groups across all users/guilds (DATA-003). No transaction spans a Discord API call. No claim of an actual race is made without the stated preconditions.

## 13. Constraints and referential integrity

All staff tables use surrogate `id serial` PKs with no `(guild_id, user_id, date)` uniqueness because `guild_id` is absent. Social PKs are `pair_key`; no FK constrains Discord user IDs (treated as external references). `tickets` has UNIQUE `ticket_id`. `staff_config` PK is `key`. No CHECK, RLS or triggers located. `honeypot_channels` PK is `channel_id` with a `guild_id` column; no composite UNIQUE. No recommendation to add FKs to all Discord identifiers.

## 14. Query efficiency and index candidates

Existing indexes are listed in the data inventory. Candidates, pending measurement: `(guild_id, user_id, date)` for staff metrics after scope correction; `(guild_id, user_id, created_at)` for staff reports; `(guild_id, channel_id)` for channel-scoped lookups. No EXPLAIN, volume, latency or sequential-scan claim is made. Current `idx_staff_metrics_user_date` and `idx_dyno_commands_user` support global, not guild-scoped, access.

## 15. Data-related security

Staff-authorization path: `is_staff` reads a single global `staff_roles` list (`staff.rs:618-623`); any guild administrator can add a role via `/staff config_roles` (`commands/staff.rs:634-692`), so staff status is global. Discord `ADMINISTRATOR` is checked for `clear_stats` but scoped to the invoking guild, while the data deletion is global. Spotify tokens are stored in plaintext columns (`repositories.rs:317-335`); `Debug` redaction exists (`repositories.rs:300-310`). All application SQL uses parameter binding; dynamic field names come from fixed whitelists. No secrets were read or reproduced.

## 16. Consolidated findings

### DATA-001 — Cross-guild deletion of staff statistics

- Severity: CRITICAL.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-009, ENT-010, ENT-012, ENT-013.
- Affected queries: QRY-012, QRY-013, QRY-014, QRY-015.
- Related migration: baseline lines 152-185 (no guild_id columns).
- Related ADR: ADR-0006.
- Affected functionality: `/staff clear_stats` and its confirmation component.

#### Expected behavior
A reset in Guild A must not modify Guild B data (ADR-0006, acceptance scenario C).
#### Observed behavior
All four DELETE statements filter only by `user_id`/`staff_id`. El esquema actual no distingue registros por servidor: no se afirma que existan filas físicamente etiquetadas como pertenecientes a Guild B.
#### Evidence
`src/persistence/staff.rs:407-427`; call sites `src/discord/commands/staff.rs:517-528` and `src/discord/events.rs:997-1014`; component checks only that the requester is the invoking user.
#### Failure scenario
An administrator of Guild A confirms a reset for User X; la operación elimina información acumulada desde distintos servidores para ese mismo usuario. No se requiere que las filas estén etiquetadas con un `guild_id`.
#### Preconditions
Un mismo usuario tiene actividad de staff en más de un servidor y la operación global alcanza todas esas filas; quien invoca tiene ADMINISTRATOR en Guild A.
#### Impact
Posible modificación no autorizada de información de otros servidores y pérdida de integridad histórica.
#### Recommended direction
Introduce guild-scoped identity and include `guild_id` in every staff predicate; re-validate authorization at confirmation time using the guild context.
#### Migration considerations
Historical rows lack provenance; do not assign a guild arbitrarily.
#### Validation required
TEST-003, TEST-007, TEST-008, TEST-011.
#### Remaining uncertainty
Whether production contains affected rows.

### DATA-002 — Global staff configuration keys

- Severity: HIGH.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-011.
- Affected queries: QRY-022, QRY-023, QRY-024, QRY-025 and all config call sites.
- Related migration: baseline lines 146-150, 228-229.
- Related ADR: ADR-0006.
- Affected functionality: staff roles, channels, ticket categories, honeypot reporting.

#### Expected behavior
Each server owns its staff configuration and roles.
#### Observed behavior
`public.staff_config` is keyed by a global string; commands write plain keys such as `staff_roles`; `is_staff` checks a single global list.
#### Evidence
`src/persistence/staff.rs:582-600,618-623`; `src/discord/commands/staff.rs:654-692,711,772-792,818,888-906`; `src/discord/events.rs:324,409-441`; `src/discord/honeypot.rs:41-44,651,1347`.
#### Failure scenario
An admin in Guild A adds a role or changes `support_channel`, altering staff status or report routing in Guild B.
#### Preconditions
Two guilds use the same bot instance and any admin modifies a key.
#### Impact
Cross-guild configuration and authorization changes.
#### Recommended direction
Model configuration as `(guild_id, key)` or equivalent, and resolve keys from command/event guild context only.
#### Migration considerations
Existing global keys need an explicit, authorized ownership decision; do not copy to all guilds.
#### Validation required
TEST-001, TEST-002, TEST-011, TEST-015.
#### Remaining uncertainty
None for the code behavior; ownership of historical values is unknown.

### DATA-003 — Staff metrics and leaderboard aggregate across guilds

- Severity: HIGH.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-009, ENT-012, ENT-013.
- Affected queries: QRY-001-011.
- Related migration: baseline lines 152-185, 245-250.
- Related ADR: ADR-0006.
- Affected functionality: detailed metrics, leaderboard, unreported commands.

#### Expected behavior
Guild A sees only its own users' metrics.
#### Observed behavior
Queries filter by `user_id` and date only; `leaderboard` groups all users with no guild predicate.
#### Evidence
`src/persistence/staff.rs:114-163,223-249,251-329`.
#### Failure scenario
User X has 20h in Guild A and 10h in Guild B; `detailed_metrics` returns a combined total and the ranking mixes both guilds.
#### Preconditions
Same user active in multiple guilds.
#### Impact
Incorrect reporting and cross-tenant data exposure.
#### Recommended direction
Add guild scope to identity, predicates, lock keys and aggregations.
#### Migration considerations
Historical aggregation cannot be split without provenance.
#### Validation required
TEST-003-006, TEST-009, TEST-010.
#### Remaining uncertainty
None for the query text.

### DATA-004 — Historical staff rows have no server provenance

- Severity: HIGH.
- Evidence level: POTENTIAL.
- Affected entities: ENT-009, ENT-010, ENT-012, ENT-013, ENT-014.
- Affected queries: QRY-005-015, QRY-021.
- Related migration: baseline lines 152-195; unify lines 44-76.
- Related ADR: ADR-0006.
- Affected functionality: all staff history.

#### Expected behavior
Each historical row belongs to a known guild or is explicitly quarantined.
#### Observed behavior
No guild identifier exists in these tables; no backfill logic was located. La ausencia de `guild_id` no demuestra que la procedencia sea imposible de recuperar: puede existir evidencia externa no inspeccionada. No se ha determinado esa procedencia.
#### Evidence
`migrations/20261115000000_westbot_baseline.sql:152-195`; `src/persistence/staff.rs` (no `guild_id` references).
#### Failure scenario
A naive migration assigns all rows to one guild or invents IDs, corrupting history.
#### Preconditions
A remediation attempts to add `guild_id NOT NULL`.
#### Impact
Irreversible loss of attribution.
#### Recommended direction
Inventory physical rows first; classify provenance per row type; quarantine unknown rows; require owner decision.
#### Migration considerations
Backup and isolated rehearsal mandatory.
#### Validation required
TEST-011-014, migration rehearsal tests.
#### Remaining uncertainty
Physical row counts and any recoverable provenance.

### DATA-005 — Global honeypot reporting configuration

- Severity: MEDIUM.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-011, ENT-019, ENT-020.
- Affected queries: QRY-022, QRY-023 honeypot key call sites.
- Related migration: not applicable.
- Related ADR: ADR-0006 (tenant isolation principle).
- Affected functionality: honeypot log channel/role and appeal URL.

#### Expected behavior
Honeypot log routing and appeal link are per-server settings.
#### Observed behavior
`honeypot_log_channel`, `honeypot_log_role` and `honeypot_appeal_url` are stored as global keys despite per-guild honeypot channels.
#### Evidence
`src/discord/commands/honeypot.rs:617-653,729-819`; `src/discord/honeypot.rs:41-44,460,651,1347`.
#### Failure scenario
An admin in Guild A changes the appeal link or log channel used by Guild B.
#### Preconditions
Multiple guilds configure honeypot.
#### Impact
Misrouted evidence and incorrect appeal information.
#### Recommended direction
Move these keys to guild-scoped configuration together with DATA-002.
#### Migration considerations
Same as DATA-002.
#### Validation required
TEST-001, TEST-002.
#### Remaining uncertainty
None for the code behavior.

### DATA-006 — Multi-transaction staff writes

- Severity: MEDIUM.
- Evidence level: POTENTIAL.
- Affected entities: ENT-009, ENT-012, ENT-013, ENT-015.
- Affected queries: QRY-005, QRY-009, QRY-010, QRY-018, QRY-020.
- Related migration: not applicable.
- Related ADR: not applicable.
- Affected functionality: command logging, reports, ticket activity.

#### Expected behavior
A logical operation either completes fully or is recoverable.
#### Observed behavior
`log_dyno_command` writes the command and then calls `add_activity` twice in separate transactions; `create_report` commits then increments metrics; ticket helpers update SQL then increment metrics outside the transaction.
#### Evidence
`src/persistence/staff.rs:189-221,332-374,485-512,514-557`.
#### Failure scenario
Metrics increment fails after the command/report is committed, leaving inconsistent counts.
#### Preconditions
An error between committed steps.
#### Impact
Partial state and undercounting.
#### Recommended direction
Combine related writes in one transaction or add an idempotent reconciliation job.
#### Migration considerations
Reconciliation of existing undercounts requires a separate decision.
#### Validation required
TEST-013 and fault-injection tests.
#### Remaining uncertainty
Frequency of failure.

### DATA-007 — AFK state keyed only by user

- Severity: MEDIUM.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: MEM-001 (no table).
- Affected queries: not applicable.
- Related migration: not applicable.
- Related ADR: ADR-0007 (aprobada con posterioridad a la auditoría; no implementada).
- Affected functionality: AFK.

#### Expected behavior
Comportamiento observado: global por usuario. Requisito aprobado posteriormente (ADR-0007, 2026-12-16): AFK independiente por servidor con identidad `guild_id + user_id`. La corrección no está implementada.
#### Observed behavior
`HashMap<u64, AfkEntry>` keyed by `user_id`; no guild, TTL or size bound; lost on restart.
#### Evidence
`src/app.rs:12-16,56,87`; `src/discord/commands/basic.rs:501`; `src/discord/events.rs:245,253,278`.
#### Failure scenario
A user's AFK state set in Guild A is observed in Guild B; memory grows without bound.
#### Preconditions
Same user active in multiple guilds.
#### Impact
Cross-guild state leakage and unbounded memory.
#### Recommended direction
Decide desired scope first; then key by `(guild_id, user_id)` if local, add TTL/bounds; do not persist indiscriminately.
#### Migration considerations
None (ephemeral).
#### Validation required
TEST-003, TEST-013 (adapted to AFK).
#### Remaining uncertainty
Desired AFK semantics.

### DATA-008 — Reminder and draft durability

- Severity: MEDIUM.
- Evidence level: POTENTIAL.
- Affected entities: MEM-002, MEM-003, ENT-011.
- Affected queries: QRY-022 (`logs_channel`, `support_channel`).
- Related migration: not applicable.
- Related ADR: ADR-0008 (aprobada con posterioridad a la auditoría; no implementada).
- Affected functionality: report reminders and drafts.

#### Expected behavior
Requisito aprobado el 2026-12-16: recordatorios persistentes con reintentos limitados y estados pendiente/completado/fallido; borradores con persistencia temporal y expiración, sin retención indefinida. No se promete entrega `exactly-once`.
#### Observed behavior
Both maps are process-local, unbounded and lost on restart. `logs_channel` is global; removal occurs only after successful delivery; no retry bound identified. Cada proceso mantiene su propio mapa; la existencia de mapas independientes no demuestra por sí sola procesamiento duplicado.
#### Evidence
`src/app.rs:19-45,57-58,88-89`; `src/jobs/reminders.rs:8-71`; `src/discord/events.rs:324,371-389,589,655,1287,1436`.
#### Failure scenario
Se distinguen cuatro situaciones: (1) pérdida tras reinicio, por residir solo en memoria; (2) falta de coordinación entre procesos, sin que ello demuestre duplicación efectiva; (3) riesgo de duplicación si dos procesos reciben y procesan el mismo recordatorio, condición que requiere verificación adicional; (4) reintentos sin límite identificado cuando falla la entrega o no hay `logs_channel` configurado: la entrada solo se elimina tras entrega exitosa.
#### Preconditions
Reinicio, fallo de entrega sostenido, ausencia de canal global configurado o ejecución concurrente de más de un proceso.
#### Impact
Lost or misrouted notifications and unbounded memory.
#### Recommended direction
La dirección original de "decidir requisitos" quedó resuelta: implementar la persistencia aprobada en ADR-0008, con reintentos acotados, distinción de estados, TTL para borradores y canales de entrega con ámbito de servidor. No clasificar borradores como `CACHE`: no pueden reconstruirse desde una fuente de verdad.
#### Migration considerations
Potential future durable table, not authorized here.
#### Validation required

TEST-013 to TEST-016.
#### Remaining uncertainty
Parámetros técnicos pendientes de ADR-0008: número de reintentos, backoff, TTL, cuotas, límites de tamaño, identidad de borradores y tratamiento de entregas ambiguas.

### DATA-009 — Migration merge can silently omit divergent rows

- Severity: HIGH.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: all legacy-to-public tables.
- Affected queries: dynamic SQL in unify migration lines 44-76.
- Related migration: `migrations/20261216000000_unify_public.sql`.
- Related ADR: ADR-0004.
- Affected functionality: database consolidation.

#### Expected behavior
All meaningful historical rows are preserved or conflicts are detected and resolved.
#### Observed behavior
When `public.<table>` already exists, only intersection columns are copied with `ON CONFLICT DO NOTHING`; any conflict is ignored and the legacy table is then dropped. No divergence check or logging exists.
#### Evidence
`migrations/20261216000000_unify_public.sql:44-76`; header lines 4-6 state "public wins conflicts".
#### Failure scenario
A legacy row shares a PK with a different public row; the legacy content is not copied and then the source table is dropped.
#### Preconditions
Both schemas contain the table with conflicting keys and divergent values.
#### Impact
Potential permanent loss of historical information; no real loss is asserted without data inspection.
#### Recommended direction
Physical inventory, row comparison and isolated rehearsal before any execution; consider explicit conflict reporting instead of silent ignore in a *new* migration, never by editing this historical file.
#### Migration considerations
High; backup and verified restore required.
#### Validation required
Migration rehearsal TEST-011-014.
#### Remaining uncertainty
Whether conflicts exist physically.

### DATA-010 — Block semantics not approved

- Severity: MEDIUM.
- Evidence level: UNKNOWN.
- Affected entities: ENT-006.
- Affected queries: QRY-050-055.
- Related migration: baseline lines 19-24, 62-63, 73-74.
- Related ADR: ADR-0005 (does not cover blocks), §5.3 of the task.
- Affected functionality: social blocks.

#### Expected behavior
Not confirmed; blocks are not among the globally approved social features.
#### Observed behavior
Blocks are keyed by `(guild_id, owner_user_id, blocked_user_id)` and all reads/writes include `guild_id`; `is_blocked_either` checks both directions.
#### Evidence
`src/persistence/relationships.rs:255-316`; `src/discord/commands/interactions.rs:70-81,637,686`.
#### Failure scenario
None established; risk is a future decision mismatch, not a current defect.
#### Preconditions
A future requirement expects global blocks.
#### Impact
Possible semantic mismatch after an owner decision.
#### Recommended direction
Request a functional decision; do not add `guild_id` to global social keys and do not remove it from blocks without approval.
#### Migration considerations
Depends on the decision.
#### Validation required
TEST-006 (adapted to blocks).
#### Remaining uncertainty
Desired scope and symmetry policy.

### DATA-011 — Global social identity is coherent with ADR-0005

- Severity: INFO.
- Evidence level: NO_ISSUE_IDENTIFIED.
- Affected entities: ENT-001-004.
- Affected queries: QRY-041-049, QRY-054-066.
- Related migration: baseline lines 12-71.
- Related ADR: ADR-0005.
- Affected functionality: kisses, hugs, marriages, streaks.

#### Expected behavior
Same pair identity in every guild.
#### Observed behavior
`pair_key` is ordered and guild-free; all relevant tables use it as PK; increments are transactional with locks and UPSERT.
#### Evidence
`src/shared/snowflake.rs:12-15`; `src/persistence/relationships.rs:48-253,318-595`.
#### Failure scenario
Not applicable within the inspected surface.
#### Preconditions
Not applicable.
#### Impact
None; positive control.
#### Recommended direction
Preserve this design; add cross-guild consistency tests.
#### Migration considerations
None.
#### Validation required
TEST-001, TEST-002, TEST-004, TEST-006.
#### Remaining uncertainty
None within the inspected code.

### DATA-012 — Owner-only global social resets

- Severity: INFO.
- Evidence level: POTENTIAL.
- Affected entities: ENT-002, ENT-003.
- Affected queries: QRY-045-047.
- Related migration: not applicable.
- Related ADR: ADR-0005.
- Affected functionality: hidden test commands.

#### Expected behavior
Vigente desde el 2026-12-16 (ADR-0011): ningún usuario, incluido el propietario, puede ejecutar comandos globales destructivos en producción; no hay excepciones por confirmación, auditoría, rol o identidad. La decisión anterior que permitía al propietario ejecutarlos con confirmación y auditoría fue revocada. Esta sección conserva la observación original de WRUST-001 sobre el código.
#### Observed behavior
`test_setstreak`, `test_setkisses` and recovery resets are restricted to the configured bot owner and apply globally by `pair_key`. La observación es estática y no afirma que los comandos estén deshabilitados actualmente.
#### Evidence
`src/discord/commands/relationships.rs:395-466,605`; `src/persistence/relationships.rs:169-220`.
#### Failure scenario
An owner command overwrites a global streak; this matched the now-revoked decision, and the current requirement prohibits it in production regardless of authorization.
#### Preconditions
Owner invokes the command.
#### Impact
Global state change; no privilege escalation found en la inspección original. El requisito vigente exige contener estas rutas; la implementación pendiente corresponde a WRUST-004.
#### Recommended direction
La dirección original ("documentar como autorizados y añadir auditoría") quedó revocada. Dirección vigente: eliminar o deshabilitar estas rutas en producción, sin excepciones para el propietario; no diseñar confirmaciones ni tokens para habilitarlas. No se propone cambio de esquema.
#### Migration considerations
None.
#### Validation required
TEST-008.
#### Remaining uncertainty
Whether these commands should remain enabled in production.

### DATA-013 — Unused social table

- Severity: INFO.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-005.
- Affected queries: none located.
- Related migration: baseline lines 42-46, 68-69; unify array line 19.
- Related ADR: ADR-0005.
- Affected functionality: marriage recoveries.

#### Expected behavior
Not specified beyond global pair scope.
#### Observed behavior
Table is defined and migrated but no Rust read/write reference was located; `kiss_recoveries` is used instead.
#### Evidence
`migrations/20261115000000_westbot_baseline.sql:42-46`; search over `src/` returned no use.
#### Failure scenario
Not applicable.
#### Preconditions
Not applicable.
#### Impact
Possible unused artifact; not proof of obsolescence.
#### Recommended direction
Confirm historical purpose before any destructive action.
#### Migration considerations
None authorized.
#### Validation required
Physical inventory.
#### Remaining uncertainty
Whether external or historical processes used it.

### DATA-014 — Divergent date baselines

- Severity: MEDIUM.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-002, ENT-003, ENT-012.
- Affected queries: QRY-002/004/007/008, QRY-044/063.
- Related migration: not applicable.
- Related ADR: not applicable.
- Affected functionality: staff metrics and social streaks.

#### Expected behavior
No timezone policy was approved in this audit.
#### Observed behavior
Staff metrics use `Utc::now().date_naive()`; social streaks use a fixed UTC-5 `bogota_date()`.
#### Evidence
`src/persistence/staff.rs:1,121,252`; `src/persistence/relationships.rs:597-605`.
#### Failure scenario
A daily boundary produces different "today" values for metrics and streaks.
#### Preconditions
Operations near midnight UTC.
#### Impact
Inconsistent daily grouping; no policy violation asserted.
#### Recommended direction
Document an explicit timezone policy before changing behavior.
#### Migration considerations
None.
#### Validation required
TEST-013.
#### Remaining uncertainty
Desired timezone policy.

### DATA-015 — Spotify credentials stored in database

- Severity: MEDIUM.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-017.
- Affected queries: QRY-035-039.
- Related migration: baseline lines 132-139.
- Related ADR: not applicable (data-related security only).
- Affected functionality: Spotify integration.

#### Expected behavior
Credentials must not be exposed; no approved encryption requirement exists in this audit.
#### Observed behavior
Access and refresh tokens are stored in `public.spotify_tokens`; `Debug` output is redacted.
#### Evidence
`src/persistence/repositories.rs:291-335`.
#### Failure scenario
A database or backup compromise exposes tokens.
#### Preconditions
Unauthorized access to database artifacts.
#### Impact
Third-party credential exposure.
#### Recommended direction
Evaluate least-privilege, backup protection and rotation policy; no code change in this task.
#### Migration considerations
None.
#### Validation required
Security review outside this task.
#### Remaining uncertainty
Threat model and actual exposure.

### DATA-016 — Honeypot event updates verify guild ownership

- Severity: INFO.
- Evidence level: NO_ISSUE_IDENTIFIED.
- Affected entities: ENT-020.
- Affected queries: QRY-075-079.
- Related migration: honeypot/unify definitions.
- Related ADR: generic tenant isolation.
- Affected functionality: honeypot sanctions and reports.

#### Expected behavior
A guild can only act on its own events.
#### Observed behavior
Component and modal handlers load the event and call `event_matches_guild` before updates; event creation already includes `guild_id`.
#### Evidence
`src/discord/honeypot.rs:900-905,941-950,1044-1053,1263-1280`; `src/persistence/honeypot.rs:159-199`.
#### Failure scenario
Not applicable within the inspected paths.
#### Preconditions
Not applicable.
#### Impact
Positive control.
#### Recommended direction
Keep the check when adding new event update paths.
#### Migration considerations
None.
#### Validation required
TEST-015.
#### Remaining uncertainty
Paths outside the inspected component/modal handlers.

### DATA-017 — Duplicate configuration access paths

- Severity: LOW.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-011.
- Affected queries: QRY-022-025.
- Related migration: not applicable.
- Related ADR: not applicable.
- Affected functionality: staff config.

#### Expected behavior
Single canonical read/write path for a configuration key.
#### Observed behavior
`staff.rs::get_config_json/set_config_json` and `repositories.rs::StaffConfigRepository` both access the same table with different SQL and value handling.
#### Evidence
`src/persistence/staff.rs:582-600`; `src/persistence/repositories.rs:231-256`.
#### Failure scenario
Divergent parsing/validation behavior between paths.
#### Preconditions
Both APIs used for the same key.
#### Impact
Maintenance and consistency risk.
#### Recommended direction
Consolidate to one accessor when refactoring scope.
#### Migration considerations
None.
#### Validation required
Unit tests for config round-trip.
#### Remaining uncertainty
Which path is canonical.

### DATA-018 — Unvalidated u64 to i64 conversion

- Severity: INFO.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: all Snowflake-keyed tables.
- Affected queries: all calls binding Discord IDs.
- Related migration: baseline BIGINT columns.
- Related ADR: not applicable.
- Affected functionality: all Discord identifiers.

#### Expected behavior
No truncation or misinterpretation.
#### Observed behavior
`to_i64` casts without validation; reverse cast similarly unchecked.
#### Evidence
`src/shared/snowflake.rs:2-4`.
#### Failure scenario
None demonstrated: Discord snowflakes are currently below the i64 limit.
#### Preconditions
A value above i64::MAX.
#### Impact
None demonstrated.
#### Recommended direction
Add validation if external or synthetic IDs can exceed the domain.
#### Migration considerations
None.
#### Validation required
Boundary unit test.
#### Remaining uncertainty
Future identifier domain.

### DATA-019 — Inconsistent window comparison in command usage

- Severity: LOW.
- Evidence level: STATIC_CONFIRMED.
- Affected entities: ENT-008.
- Affected queries: QRY-031, QRY-032.
- Related migration: not applicable.
- Related ADR: not applicable.
- Affected functionality: channel command limits.

#### Expected behavior
Consistent window boundary semantics.
#### Observed behavior
`count_type_in_window` uses `used_at > $3`; `count_in_window` uses `used_at >= $3`.
#### Evidence
`src/persistence/repositories.rs:200-227`.
#### Failure scenario
A command exactly at the boundary is counted differently by the two helpers.
#### Preconditions
Timestamp equal to `since`.
#### Impact
Minor off-by-boundary behavior.
#### Recommended direction
Align boundary semantics deliberately.
#### Migration considerations
None.
#### Validation required
Unit test at boundary.
#### Remaining uncertainty
Intended inclusivity.

### DATA-020 — Staff indexes assume global access

- Severity: MEDIUM.
- Evidence level: POTENTIAL.
- Affected entities: ENT-009, ENT-012, ENT-013.
- Affected queries: QRY-006-008, QRY-011.
- Related migration: baseline lines 241-250.
- Related ADR: ADR-0006.
- Affected functionality: metrics and ranking queries.

#### Expected behavior
Guild-scoped lookups should be supportable efficiently after remediation.
#### Observed behavior
Existing indexes are `(user_id, date)` and `(user_id, created_at)`; no guild-aware index exists because the column is absent.
#### Evidence
`migrations/20261115000000_westbot_baseline.sql:241-250`.
#### Failure scenario
After adding guild scope, queries may lack a matching index; performance impact unknown.
#### Preconditions
Scope corrected and data volume significant.
#### Impact
Posible latencia futura, no medida. No se ha demostrado problema de rendimiento: no hay EXPLAIN, estadísticas ni benchmarks.
#### Recommended direction
Treat `(guild_id, user_id, date)` and `(guild_id, user_id, created_at)` as candidates pending EXPLAIN with representative data.
#### Migration considerations
Index creation on real data requires an authorized, measured change.
#### Validation required
EXPLAIN in an isolated environment.
#### Remaining uncertainty
Data volume and access patterns.

## 17. Future test matrix

All scenarios are **NOT_EXECUTED** and use synthetic IDs only.

| ID | Title | Requirement | Finding | Preconditions / action | Expected result | Type | Status |
|---|---|---|---|---|---|---|---|
| TEST-001 | Config independence | ADR-0006 | DATA-002 | Different configs in Guild A/B; set each | Each guild reads only its own | integration | NOT_EXECUTED |
| TEST-002 | Config change isolation | ADR-0006 | DATA-002/005 | Modify A | B unchanged | integration | NOT_EXECUTED |
| TEST-003 | Per-guild staff metrics | ADR-0006 | DATA-003/007 | User X active in both; record | 20h vs 10h as seeded | integration | NOT_EXECUTED |
| TEST-004 | Guild A metrics read | ADR-0006 | DATA-003 | Query A | Only A rows | integration | NOT_EXECUTED |
| TEST-005 | Guild B metrics read | ADR-0006 | DATA-003 | Query B | Only B rows | integration | NOT_EXECUTED |
| TEST-006 | Global pair identity | ADR-0005 | DATA-011 | Create pair from A, read from B, invert IDs | Same pair_key and totals | integration | NOT_EXECUTED |
| TEST-007 | Reset only Guild A | ADR-0006 | DATA-001 | Reset A | B unchanged | integration | NOT_EXECUTED |
| TEST-008 | Delete only Guild A | ADR-0006 | DATA-001/012 | Delete A rows | B untouched | integration | NOT_EXECUTED |
| TEST-009 | Independent rankings | ADR-0006 | DATA-003 | Rank A and B | No cross-guild names | integration | NOT_EXECUTED |
| TEST-010 | Independent aggregations | ADR-0006 | DATA-003 | Aggregate each guild | Matches local data | integration | NOT_EXECUTED |
| TEST-011 | Unauthorized admin rejected | ADR-0006 | DATA-002 | Admin of A acts on B | Rejected | integration | NOT_EXECUTED |
| TEST-012 | Uniqueness constraints | ADR-0006 | DATA-004 | Insert duplicate scoped rows | Constraint behavior as specified | integration | NOT_EXECUTED |
| TEST-013 | Concurrent increments | integrity | DATA-006/007/014 | Parallel writes | No lost counts | concurrency | NOT_EXECUTED |
| TEST-014 | No guild context | safety | DATA-002 | Invoke without guild | Rejected or explicitly global | integration | NOT_EXECUTED |
| TEST-015 | Periodic job scoping | ADR-0006 | DATA-008/016 | Job from A/B | Correct channel and guild check | integration | NOT_EXECUTED |
| TEST-016 | Restart recovery | durability | DATA-008 | Restart mid-flow | Per decided durability | recovery | NOT_EXECUTED |
| TEST-017 | Migration empty DB | migration | DATA-009 | Empty DB rehearsal | Expected schema | migration | NOT_EXECUTED |
| TEST-018 | Legacy + public coexistence | migration | DATA-009 | Synthetic divergent rows | Conflicts reported, no silent loss | migration | NOT_EXECUTED |
| TEST-019 | Unknown staff provenance | migration | DATA-004 | Rows without origin | Quarantined, not assigned | migration | NOT_EXECUTED |
| TEST-020 | Intersection columns | migration | DATA-009 | Different column sets | Lossless or explicitly rejected | migration | NOT_EXECUTED |
| TEST-021 | Regular user cannot run a global destructive command | ADR-0011 | DATA-012 | Normal user invokes command | Rejected | security | NOT_EXECUTED |
| TEST-022 | Guild admin cannot run a global destructive command | ADR-0011 | DATA-012 | Admin of Guild A invokes command | Rejected | security | NOT_EXECUTED |
| TEST-023 | Project owner cannot run a global destructive command | ADR-0011 | DATA-012 | Bot owner invokes command | Rejected, no bypass | security | NOT_EXECUTED |
| TEST-024 | Hidden commands cannot bypass the prohibition | ADR-0011 | DATA-012 | Invoke hidden test commands | Rejected in production | security | NOT_EXECUTED |
| TEST-025 | Alternative execution routes respect the prohibition | ADR-0011 | DATA-012 | Components/events/jobs route | Rejected | security | NOT_EXECUTED |
| TEST-026 | Rejected operation does not modify data | ADR-0011 | DATA-012 | Capture state before/after rejection | No global social rows changed | security | NOT_EXECUTED |
| TEST-027 | Ordinary social features remain functional | ADR-0005 | DATA-011 | Divorce, unblock, individual edits | Expected behavior preserved | integration | NOT_EXECUTED |
| TEST-028 | Authorized staff operations remain guild-scoped | OWN-007/ADR-0006 | DATA-001/002 | Admin modifies own guild only | Guild B unaffected | integration | NOT_EXECUTED |

## 18. Remediation plan

| ID | Title | Findings | Priority | Difficulty | Risk | Dependencies | Migration/backup | Acceptance | Tool |
|---|---|---|---|---|---|---|---|---|---|
| REM-001 | Protect existing data and freeze destructive staff resets | DATA-001/004 | P0 | L2 | high | owner approval | backup before any change | `clear_stats` scoped or disabled; backup verified | OpenCode L2 |
| REM-002 | Authorized physical schema and provenance inventory | DATA-004/009/013 | P0 | L3 | high | production authorization | read-only; no mutation | per-row provenance classes documented | OpenCode L3 / Codex if ambiguity |
| REM-003 | Decide ownership of unconfirmed semantics | DATA-007/008/010/012 | P0 | L2 | medium | owner decisions | none | written decisions recorded | OpenCode L2 |
| REM-004 | Baseline compilation and isolated test environment | all | P1 | L2 | low | environment | isolated DB only | commands from TESTING.md executed and recorded | OpenCode L2 |
| REM-005 | Design guild-scoped staff schema and migration | DATA-001-004/020 | P1 | L4 | critical | REM-002/003 | new migration, backup, restore rehearsal | isolated rehearsal passes; no invented guild_id | Codex L4 |
| REM-006 | Implement guild-scoped staff queries and authorization | DATA-001-003/005 | P1 | L3 | high | REM-005 | coordinated deployment | TEST-001-005,007-011 pass | OpenCode L3 |
| REM-007 | Reconcile legacy rows into public | DATA-009/013 | P1 | L4 | critical | REM-002/005 | isolated rehearsal, verified restore | conflicts documented; no silent omission | Codex L4 |
| REM-008 | Preserve global social identity; contain destructive test commands | DATA-011/012 | P1 | L2 | medium | ADR-0011, REM-003 | none | TEST-006 and TEST-021-027 pass; no confirmation mechanisms added | OpenCode L2 |
| REM-009 | Bound and scope in-memory state | DATA-007/008 | P2 | L3 | medium | REM-003 | possible durable tables later | TTL/bounds and guild scoping verified | OpenCode L3 |
| REM-010 | Measure indexes and query plans | DATA-020 | P3 | L3 | low | REM-004/006 | measured change only | EXPLAIN evidence before index changes | OpenCode L3 |
| REM-011 | WRUST-004 — Critical Operations Containment | DATA-001/012, ADR-0011 | P0 | L3 | high | REM-001/003 | no migration authorized by this item | unsafe staff resets contained; global destructive routes rejected for all users including owner; ordinary social features operational; TEST-021-028 pass | OpenCode L3; Codex L4 if hidden routes remain |

Ordering follows the requested remediation priority. High-risk items (REM-005, REM-007) require explicit owner authorization and specialized review. REM-008/REM-011 no longer include confirmation tokens, one-use confirmations, owner-only exceptions or reactivation after audit logging. General administrative audit logging remains an independent requirement only when justified.

## 19. Owner decisions — status after WRUST-002

Todas las decisiones abiertas por esta auditoría fueron confirmadas por el propietario el 2026-12-16. No se solicitan nuevamente.

- OWN-001 — RESUELTA: AFK independiente por servidor, identidad `guild_id + user_id`. ADR-0007. Afecta a REM-009.
- OWN-002A — RESUELTA: recordatorios persistentes con reintentos limitados y estados diferenciados. ADR-0008. Afecta a REM-009.
- OWN-002B — RESUELTA: borradores con persistencia temporal y expiración. ADR-0008. Afecta a REM-009.
- OWN-003 — RESUELTA: bloqueos sociales globales y direccionales. ADR-0009. Afecta a REM-008 y a la futura migración de bloqueos.
- OWN-004 — RESUELTA: preservar y aislar registros históricos sin procedencia; no asignar `guild_id` arbitrarios. ADR-0010. Afecta a REM-002/005/007.
- OWN-005 — RESUELTA POR REVOCACIÓN: prohibición total de comandos globales destructivos en producción, sin excepciones para el propietario. ADR-0011. Afecta a REM-008 y REM-011.
- OWN-006 — RESUELTA: UTC interno, zona configurable por servidor para staff, UTC para rachas sociales. ADR-0012. Afecta a REM-003.
- OWN-007 — CONFIRMADA: los administradores configuran staff solo en su propio servidor, sin bypass global implícito. ADR-0011.

No se reabren las decisiones aprobadas en ADR-0001 a ADR-0006.

## 20. Recommended escalation to Codex

CONDITIONAL. Escalate REM-005 and REM-007 only: they involve changing identity and constraints and reconciling historical rows where an incorrect choice can destroy data. Codex should minimally inspect `src/persistence/staff.rs`, `migrations/20261216000000_unify_public.sql`, `src/persistence/repositories.rs` and the call sites in `src/discord/commands/staff.rs` / `src/discord/events.rs`, and answer: how to add guild scope without inventing provenance, and how to detect rather than silently ignore divergent rows. No other finding requires Codex; OpenCode L1-L3 is sufficient. Codex was not executed.

## 21. Audit coverage

Inspected: 4 persistence modules, 3 migrations, `pool.rs`, `app.rs`, `reminders.rs`, `snowflake.rs`, targeted command/event/component flows, 2 inventories, 6 ADRs, prior audit. Search patterns and counts are recorded in the companion inventories. Not inspected in depth: full body of unrelated large command modules, external library internals, CI files, `.env` values, `docs.zip`, compressed/generated files. Coverage is partial but covers every prioritized tenant-isolation and migration question. No superficie was silently omitted.

## 22. Validation performed

Existence and non-emptiness of the three reports; consistency of entity/query totals with the inventories; uniqueness and cross-reference of ENT/QRY/MEM/DATA/TEST/REM identifiers; verification of cited paths and line ranges by direct read; confirmation that ADR-0005/0006 were applied as written; confirmation that no social relation was treated as defective merely for being global; `git status --short`, `git diff --stat`, `git diff --check`; explicit review of newly created untracked files.

## 23. Validation not performed

Compilation, clippy, formatting, unit/integration tests, SQL execution, EXPLAIN, database inspection, production access, network requests, migration execution, deployment, and any runtime reproduction of the findings.

## 24. Limitations

Static evidence only. Physical schemas, row counts, divergence, executed migrations, backups and resource usage are unknown. Line references correspond to a working tree with uncommitted changes. Severity reflects impact and activation conditions, not certainty. No new production-readiness score was produced.

## 25. Recommended next task

WRUST-003 — Compilation & Testing Baseline, según el plan canónico `reports/WRUST_REMEDIATION_PLAN.md`. WRUST-002 registró las decisiones y el plan; no los implementó.

## 26. Post-audit review (WRUST-002, 2026-12-16)

Revisión documental posterior realizada sin repetir la auditoría estática y sin acceso a código adicional distinto de lecturas dirigidas. Se conservan las fichas originales de DATA-001 a DATA-020; las precisiones siguientes se añaden como revisión, no como reescritura silenciosa.

- Corrección de conteos: 20 hallazgos — CRITICAL 1, HIGH 4, MEDIUM 8, LOW 2, INFO 5, recalculados desde las fichas. El resumen original indicaba MEDIUM 9 e INFO 5/4 de forma inconsistente; se conserva el total de 20 hallazgos.
- Corrección de totales: 79 consultas únicas (no 81), según el inventario canónico.
- DATA-001: se precisa que el esquema no etiqueta filas por servidor; el riesgo es la eliminación global por `user_id` de información acumulada desde varios servidores.
- DATA-004: ausencia de `guild_id` no equivale a imposibilidad definitiva de recuperar procedencia; no se asignan servidores arbitrariamente.
- DATA-007: se distingue el comportamiento observado (global por usuario) del requisito aprobado después de la auditoría (AFK por servidor, ADR-0007), aún no implementado.
- DATA-008: los borradores no se clasifican como `CACHE` porque no son reconstruibles desde una fuente de verdad; se distinguen pérdida tras reinicio, falta de coordinación, riesgo de duplicación condicionado y reintentos sin límite. Requisito aprobado en ADR-0008, no implementado.
- DATA-020: las propuestas de índices siguen siendo candidatas pendientes de EXPLAIN; no se afirma un problema de rendimiento demostrado.
- Se registran las ocho decisiones funcionales aprobadas (OWN-001, 002A, 002B, 003, 004, 005, 006, 007) con sus ADRs. Los requisitos aparecidos después de la auditoría se identifican como posteriores y pendientes de implementación.
- TEST-001 a TEST-028 y REM-001 a REM-011 se conservan íntegramente; todas las pruebas siguen en NOT_EXECUTED.
- El informe principal mantiene WRUST-001 en REVIEW; su aceptación formal sigue pendiente del propietario.
