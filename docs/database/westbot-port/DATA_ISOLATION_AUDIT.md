# Auditoría de aislamiento y datos compartidos — Fase 4.3

> **AVISO DE ALCANCE — NO ES PLAN DE MIGRACIÓN APROBADO.** Este documento audita conjuntamente Bot1/WestBot y Bot2/Cheese Studio y recomienda separar schemas; la tarea actual migra exclusivamente WestBot. Sus propuestas de mover tablas, crear `bot1/shared/bot2` y cambiar permisos/search_path quedan suspendidas para esta migración. Aplicar `docs/migration/MIGRATION_MASTER_PLAN.md` y conservar el schema actual hasta comparar un dump real en entorno aislado y recibir aprobación explícita.

**Fecha:** 2026-11-08  
**Alcance:** WestBot (Bot1) y Cheese Studio (Bot2). Excluye funcionalidades exclusivas de Cheese Studio salvo las que comparten infraestructura real con WestBot.  
**Restricciones aplicadas:** sin modificaciones de código, sin migraciones, sin escrituras en PostgreSQL, sin lecturas de datos reales.

## 1. Resumen ejecutivo

Ambos bots comparten hoy un único pool PostgreSQL (`utils.db`) contra el schema `public`. La migración a Rust debe garantizar que Bot1 y Bot2 sean funcionalmente independientes, salvo por los sistemas de **interacciones sociales** y **matrimonios**, que deben seguir compartiendo datos.

El análisis identifica:

- **Tablas compartidas obligatorias:** 6 tablas pertenecientes a matrimonios e interacciones (`marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats`, `interaction_blocks`).
- **Tablas exclusivas de Bot1 (WestBot):** 11 tablas de configuración de canal, métricas de staff, tracking de Dyno, reportes y Spotify.
- **Tablas exclusivas de Bot2 (Cheese Studio):** 8 tablas de bienvenida, tickets, sugerencias y moderación avanzada (casos, apelaciones, pre-bans).
- **Tablas sin referencias en código actual:** 8 tablas de apuestas/fútbol (`bet_*`, `football_*`).
- **Riesgo principal:** las tablas compartidas no tienen columna de `bot_id` ni `guild_id` en su clave primaria (por diseño de pareja); las exclusivas tampoco tienen `bot_id`, por lo que un mismo `user_id`/`guild_id` podría colisionar si se ejecutaran ambos bots con el mismo pool sin separación de schema.

La estrategia recomendada es usar **schemas PostgreSQL separados** (`bot1`, `bot2`, `shared`) dentro de la misma instancia, manteniendo las tablas compartidas en `shared` y moviendo las exclusivas a su schema correspondiente.

## 2. Metodología y evidencia

Se inspeccionaron:

- `docs/database/westbot_schema.sql` (dump schema-only, PostgreSQL 17.10 / pg_dump 18.6).
- Los módulos Python de persistencia en `utils/*_store.py`.
- Los cogs de Bot1 (`cogs/`) y Bot2 (`cogs_bot2/`) para confirmar qué store importa cada bot.
- `utils/db.py` para confirmar que ambos bots usan el mismo pool y `DATABASE_URL`.

No se ejecutaron consultas en PostgreSQL. No se leyeron filas reales. Las relaciones lógicas se derivaron de imports, nombres de tabla en SQL y claves primarias del dump.

## 3. Inventario y clasificación de tablas

### 3.1 Tablas compartidas (interacciones + matrimonios)

| Tabla | Schema dump | Clave primaria | Módulos Python | Cogs consumidores | Clasificación |
|---|---|---|---|---|---|
| `marriage_state` | `pair_key TEXT` | `pair_key` | `utils/marriage_store.py` | `cogs/casamiento.py`, `cogs_bot2/casamiento.py`, `cogs/social.py`, `cogs_bot2/social.py` | **Compartida — matrimonios** |
| `marriage_recoveries` | `pair_key TEXT, recovery_month TEXT, uses_used INT` | `pair_key` | `utils/marriage_store.py` | `cogs/casamiento.py`, `cogs_bot2/casamiento.py` | **Compartida — matrimonios** |
| `kiss_stats` | `pair_key TEXT, sender_id BIGINT, target_id BIGINT, total_kisses INT, current_streak INT, last_kiss_date DATE, last_channel_id BIGINT` | `pair_key` | `utils/kiss_store.py` | `cogs/interacciones.py`, `cogs_bot2/interacciones.py`, `cogs/casamiento.py`, `cogs_bot2/casamiento.py`, `cogs/social.py`, `cogs_bot2/social.py` | **Compartida — interacciones** |
| `kiss_recoveries` | `pair_key TEXT, recovery_month TEXT, uses_used INT` | `pair_key` | `utils/kiss_store.py` | `cogs/interacciones.py`, `cogs_bot2/interacciones.py`, `cogs/casamiento.py`, `cogs_bot2/casamiento.py` | **Compartida — interacciones** |
| `hug_stats` | `pair_key TEXT, sender_id BIGINT, target_id BIGINT, total_hugs INT` | `pair_key` | `utils/hug_store.py` | `cogs/interacciones.py`, `cogs_bot2/interacciones.py`, `cogs/social.py`, `cogs_bot2/social.py` | **Compartida — interacciones** |
| `interaction_blocks` | `guild_id BIGINT, owner_user_id BIGINT, blocked_user_id BIGINT, created_at TIMESTAMP` | `(guild_id, owner_user_id, blocked_user_id)` | `utils/interaction_block_store.py` | `cogs/interacciones.py`, `cogs_bot2/interacciones.py`, `cogs/casamiento.py`, `cogs_bot2/casamiento.py` | **Compartida — interacciones** |

**Evidencia de compartición:** ambos bots importan y construyen instancias de los mismos stores (`MarriageStore`, `KissStore`, `HugStore`, `InteractionBlockStore`) que apuntan a tablas sin prefijo de bot. La `pair_key` se calcula como `{min_id}_{max_id}`, por lo que es global a la base de datos.

### 3.2 Tablas exclusivas de Bot1 (WestBot)

| Tabla | Schema dump | Clave primaria | Módulo Python | Cog / Función | Notas |
|---|---|---|---|---|---|
| `channel_configs` | `channel_id BIGINT` | `channel_id` | `cogs/channel_config.py` (inline) | `cogs/channel_config.py` | Configuración por canal de comandos de interacción/diversión. |
| `command_usage` | `id SERIAL, channel_id BIGINT, command_type TEXT, command_name TEXT, user_id BIGINT, used_at TIMESTAMP` | `id` | `cogs/channel_config.py` (inline) | `cogs/channel_config.py` | Conteo de uso para límites por canal. |
| `staff_metrics` | `id SERIAL, user_id BIGINT, date DATE, múltiples contadores` | `id` | `utils/staff_metrics.py` | `cogs/staff.py`, `cogs/eventos.py`, `cogs/ayuda.py` | Métricas diarias de staff. Índice `(user_id, date)`. |
| `dyno_commands` | `id SERIAL, user_id BIGINT, username TEXT, command TEXT, command_type TEXT, channel_id BIGINT, ...` | `id` | `utils/staff_metrics.py` | `cogs/staff.py`, `cogs/eventos.py` | Tracking de comandos Dyno (`?`). |
| `tickets` | `id SERIAL, ticket_id BIGINT UNIQUE, channel_id BIGINT, creator_id BIGINT, first_responder_id BIGINT, participants TEXT, ...` | `id`, UNIQUE `ticket_id` | `utils/staff_metrics.py` | `cogs/staff.py`, `cogs/eventos.py` | Tracking de actividad de tickets para métricas de staff. **No es el sistema de paneles de Bot2.** |
| `staff_reports` | `id SERIAL, user_id BIGINT, command_id INTEGER, report_type TEXT, ...` | `id` | `utils/staff_metrics.py` | `cogs/staff.py` | Reportes sobre comandos Dyno. |
| `report_logs` | `id SERIAL, report_id INTEGER, staff_id BIGINT, action_type TEXT, ...` | `id` | `utils/staff_metrics.py` | `cogs/staff.py` (borrado en `clear_stats`) | Logs de acciones sobre reportes. |
| `ticket_activity_logs` | `id SERIAL, ticket_id INTEGER, staff_id BIGINT, activity_type TEXT, ...` | `id` | `utils/staff_metrics.py` | `cogs/staff.py` (`log_ticket_activity`) | Logs de actividad de tickets. |
| `staff_config` | `key TEXT, value TEXT, updated_at TIMESTAMP` | `key` | `utils/staff_metrics.py` | `cogs/staff.py`, `cogs/moderacion.py`, `cogs/eventos.py`, `cogs/ayuda.py` | Configuración global del sistema de staff. |
| `spotify_tokens` | `user_id BIGINT, access_token TEXT, refresh_token TEXT, scope TEXT, expires_at BIGINT` | `user_id` | `utils/spotify_store.py` | `cogs/spotify.py` | Credenciales OAuth de Spotify. |
| `spotify_oauth_state` | `state TEXT, user_id BIGINT, expires_at BIGINT` | `state` | `utils/spotify_store.py` | `cogs/spotify.py` | Nonces temporales de OAuth. |
| `spotify_whitelist` | `user_id BIGINT, added_at TIMESTAMP` | `user_id` | `utils/spotify_store.py` | `cogs/spotify.py` | Whitelist beta de Spotify. |

**Evidencia de exclusividad Bot1:** solo los cogs de `cogs/` importan estos stores/configuraciones. Bot2 no carga `cogs/spotify.py`, `cogs/channel_config.py` ni `cogs/staff.py`.

### 3.3 Tablas exclusivas de Bot2 (Cheese Studio)

| Tabla | Schema dump | Clave primaria | Módulo Python | Cog / Función | Notas |
|---|---|---|---|---|---|
| `welcome_config` | `guild_id BIGINT, message TEXT, background_url TEXT, enabled BOOLEAN, channel_id BIGINT, background_data TEXT` | `guild_id` | `cogs_bot2/bienvenida.py` (inline) | `cogs_bot2/bienvenida.py` | Configuración de bienvenida con imagen. |
| `ticket_panels` | `id TEXT, guild_id BIGINT, name TEXT, category_id BIGINT, ...` | `id` | `utils/ticket_store.py` | `cogs_bot2/tickets.py` | Paneles de tickets de Bot2. |
| `ticket_config` | `guild_id BIGINT, log_channel_id BIGINT` | `guild_id` | `utils/ticket_store.py` | `cogs_bot2/tickets.py` | Canal de logs de transcripts. |
| `ticket_panel_config` | `guild_id BIGINT, panel_id TEXT, category_id BIGINT, role_ids TEXT, channel_name TEXT` | `(guild_id, panel_id)` | `utils/ticket_store.py` | `cogs_bot2/tickets.py` | Configuración por panel. |
| `suggestion_config` | `guild_id BIGINT, channel_id BIGINT` | `guild_id` | `utils/suggestion_store.py` | `cogs_bot2/sugerencias.py` | Canal de sugerencias. |
| `guild_config` | `guild_id BIGINT, log_channel_id BIGINT, mod_role_id BIGINT, mod_role_ids JSON, dm_notify BOOLEAN, auto_delete BOOLEAN, appeal_channel_id BIGINT, banned_role_id BIGINT, ...` | `guild_id` | `utils/modlog_store.py` | `cogs_bot2/moderacion.py` | Configuración de moderación avanzada. |
| `cases` | `id SERIAL, guild_id BIGINT, case_type TEXT, user_id BIGINT, moderator_id BIGINT, reason TEXT, extra JSON, is_active BOOLEAN` | `id` | `utils/modlog_store.py` | `cogs_bot2/moderacion.py` | Casos de moderación (warns, etc.). |
| `appeals` | `id SERIAL, guild_id BIGINT, case_id INTEGER, user_id BIGINT, reason TEXT, status TEXT, reviewed_by BIGINT, review_reason TEXT` | `id` | `utils/modlog_store.py` | `cogs_bot2/moderacion.py` | Apelaciones de casos. |
| `prebans` | `user_id BIGINT, guild_id BIGINT, case_id INTEGER, reason TEXT, moderator_id BIGINT, has_appealed BOOLEAN, expires_at TIMESTAMP` | `user_id` | `utils/modlog_store.py`, `utils/preban_system.py` | `cogs_bot2/moderacion.py` | Pre-bans temporales. |

**Evidencia de exclusividad Bot2:** solo los cogs de `cogs_bot2/` importan `TicketStore`, `SuggestionStore` y `ModLogStore`. Bot1 no carga `cogs_bot2/*`.

### 3.4 Tablas sin referencias en el código Python actual

| Tabla | Schema dump | Observación |
|---|---|---|
| `bet_coupon_claims` | `id BIGINT, code TEXT, guild_id BIGINT, user_id BIGINT, amount BIGINT, claimed_at TIMESTAMP` | Sin referencias en `cogs/` ni `cogs_bot2/`. |
| `bet_coupons` | `code TEXT PRIMARY KEY, amount BIGINT, max_uses INT, uses INT, expires_at TIMESTAMP, created_by BIGINT` | Sin referencias. |
| `bet_role_bonus_claims` | `guild_id BIGINT, user_id BIGINT, role_id BIGINT, last_claimed_at TIMESTAMP` | Sin referencias. |
| `bet_role_bonuses` | `guild_id BIGINT, role_id BIGINT, role_name TEXT, amount BIGINT, frequency TEXT` | Sin referencias. |
| `bet_wallets` | `guild_id BIGINT, user_id BIGINT, balance BIGINT, ...` | Sin referencias. |
| `bet_weekly_resets` | `guild_id BIGINT, last_reset_at TIMESTAMP` | Sin referencias. |
| `football_bets` | `id BIGINT, guild_id BIGINT, user_id BIGINT, fixture_id BIGINT, ...` | Sin referencias. |
| `football_fixtures_scraped` | `fixture_id BIGINT, league_key TEXT, ...` | Sin referencias. |

**Decisión pendiente:** determinar si estas tablas pertenecen a una versión anterior, a un tercer bot o a Cheese Studio funcionalidades fuera de alcance. No deben incorporarse a WestBot Rust sin evidencia de pertenencia.

## 4. Identificación de usuarios, servidores y registros

| Tabla | Identificador de usuario | Identificador de servidor | Identificador de registro | Observación |
|---|---|---|---|---|
| `marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats` | `sender_id` / `target_id` (BIGINT) | Ninguno; la pareja es global mediante `pair_key` | `pair_key TEXT` | No todas las tablas de interacción tienen `guild_id`. La clave de pareja ordena IDs. |
| `interaction_blocks` | `owner_user_id` / `blocked_user_id` | `guild_id BIGINT` (parte de PK) | PK compuesta `(guild_id, owner_user_id, blocked_user_id)` | Sí tiene `guild_id`. |
| `channel_configs`, `command_usage` | `user_id` | `channel_id` (no `guild_id`) | `channel_id` / `id SERIAL` | No usan `guild_id`; la configuración es por canal. |
| `staff_metrics` | `user_id BIGINT` | Ninguno explícito | `id SERIAL` | Métricas diarias globales por usuario. |
| `dyno_commands` | `user_id BIGINT` | `channel_id BIGINT` | `id SERIAL` | No tiene `guild_id` directo. |
| `tickets` (staff) | `creator_id`, `first_responder_id` | Implícito por `channel_id` | `id SERIAL`, `ticket_id BIGINT UNIQUE` | No tiene `guild_id`. |
| `staff_reports` | `user_id BIGINT` | Ninguno | `id SERIAL` | `command_id` referencia `dyno_commands.id` lógicamente, sin FK. |
| `spotify_tokens`, `spotify_whitelist` | `user_id BIGINT` | Ninguno | `user_id` | Global por usuario. |
| `spotify_oauth_state` | `user_id BIGINT` | Ninguno | `state TEXT` | Nonce temporal. |
| `welcome_config` | Ninguno | `guild_id BIGINT` | `guild_id` | Configuración por servidor. |
| `ticket_panels`, `ticket_config`, `ticket_panel_config`, `suggestion_config`, `guild_config`, `cases`, `appeals`, `prebans` | Varios | `guild_id BIGINT` | `id SERIAL` / `guild_id` / compuestas | Bot2 sí usa `guild_id` en casi todas sus tablas. |

**Conclusión clave:** no se puede asumir que todas las tablas tienen `guild_id`. Bot1 tiene tablas globales por usuario (`staff_metrics`, `spotify_*`) y por canal (`channel_configs`, `command_usage`). Esto descarta un aislamiento simple por `guild_id`.

## 5. Problemas de aislamiento detectados

### 5.1 Conflicto de claves primarias globales

- Las tablas compartidas usan `pair_key` como PK global. Si en el futuro se decidiera separar datos por bot, la misma pareja de usuarios tendría claves duplicadas. La estrategia correcta es mantenerlas compartidas, no duplicarlas.
- `spotify_tokens.user_id` y `spotify_whitelist.user_id` son PK globales. Como Spotify es exclusivo de Bot1, no hay conflicto con Bot2, pero sí requiere que Bot2 no escriba en estas tablas.
- `staff_config.key` es una PK de texto global. Si Bot2 migrara a un sistema de configuración similar con las mismas claves, colisionaría.

### 5.2 Ausencia de `bot_id` o namespace

Ninguna tabla tiene una columna que identifique a qué bot pertenece el registro. El aislamiento no puede hacerse a nivel de fila sin agregar columnas, lo que rompería la semántica de las tablas compartidas y requeriría cambios en todas las consultas.

### 5.3 Mismo pool, mismo schema `public`

`utils.db.get_pool()` crea un `ThreadedConnectionPool` sobre `DATABASE_URL` con `search_path` implícito (`public`). Ambos bots inician sus stores en el mismo schema, por lo que:

- `CREATE TABLE IF NOT EXISTS` en ambos bots ve las mismas tablas.
- Un bug o cambio futuro en Bot2 podría escribir en tablas de Bot1 si comparten nombres.
- No hay garantía de aislamiento de permisos ni de namespace.

### 5.4 Tablas con nombres genéricos y riesgo de colisión

- `guild_config` es usada por Bot2. Si Bot1 alguna vez necesitara una tabla con el mismo nombre, colisionaría.
- `tickets` es usada por Bot1 para tracking de métricas; Bot2 tiene `ticket_panels`/`ticket_config`/`ticket_panel_config`. El nombre similar es confuso pero no colisiona directamente.

### 5.5 Concurrencia en tablas compartidas

`interaction_blocks` y las tablas de pareja pueden recibir escrituras concurrentes de Bot1 y Bot2. Aunque las operaciones actuales son UPSERT/DELETE con PK, no hay FK ni constraints que impidan estados inconsistentes si la lógica de negocio diverge. Por ejemplo:

- Bot1 y Bot2 podrían calcular `pair_key` de forma diferente en una futura versión.
- El desbloqueo matrimonial depende de `kiss_stats.current_streak`; si un bot actualiza besos y el otro no, el estado de desbloqueo podría divergir.

## 6. Estrategia recomendada de aislamiento

### 6.1 Opción preferida: schemas PostgreSQL separados

Crear tres schemas dentro de la misma instancia PostgreSQL:

- `bot1`: tablas exclusivas de WestBot (`channel_configs`, `command_usage`, `staff_metrics`, `dyno_commands`, `tickets`, `staff_reports`, `report_logs`, `ticket_activity_logs`, `staff_config`, `spotify_tokens`, `spotify_oauth_state`, `spotify_whitelist`).
- `bot2`: tablas exclusivas de Cheese Studio (`welcome_config`, `ticket_panels`, `ticket_config`, `ticket_panel_config`, `suggestion_config`, `guild_config`, `cases`, `appeals`, `prebans`).
- `shared`: tablas compartidas (`marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats`, `interaction_blocks`).

#### Implementación con SQLx

1. **Migraciones versionadas por schema:**
   - Baseline de tablas existentes: crear sentencias `CREATE TABLE` en schemas correspondientes (tras diff con schema real).
   - No usar `public` para datos de bots; reservar `public` para extensiones y objetos de Heroku.

2. **Configuración de conexión:**
   - Usar una sola `DATABASE_URL` con el mismo usuario, pero calificar tablas explícitamente (`bot1.staff_metrics`, `shared.marriage_state`).
   - Alternativa: configurar `search_path` por conexión con `SET search_path TO bot1, shared, public`. SQLx permite hacerlo en el pool o en cada consulta.

3. **Modelos y repositorios Rust:**
   - Repositorios de Bot1 usan schema `bot1`.
   - Repositorios de Bot2 usan schema `bot2`.
   - Repositorios compartidos (`InteractionRepository`, `MarriageRepository`) usan schema `shared`.
   - Nunca se mezclan queries de `bot1` y `bot2` en el mismo repositorio.

4. **Permisos:**
   - El rol de aplicación debe tener `USAGE` y `SELECT/INSERT/UPDATE/DELETE` solo sobre los schemas que le correspondan.
   - Bot1 no necesita permisos sobre `bot2`.
   - Bot2 no necesita permisos sobre `bot1` ni sobre `spotify_*`.
   - Ambos necesitan permisos sobre `shared`.

### 6.2 Alternativa descartada: columna `bot_id`

Agregar `bot_id` a todas las tablas es inviable porque:

- Rompe la semántica de las tablas compartidas (matrimonios e interacciones deben ser globales).
- Requiere modificar todas las PK y queries de tablas exclusivas.
- Aumenta la complejidad sin ventaja sobre schemas separados.

### 6.3 Alternativa descartada: bases de datos separadas

Usar dos bases de datos separadas para Bot1 y Bot2 es posible, pero:

- Complica el cross-database access para las tablas compartidas (`marriage_state`, `kiss_stats`, etc.).
- Requiere `postgres_fdw` o lógica de aplicación para compartir, lo que introduce latencia y complejidad operativa.
- El requisito dice "misma instancia PostgreSQL", no "misma base de datos"; schemas es la solución más limpia dentro de una instancia.

## 7. Tablas cuya clasificación sigue siendo incierta

| Tabla | Incertidumbre | Acción requerida |
|---|---|---|
| `tickets` | El dump la lista como tabla común; `staff_metrics.py` la usa para tracking de métricas de Bot1. No hay evidencia de que Bot2 la use, pero el nombre genérico requiere confirmación. | Verificar conteos y columnas en el schema real; confirmar que Bot2 no escribe en ella. |
| `bet_*` y `football_*` | No tienen referencias en el código Python actual. | Decidir si son legacy, de Cheese Studio funcionalidades futuras o de otro sistema. No migrar a WestBot Rust sin evidencia. |
| `command_usage` | Usada solo por `cogs/channel_config.py` de Bot1. | Confirmar que Bot2 no implementará límites por canal con el mismo nombre de tabla. |
| `staff_config` | Claves de texto global. Bot2 no la usa hoy. | Confirmar que Bot2 no usará claves con el mismo nombre en el futuro. Si es así, usar `bot2.staff_config`. |

## 8. Riesgos y decisiones que requieren confirmación

1. **Confirmación de schema real:** `westbot_schema.sql` es un dump declarado, no un snapshot operativo. Antes de crear migraciones SQLx se debe obtener un `pg_dump --schema-only` de la base de producción y comparar con este análisis.

2. **Permisos de Heroku/RDS:** el dump contiene objetos internos de Heroku (`_heroku`, event triggers). La migración a schemas personalizados debe validarse contra el proveedor para asegurar que no se rompen permisos ni triggers.

3. **Migración de datos históricos:** mover tablas de `public` a `bot1`/`bot2`/`shared` requiere un plan de migración con:
   - Backup completo y restore aislado.
   - Secuencia de `CREATE SCHEMA` + `CREATE TABLE ... (LIKE ... INCLUDING ALL)` o `ALTER TABLE SET SCHEMA`.
   - Renombrado de constraints e índices si colisionan.
   - Validación de conteos y checksums por tabla.

4. **Doble ejecución durante transición:** durante el cutover no debe haber Python y Rust ejecutándose simultáneamente con el mismo token. Para las tablas compartidas, si ambos procesos (Python legacy y Rust nuevo) estuvieran activos, se produciría doble escritura. Ver `docs/migration/DATA_MIGRATION_PLAN.md`.

5. **Spotify:** `spotify_tokens` contiene credenciales. Si Bot2 alguna vez requiere Spotify, debe decidirse si comparte tokens o tiene su propia tabla en `bot2`.

6. **Cheese Studio fuera de alcance:** según `AGENTS.md`, Cheese Studio es fuera de alcance para la migración Rust de WestBot. Sin embargo, este análisis documenta sus tablas exclusivas para evitar colisiones. No se propone migrar `bot2`.

## 9. Checklist para la siguiente fase

- [ ] Obtener dump real de producción y comparar con `westbot_schema.sql`.
- [ ] Confirmar que `bet_*` y `football_*` no son necesarias para WestBot.
- [ ] Validar que Bot2 no tiene referencias ocultas a tablas de Bot1 (por ejemplo, a través de `config.config` o imports dinámicos).
- [ ] Decidir nombres de schemas (`bot1`, `bot2`, `shared` vs. `westbot`, `cheese`, `shared`).
- [ ] Diseñar migraciones SQLx que creen schemas, tablas y permisos sin tocar datos reales hasta el cutover aprobado.
- [ ] Probar aislamiento en PostgreSQL aislado con tokens de prueba separados.

---

**Resumen para aprobación:** se recomienda adoptar **tres schemas PostgreSQL** (`bot1`, `bot2`, `shared`) dentro de la misma instancia. Las 6 tablas de interacciones/matrimonios permanecen en `shared`; las 11 tablas de WestBot migran a `bot1`; las 9 tablas de Cheese Studio permanecen en `bot2` (fuera de alcance de migración Rust). No se propone modificar código ni crear migraciones en esta fase. Se requiere aprobación antes de continuar con el diseño de migraciones.
