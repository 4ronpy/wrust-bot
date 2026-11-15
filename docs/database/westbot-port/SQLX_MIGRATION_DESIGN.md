# Diseño de migraciones SQLx y separación de schemas — Fase 4.4 (corregido)

> **AVISO DE ALCANCE — NO APLICAR A LA MIGRACIÓN WESTBOT PYTHON → RUST.** Este diseño histórico propone mover datos a `bot1/shared/bot2`, conserva Bot1 Python y trata la migración progresiva de Bot2/Cheese Studio. Es incompatible con el alcance vigente de `AGENTS.md` (solo WestBot). Ninguna instrucción `ALTER TABLE ... SET SCHEMA`, cambio de `search_path`, rol/grant, ejecución de migración o decisión de acceso de Bot2 se considera aprobada para WestBot. Para esta migración, usar la decisión de `docs/migration/MIGRATION_MASTER_PLAN.md`: conservar `public` inicialmente, obtener schema real y probar en una base aislada antes de cualquier operación de datos.

**Fecha:** 2026-11-08  
**Base:** `docs/database/westbot-port/DATA_ISOLATION_AUDIT.md`, `docs/database/westbot_schema.sql`, `docs/architecture/*`, `docs/migration/*`.  
**Alcance:** diseñar el plan de migraciones SQLx para separar datos de WestBot en schemas PostgreSQL manteniendo **Bot1 en Python** y migrando **Bot2 progresivamente a Rust**. No se ejecutan migraciones ni se conecta a PostgreSQL en esta fase.

## 1. Decisiones aprobadas adoptadas

- **Bot1 continúa funcionando en Python.** No se sustituye por Rust.
- **Bot2 será migrado progresivamente a Rust.** Sus módulos propios usarán el schema `bot2`.
- **Tres schemas PostgreSQL** dentro de la misma instancia:
  - `shared`: las 6 tablas de interacciones y matrimonios (compartidas entre Bot1 Python y Bot2 Rust).
  - `bot1`: las 12 tablas exclusivas de Bot1 Python.
  - `bot2`: espacio reservado para las tablas propias de los módulos Rust de Bot2; inicialmente vacío.
- **Cheese Studio queda fuera del proyecto:** sus 9 tablas (`welcome_config`, `ticket_panels`, `ticket_config`, `ticket_panel_config`, `suggestion_config`, `guild_config`, `cases`, `appeals`, `prebans`) no se migran; permanecen en `public` como candidatas a eliminación futura.
- **Tablas legacy `bet_*` y `football_*`**: fuera de alcance; no se migran.
- **No se modifica código de producción Python** en esta fase, ni variables de Heroku, ni se ejecutan cambios en PostgreSQL real.

## 2. Objetivo del diseño

Definir:

1. El orden y el SQL de las migraciones SQLx versionadas.
2. Cómo mover tablas aprobadas desde `public` a `bot1` y `shared` **preservando datos, estructuras, tipos, claves, índices, constraints y secuencias**.
3. Cómo configurar SQLx y psycopg2 para consultar los schemas correctos sin cambiar el código Python de Bot1.
4. La matriz de permisos mínimos por bot.
5. Una estrategia de transición que mantenga Bot1 Python funcionando durante y después del cutover.
6. Estrategia de rollback segura (sin `DROP SCHEMA CASCADE`) y plan de respaldo.

## 3. Supuestos y precondiciones

- El schema real de producción se verificará con `pg_dump --schema-only` antes de generar el SQL definitivo. El archivo `westbot_schema.sql` es referencia, no evidencia operativa.
- Las migraciones se ejecutarán primero en una instancia de PostgreSQL aislada restaurada desde backup.
- El rol de aplicación actual tiene permisos suficientes para crear schemas y ejecutar `ALTER TABLE ... SET SCHEMA`.
- Bot1 Python utiliza el schema `public` implícitamente; la transición se resuelve principalmente con `search_path` a nivel de base de datos o rol.
- Bot2 Rust escribe en `bot2` y `shared`; nunca en `bot1` ni en tablas de Cheese Studio.
- No hay foreign keys declaradas entre las tablas migradas y el resto del schema (`westbot_schema.sql` no declara FK en las tablas WestBot).

## 4. Estrategia general de migración

### 4.1 Principio: mover, no duplicar

La estrategia corregida utiliza **`ALTER TABLE ... SET SCHEMA`** para trasladar las tablas existentes desde `public` hacia `bot1` y `shared` en una sola operación atómica por tabla. Esto:

- **Preserva los datos existentes:** no se requiere `INSERT ... SELECT` ni doble almacenamiento.
- **Preserva índices, constraints, triggers y permisos** asociados a la tabla (pero no las secuencias asociadas a `SERIAL`, que deben moverse explícitamente).
- **Evita tablas duplicadas** con el mismo nombre en dos schemas, eliminando el riesgo de confusión y colisión.

### 4.2 Preparación offline + ventana de mantenimiento controlada

1. **Preparación (sin impacto en producción):**
   - Crear migraciones SQLx en el repositorio.
   - Restaurar backup en PostgreSQL aislado.
   - Ejecutar migraciones en el entorno aislado.
   - Validar estructura, conteos, índices, constraints, secuencias y `search_path`.
   - Documentar tiempo de cutover y contingencias.

2. **Cutover (ventana de mantenimiento):**
   - Detener Bot1 Python y cualquier instancia de Bot2 Rust.
   - Backup final.
   - Ejecutar migraciones SQLx en producción.
   - Validar.
   - Reiniciar Bot1 Python (el nuevo `search_path` se aplica automáticamente).
   - Iniciar Bot2 Rust progresivamente según módulos migrados.

### 4.3 Alternativa descartada: tablas shadow

Crear tablas duplicadas y sincronizar con triggers o doble escritura se descarta en primera instancia porque:

- Aumenta la complejidad y el riesgo de divergencia, especialmente en tablas compartidas.
- Requiere modificar código Python de Bot1, lo cual está fuera del alcance actual.
- `ALTER TABLE ... SET SCHEMA` es suficiente para una ventana de mantenimiento corta.

## 5. Tablas por schema

### 5.1 Schema `shared` (6 tablas)

```text
marriage_state
marriage_recoveries
kiss_stats
kiss_recoveries
hug_stats
interaction_blocks
```

### 5.2 Schema `bot1` (12 tablas)

```text
channel_configs
command_usage
staff_metrics
dyno_commands
tickets
staff_reports
report_logs
ticket_activity_logs
staff_config
spotify_tokens
spotify_oauth_state
spotify_whitelist
```

### 5.3 Schema `bot2` (reservado, vacío inicialmente)

Se crea sin tablas. Las futuras tablas de los módulos Rust de Bot2 se añadirán con migraciones posteriores.

### 5.4 Tablas que permanecen en `public` (no migrar)

- **Cheese Studio:** `welcome_config`, `ticket_panels`, `ticket_config`, `ticket_panel_config`, `suggestion_config`, `guild_config`, `cases`, `appeals`, `prebans`.
- **Legacy:** `bet_coupon_claims`, `bet_coupons`, `bet_role_bonus_claims`, `bet_role_bonuses`, `bet_wallets`, `bet_weekly_resets`, `football_bets`, `football_fixtures_scraped`.
- **Objetos de Heroku:** schema `_heroku`, extensiones, event triggers.

## 6. Orden propuesto de migraciones SQLx

SQLx ejecuta migraciones en orden lexicográfico por nombre de archivo. Se propone el formato `YYYYMMDDHHMMSS_descripcion.sql`.

| # | Archivo | Descripción | Reversión |
|---|---|---|---|
| 1 | `20261108000001_create_schemas.sql` | Crear `shared`, `bot1`, `bot2`. | No aplica (schemas vacíos no se borran con CASCADE; ver rollback). |
| 2 | `20261108000002_set_search_path.sql` | Configurar `search_path` para el rol/base de datos. | Restaurar `search_path` anterior. |
| 3 | `20261108000003_move_tables_to_schemas.sql` | Mover tablas de `public` a `bot1` y `shared` con `ALTER TABLE ... SET SCHEMA`. | Mover tablas de vuelta a `public`. |
| 4 | `20261108000004_move_sequences.sql` | Mover secuencias asociadas a columnas `SERIAL` de `public` a `bot1`. | Mover secuencias de vuelta a `public`. |
| 5 | `20261108000005_validate_structure.sql` | Validar tablas, índices, constraints, secuencias y conteos. | No aplica. |
| 6 | `20261108000006_grants.sql` | Crear roles/permisos y `ALTER DEFAULT PRIVILEGES`. | `REVOKE` o restaurar permisos previos. |

**Nota importante:** todas las migraciones se ejecutan secuencialmente durante la misma ventana de mantenimiento. No se crean tablas duplicadas; las tablas se mueven directamente desde `public`.

## 7. SQL propuesto por migración

### 7.1 `20261108000001_create_schemas.sql`

```sql
-- Crear schemas de aislamiento.
-- Heroku/RDS: el rol de aplicación debe tener CREATE privilegio en la base.
CREATE SCHEMA IF NOT EXISTS shared;
CREATE SCHEMA IF NOT EXISTS bot1;
CREATE SCHEMA IF NOT EXISTS bot2;

-- Comentarios para documentación
COMMENT ON SCHEMA shared IS 'Datos compartidos entre Bot1 Python y Bot2 Rust: matrimonios e interacciones sociales.';
COMMENT ON SCHEMA bot1 IS 'Datos exclusivos de Bot1 Python (WestBot).';
COMMENT ON SCHEMA bot2 IS 'Espacio reservado para tablas propias de los módulos Rust de Bot2.';
```

### 7.2 `20261108000002_set_search_path.sql`

```sql
-- Configurar search_path para que Bot1 Python siga encontrando sus tablas
-- sin modificar el código de aplicación.
-- Se aplica al rol de aplicación y a la base de datos para cubrir
-- conexiones nuevas de cualquier cliente.

-- Reemplazar <app_role> y <database_name> con valores reales.
ALTER ROLE <app_role> SET search_path TO bot1, shared, public;
ALTER DATABASE <database_name> SET search_path TO bot1, shared, public;

-- Nota: conexiones ya establecidas no ven el cambio hasta reiniciar.
-- Bot1 Python debe reiniciarse después de esta migración.
```

**Justificación del orden `bot1, shared, public`:**

- Las tablas de Bot1 se resuelven primero en `bot1`.
- Las tablas compartidas se resuelven en `shared`.
- `public` queda al final para objetos de Heroku, extensiones y tablas de Cheese Studio/legacy.
- No hay nombres de tabla duplicados entre `bot1`, `shared` y las tablas de Cheese Studio/legacy según la auditoría.

### 7.3 `20261108000003_move_tables_to_schemas.sql`

```sql
-- VENTANA DE MANTENIMIENTO.
-- Bot1 Python y Bot2 Rust deben estar detenidos.
-- Las tablas se mueven directamente desde public hacia sus schemas destino.
-- ALTER TABLE ... SET SCHEMA preserva datos, índices, constraints y triggers.

-- Tablas compartidas
ALTER TABLE public.marriage_state SET SCHEMA shared;
ALTER TABLE public.marriage_recoveries SET SCHEMA shared;
ALTER TABLE public.kiss_stats SET SCHEMA shared;
ALTER TABLE public.kiss_recoveries SET SCHEMA shared;
ALTER TABLE public.hug_stats SET SCHEMA shared;
ALTER TABLE public.interaction_blocks SET SCHEMA shared;

-- Tablas exclusivas de Bot1
ALTER TABLE public.channel_configs SET SCHEMA bot1;
ALTER TABLE public.command_usage SET SCHEMA bot1;
ALTER TABLE public.staff_metrics SET SCHEMA bot1;
ALTER TABLE public.dyno_commands SET SCHEMA bot1;
ALTER TABLE public.tickets SET SCHEMA bot1;
ALTER TABLE public.staff_reports SET SCHEMA bot1;
ALTER TABLE public.report_logs SET SCHEMA bot1;
ALTER TABLE public.ticket_activity_logs SET SCHEMA bot1;
ALTER TABLE public.staff_config SET SCHEMA bot1;
ALTER TABLE public.spotify_tokens SET SCHEMA bot1;
ALTER TABLE public.spotify_oauth_state SET SCHEMA bot1;
ALTER TABLE public.spotify_whitelist SET SCHEMA bot1;
```

**Verificación post-movimiento:**

```sql
SELECT schemaname, tablename, tableowner
FROM pg_tables
WHERE schemaname IN ('bot1', 'shared')
ORDER BY schemaname, tablename;
```

### 7.4 `20261108000004_move_sequences.sql`

```sql
-- Mover secuencias asociadas a columnas SERIAL/IDENTITY de public a bot1.
-- ALTER TABLE ... SET SCHEMA NO mueve secuencias automáticamente.

ALTER SEQUENCE public.command_usage_id_seq SET SCHEMA bot1;
ALTER SEQUENCE public.staff_metrics_id_seq SET SCHEMA bot1;
ALTER SEQUENCE public.dyno_commands_id_seq SET SCHEMA bot1;
ALTER SEQUENCE public.tickets_id_seq SET SCHEMA bot1;
ALTER SEQUENCE public.staff_reports_id_seq SET SCHEMA bot1;
ALTER SEQUENCE public.report_logs_id_seq SET SCHEMA bot1;
ALTER SEQUENCE public.ticket_activity_logs_id_seq SET SCHEMA bot1;

-- Asegurar que los defaults apuntan a las secuencias correctas.
ALTER TABLE bot1.command_usage ALTER COLUMN id SET DEFAULT nextval('bot1.command_usage_id_seq'::regclass);
ALTER TABLE bot1.staff_metrics ALTER COLUMN id SET DEFAULT nextval('bot1.staff_metrics_id_seq'::regclass);
ALTER TABLE bot1.dyno_commands ALTER COLUMN id SET DEFAULT nextval('bot1.dyno_commands_id_seq'::regclass);
ALTER TABLE bot1.tickets ALTER COLUMN id SET DEFAULT nextval('bot1.tickets_id_seq'::regclass);
ALTER TABLE bot1.staff_reports ALTER COLUMN id SET DEFAULT nextval('bot1.staff_reports_id_seq'::regclass);
ALTER TABLE bot1.report_logs ALTER COLUMN id SET DEFAULT nextval('bot1.report_logs_id_seq'::regclass);
ALTER TABLE bot1.ticket_activity_logs ALTER COLUMN id SET DEFAULT nextval('bot1.ticket_activity_logs_id_seq'::regclass);
```

**Verificación de secuencias:**

```sql
SELECT
    t.relname AS table_name,
    a.attname AS column_name,
    s.relname AS sequence_name,
    n.nspname AS sequence_schema
FROM pg_class s
JOIN pg_namespace n ON n.oid = s.relnamespace
JOIN pg_depend d ON d.refobjid = s.oid
JOIN pg_class t ON t.oid = d.refobjid
JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = d.refobjsubid
WHERE d.classid = 'pg_class'::regclass
  AND d.deptype IN ('a', 'n')
  AND t.relname IN (
      'channel_configs', 'command_usage', 'staff_metrics', 'dyno_commands',
      'tickets', 'staff_reports', 'report_logs', 'ticket_activity_logs',
      'staff_config', 'spotify_tokens', 'spotify_oauth_state', 'spotify_whitelist',
      'marriage_state', 'marriage_recoveries', 'kiss_stats', 'kiss_recoveries',
      'hug_stats', 'interaction_blocks'
  )
ORDER BY t.relname, a.attname;
```

### 7.5 `20261108000005_validate_structure.sql`

```sql
-- Validación de conteos post-movimiento. No modifica datos.
-- Los resultados se comparan con los conteos de origen.

SELECT 'shared.marriage_state' AS table_name, COUNT(*) FROM shared.marriage_state
UNION ALL SELECT 'shared.marriage_recoveries', COUNT(*) FROM shared.marriage_recoveries
UNION ALL SELECT 'shared.kiss_stats', COUNT(*) FROM shared.kiss_stats
UNION ALL SELECT 'shared.kiss_recoveries', COUNT(*) FROM shared.kiss_recoveries
UNION ALL SELECT 'shared.hug_stats', COUNT(*) FROM shared.hug_stats
UNION ALL SELECT 'shared.interaction_blocks', COUNT(*) FROM shared.interaction_blocks
UNION ALL SELECT 'bot1.channel_configs', COUNT(*) FROM bot1.channel_configs
UNION ALL SELECT 'bot1.command_usage', COUNT(*) FROM bot1.command_usage
UNION ALL SELECT 'bot1.staff_metrics', COUNT(*) FROM bot1.staff_metrics
UNION ALL SELECT 'bot1.dyno_commands', COUNT(*) FROM bot1.dyno_commands
UNION ALL SELECT 'bot1.tickets', COUNT(*) FROM bot1.tickets
UNION ALL SELECT 'bot1.staff_reports', COUNT(*) FROM bot1.staff_reports
UNION ALL SELECT 'bot1.report_logs', COUNT(*) FROM bot1.report_logs
UNION ALL SELECT 'bot1.ticket_activity_logs', COUNT(*) FROM bot1.ticket_activity_logs
UNION ALL SELECT 'bot1.staff_config', COUNT(*) FROM bot1.staff_config
UNION ALL SELECT 'bot1.spotify_tokens', COUNT(*) FROM bot1.spotify_tokens
UNION ALL SELECT 'bot1.spotify_oauth_state', COUNT(*) FROM bot1.spotify_oauth_state
UNION ALL SELECT 'bot1.spotify_whitelist', COUNT(*) FROM bot1.spotify_whitelist;

-- Verificación de índices movidos
SELECT schemaname, tablename, indexname
FROM pg_indexes
WHERE schemaname IN ('bot1', 'shared')
ORDER BY schemaname, tablename, indexname;

-- Verificación de constraints
SELECT n.nspname AS schema_name, t.relname AS table_name, c.conname AS constraint_name, c.contype
FROM pg_constraint c
JOIN pg_class t ON t.oid = c.conrelid
JOIN pg_namespace n ON n.oid = t.relnamespace
WHERE n.nspname IN ('bot1', 'shared')
ORDER BY n.nspname, t.relname, c.conname;
```

### 7.6 `20261108000006_grants.sql`

```sql
-- Opción A: roles separados (recomendado si el proveedor lo permite).
-- Reemplazar <bot1_app_password> y <bot2_app_password> con valores seguros.

CREATE ROLE bot1_app WITH LOGIN PASSWORD '<bot1_app_password>';
CREATE ROLE bot2_app WITH LOGIN PASSWORD '<bot2_app_password>';

-- Permisos sobre schemas
GRANT USAGE ON SCHEMA bot1 TO bot1_app;
GRANT USAGE ON SCHEMA shared TO bot1_app;
GRANT USAGE ON SCHEMA bot2 TO bot2_app;
GRANT USAGE ON SCHEMA shared TO bot2_app;

-- Permisos sobre tablas existentes
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA bot1 TO bot1_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA shared TO bot1_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA bot2 TO bot2_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA shared TO bot2_app;

-- Permisos sobre secuencias
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA bot1 TO bot1_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA bot2 TO bot2_app;

-- Política por defecto para tablas futuras
ALTER DEFAULT PRIVILEGES IN SCHEMA bot1 GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO bot1_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA shared GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO bot1_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA bot2 GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO bot2_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA shared GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO bot2_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA bot1 GRANT USAGE, SELECT ON SEQUENCES TO bot1_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA bot2 GRANT USAGE, SELECT ON SEQUENCES TO bot2_app;

-- search_path por rol
ALTER ROLE bot1_app SET search_path TO bot1, shared, public;
ALTER ROLE bot2_app SET search_path TO bot2, shared, public;

-- Opción B: proveedor Heroku/RDS con un único rol de aplicación.
-- Si no es posible crear roles, el aislamiento se refuerza mediante:
--   1. Calificación explícita de tablas en queries Rust.
--   2. search_path restringido en la conexión de Bot2 Rust.
--   3. Revisión de código para evitar acceso a tablas de bot1/Cheese Studio.
--   4. Bot1 Python hereda el search_path configurado en Opción A mediante
--      ALTER ROLE/ALTER DATABASE sobre el rol único existente.
```

## 8. Configuración de SQLx para múltiples schemas

### 8.1 Opción recomendada: calificación explícita en queries Rust

En los repositorios Rust de Bot2 se califica cada tabla:

```rust
// src/persistence/repositories.rs
const MARRIAGE_STATE_TABLE: &str = "shared.marriage_state";

sqlx::query_as!(
    MarriageStateRow,
    r#"
    SELECT pair_key, sender_id, target_id, marriage_unlocked, married_at
    FROM shared.marriage_state
    WHERE pair_key = $1
    "#,
    pair_key
)
.fetch_one(pool)
.await?;
```

**Ventajas:**
- Seguridad: es imposible confundir `bot2.tabla` con tablas de `bot1` o Cheese Studio.
- Claridad: cada repositorio declara su schema.
- No depende de `search_path` configurado correctamente.

### 8.2 Opción complementaria: `search_path` en el pool de Bot2 Rust

Configurar `search_path` al crear el pool para defensa en profundidad:

```rust
use sqlx::postgres::{PgPoolOptions, PgConnectOptions};

let options = PgConnectOptions::from_env()
    .options([("search_path", "bot2,shared,public")]);

let pool = PgPoolOptions::new()
    .connect_with(options)
    .await?;
```

**Advertencia:** no confiar únicamente en `search_path`. Las queries de producción deben calificar el schema explícitamente.

### 8.3 Convención de nombres en el código Rust

- Repositorios de Bot2: módulo `bot2::*`.
- Repositorios compartidos: módulo `shared::*`.
- Nunca importar repositorios de `bot1` en Bot2 Rust.
- Los modelos de dominio no conocen el schema; la capa de persistencia lo inyecta.

## 9. Matriz de permisos por bot

| Schema | Bot1 (Python) | Bot2 (Rust) | Notas |
|---|---|---|---|
| `bot1` | `USAGE`; `SELECT/INSERT/UPDATE/DELETE` sobre todas las tablas; `USAGE/SELECT` sobre secuencias. | Sin acceso. | Bot2 no lee ni escribe datos de Bot1. |
| `bot2` | Sin acceso. | `USAGE`; `SELECT/INSERT/UPDATE/DELETE` sobre tablas futuras; `USAGE/SELECT` sobre secuencias. | Espacio reservado; se configura cuando se definan tablas. |
| `shared` | `USAGE`; `SELECT/INSERT/UPDATE/DELETE` sobre las 6 tablas compartidas. | `USAGE`; `SELECT/INSERT/UPDATE/DELETE` sobre las 6 tablas compartidas. | Ambos bots operan matrimonios e interacciones. |
| `public` | Sin acceso a tablas de Cheese Studio/legacy (recomendado). | Sin acceso a tablas de Cheese Studio/legacy. | `public` se reserva para extensiones y objetos de Heroku. |

**Restricciones adicionales:**
- Bot1 no debe tener permiso `CREATE` en `bot2` ni en tablas ajenas.
- Bot2 no debe tener permiso `CREATE` en `bot1`.
- Ni Bot1 ni Bot2 deben poder ejecutar `DROP` sobre schemas ajenos.

## 10. Estrategia de compatibilidad con Bot1 Python

Bot1 Python no califica tablas en sus queries; utiliza nombres simples como `staff_metrics`, `marriage_state`, etc. Para que siga funcionando tras mover las tablas a `bot1` y `shared`, se configura `search_path` a nivel de base de datos y/o rol:

```sql
ALTER ROLE <app_role> SET search_path TO bot1, shared, public;
ALTER DATABASE <database_name> SET search_path TO bot1, shared, public;
```

### 10.1 Cómo funciona

- Una query como `SELECT * FROM staff_metrics` busca primero en `bot1` y encuentra `bot1.staff_metrics`.
- Una query como `SELECT * FROM marriage_state` busca primero en `bot1`, no la encuentra, luego en `shared` y encuentra `shared.marriage_state`.
- Las tablas de Cheese Studio/legacy solo se encuentran si se buscan explícitamente en `public` o si no existe un nombre igual en `bot1`/`shared`.

### 10.2 Alternativa: modificar `utils/db.py`

Si el proveedor no permite `ALTER ROLE`/`ALTER DATABASE`, se puede modificar `utils/db.py` para ejecutar `SET search_path TO bot1, shared, public` después de obtener cada conexión del pool:

```python
conn = pool.getconn()
cur = conn.cursor()
cur.execute("SET search_path TO bot1, shared, public")
```

Esta opción requiere modificar código Python y se reserva como alternativa si la configuración a nivel de rol/base no es viable.

### 10.3 Verificación para Bot1 Python

Antes del cutover en producción, probar en el entorno aislado:

1. Ejecutar migraciones 01–06.
2. Reiniciar Bot1 Python.
3. Ejecutar smoke tests de comandos que usen:
   - `channel_configs` y `command_usage` (`channel_config`).
   - `staff_metrics`, `dyno_commands`, `tickets` (`staff`).
   - `marriage_state`, `kiss_stats`, `hug_stats` (`casamiento`, `interacciones`, `social`).
   - `spotify_tokens` (`spotify`).

## 11. Estrategia de transición desde `public`

### 11.1 Preparación (cero impacto en producción)

1. Crear migraciones SQLx en el repositorio.
2. Restaurar backup en PostgreSQL aislado.
3. Ejecutar migraciones 01–06 en el entorno aislado.
4. Validar estructura, conteos, índices, constraints, secuencias y `search_path`.
5. Probar reinicio de Bot1 Python contra el entorno aislado.
6. Documentar tiempo de cutover y contingencias.

### 11.2 Ensayo de cutover (en instancia aislada)

1. Simular el apagado de Bot1 Python.
2. Ejecutar migraciones 01–06.
3. Ejecutar validaciones (migración 05).
4. Reiniciar Bot1 Python.
5. Ejecutar smoke tests de comandos críticos.
6. Documentar tiempo de cutover y problemas.

### 11.3 Cutover en producción

1. Anunciar ventana de mantenimiento.
2. **Detener Bot1 Python y cualquier instancia de Bot2 Rust.** No debe haber escrituras durante la migración.
3. Backup final (`pg_dump --no-owner --no-privileges`).
4. Ejecutar migraciones SQLx en producción.
5. Validar conteos, estructura y secuencias.
6. Reiniciar Bot1 Python (aplica el nuevo `search_path`).
7. Iniciar Bot2 Rust progresivamente según módulos migrados.
8. Monitorear logs y métricas durante al menos 30 minutos.

### 11.4 Prevención de escrituras incompatibles

- Durante la ejecución de migraciones: ambos bots detenidos.
- Después del cutover:
  - Bot1 Python escribe en `bot1` y `shared` (mediante `search_path`).
  - Bot2 Rust escribe en `bot2` y `shared` (mediante calificación o `search_path`).
  - Bot2 Rust **nunca** escribe en `bot1` ni en tablas de Cheese Studio.
- En `shared`, ambos bots pueden escribir. Para el período de validación inicial:
  - Limitar Bot2 Rust a modo lectura sobre `shared` o a usuarios/canales de prueba.
  - No habilitar escrituras concurrentes en `shared` hasta validar la paridad de lógica de negocio.

## 12. Estrategia de rollback

### 12.1 Rollback antes de cutover

Si las migraciones fallan en el entorno aislado:

1. Corregir el SQL.
2. Repetir ensayo desde backup limpio.

Si se ejecutaron en producción pero el cutover no se completó:

1. Restaurar `search_path` original:
   ```sql
   ALTER ROLE <app_role> SET search_path TO public;
   ALTER DATABASE <database_name> SET search_path TO public;
   ```
2. Mover tablas de vuelta a `public` (ver sección 12.2).
3. Mover secuencias de vuelta a `public`.
4. Reiniciar Bot1 Python.

**No usar `DROP SCHEMA ... CASCADE`** en rollback, ya que eliminaría datos, índices y constraints de las tablas movidas.

### 12.2 Rollback durante cutover

1. Detener Bot1 Python y Bot2 Rust.
2. Restaurar `search_path` original.
3. Mover tablas de vuelta a `public`:

```sql
-- Tablas compartidas
ALTER TABLE shared.marriage_state SET SCHEMA public;
ALTER TABLE shared.marriage_recoveries SET SCHEMA public;
ALTER TABLE shared.kiss_stats SET SCHEMA public;
ALTER TABLE shared.kiss_recoveries SET SCHEMA public;
ALTER TABLE shared.hug_stats SET SCHEMA public;
ALTER TABLE shared.interaction_blocks SET SCHEMA public;

-- Tablas de Bot1
ALTER TABLE bot1.channel_configs SET SCHEMA public;
ALTER TABLE bot1.command_usage SET SCHEMA public;
ALTER TABLE bot1.staff_metrics SET SCHEMA public;
ALTER TABLE bot1.dyno_commands SET SCHEMA public;
ALTER TABLE bot1.tickets SET SCHEMA public;
ALTER TABLE bot1.staff_reports SET SCHEMA public;
ALTER TABLE bot1.report_logs SET SCHEMA public;
ALTER TABLE bot1.ticket_activity_logs SET SCHEMA public;
ALTER TABLE bot1.staff_config SET SCHEMA public;
ALTER TABLE bot1.spotify_tokens SET SCHEMA public;
ALTER TABLE bot1.spotify_oauth_state SET SCHEMA public;
ALTER TABLE bot1.spotify_whitelist SET SCHEMA public;
```

4. Mover secuencias de vuelta:

```sql
ALTER SEQUENCE bot1.command_usage_id_seq SET SCHEMA public;
ALTER SEQUENCE bot1.staff_metrics_id_seq SET SCHEMA public;
ALTER SEQUENCE bot1.dyno_commands_id_seq SET SCHEMA public;
ALTER SEQUENCE bot1.tickets_id_seq SET SCHEMA public;
ALTER SEQUENCE bot1.staff_reports_id_seq SET SCHEMA public;
ALTER SEQUENCE bot1.report_logs_id_seq SET SCHEMA public;
ALTER SEQUENCE bot1.ticket_activity_logs_id_seq SET SCHEMA public;
```

5. Verificar que los defaults apuntan a `public`:

```sql
ALTER TABLE public.command_usage ALTER COLUMN id SET DEFAULT nextval('public.command_usage_id_seq'::regclass);
ALTER TABLE public.staff_metrics ALTER COLUMN id SET DEFAULT nextval('public.staff_metrics_id_seq'::regclass);
ALTER TABLE public.dyno_commands ALTER COLUMN id SET DEFAULT nextval('public.dyno_commands_id_seq'::regclass);
ALTER TABLE public.tickets ALTER COLUMN id SET DEFAULT nextval('public.tickets_id_seq'::regclass);
ALTER TABLE public.staff_reports ALTER COLUMN id SET DEFAULT nextval('public.staff_reports_id_seq'::regclass);
ALTER TABLE public.report_logs ALTER COLUMN id SET DEFAULT nextval('public.report_logs_id_seq'::regclass);
ALTER TABLE public.ticket_activity_logs ALTER COLUMN id SET DEFAULT nextval('public.ticket_activity_logs_id_seq'::regclass);
```

6. Reiniciar Bot1 Python.
7. Invalidar/rotar tokens Spotify si Bot2 Rust pudo emitir o refrescar tokens.

### 12.3 Rollback después de estabilización

Una vez que Bot1 Python y Bot2 Rust hayan escrito en los nuevos schemas, el rollback a `public` requiere:

- Backup completo previo al cutover.
- Restaurar el backup en una instancia limpia.
- Reconfigurar `search_path` a `public`.
- Reiniciar Bot1 Python.

No es viable mover tablas de vuelta fila por fila sin pérdida de datos.

## 13. Plan de respaldo y recuperación

### 13.1 Antes de cualquier cambio

1. `pg_dump --no-owner --no-privileges --schema-only` para documentar el estado previo.
2. `pg_dump --no-owner --no-privileges` (full dump) para recuperación completa.
3. Si el proveedor lo permite, snapshot de la instancia.
4. Verificar checksum y restauración en entorno aislado.

### 13.2 Backup inmediatamente antes del cutover

1. Congelar escrituras deteniendo Bot1 Python.
2. `pg_dump --no-owner --no-privileges` como backup final.
3. Almacenar backup en ubicación aprobada, fuera del repositorio.

### 13.3 Recuperación

- **Escenario A:** falla antes de reiniciar Bot1 Python → restaurar `search_path` y mover tablas/secuencias de vuelta a `public`.
- **Escenario B:** falla después de que Bot1 Python o Bot2 Rust escribieron → restaurar backup final en instancia limpia y reiniciar Bot1 Python.
- **Escenario C:** corrupción parcial → usar queries de validación para identificar tablas afectadas; solo restaurar desde backup si se garantiza consistencia referencial.

## 14. Riesgos de concurrencia y compatibilidad

### 14.1 Riesgos de concurrencia

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Doble escritura en `shared` si Bot1 Python y Bot2 Rust coexisten antes de validar paridad | Inconsistencia en rachas, bloqueos, matrimonios | No habilitar escrituras de Bot2 Rust en `shared` hasta validar paridad; usar allowlist de prueba. |
| Secuencias no movidas o apuntando a `public` | Conflictos de `id` o fallos de INSERT | Verificar `pg_get_serial_sequence` después del movimiento. |
| Conexiones antiguas de Bot1 Python con `search_path` anterior | Queries fallan tras mover tablas | Reiniciar Bot1 Python inmediatamente después del cutover. |
| Transacciones largas durante `ALTER TABLE ... SET SCHEMA` | Bloqueos breves en cada tabla | Ejecutar por tabla; ventana de mantenimiento con bots detenidos. |

### 14.2 Riesgos de compatibilidad

| Riesgo | Impacto | Mitigación |
|---|---|---|---|
| Schema real difiere de `westbot_schema.sql` | `ALTER TABLE ... SET SCHEMA` falla o mueve tablas incompletas | Validar con dump real antes de ejecutar. |
| Dependencias no detectadas (views, FK, triggers) | `ALTER TABLE ... SET SCHEMA` falla | Verificar `pg_depend` antes del cutover. |
| Heroku event triggers impiden `CREATE SCHEMA` | Migraciones rechazadas | Probar en instancia Heroku de staging. |
| Un único rol de aplicación sin posibilidad de crear roles | Aislamiento débil | Reforzar calificación de tablas en Rust y `search_path`; auditar queries. |
| `pair_key` compartido entre bots | Si un bot cambia el algoritmo, se rompe la unicidad | Congelar el cálculo de `pair_key` como `{min(a,b)}_{max(a,b)}` en ambos bots. |
| `TEXT` JSON en lugar de `JSONB` | Diferencias de comportamiento en Rust | Mantener tipos originales; serializar/deserializar en aplicación. |

## 15. Consideraciones para SQLx

- Las migraciones deben ser **inmutables** una vez aplicadas en producción.
- `ALTER TABLE ... SET SCHEMA` debe ejecutarse en migraciones separadas o en una sola migración bien ordenada; no mezclar con `CREATE TABLE` de tablas duplicadas.
- `sqlx migrate info` debe mostrar todas las migraciones como aplicadas tras el cutover.
- `sqlx-data.json` (o `cargo sqlx prepare`) debe generarse contra el schema fixture aprobado, no contra producción.
- No usar `query!`/`query_as!` con nombres de tabla dinámicos; las tablas deben ser literales calificados.
- Bot2 Rust no debe asumir que `shared` es el schema por defecto; calificar siempre.

## 16. Checklist antes de ejecutar migraciones

- [ ] Schema real de producción verificado con `pg_dump --schema-only`.
- [ ] Diff entre schema real y `westbot_schema.sql` documentado.
- [ ] Verificación de que no existen dependencias (views, FK, triggers) sobre tablas a migrar.
- [ ] SQL de migraciones probado en instancia aislada restaurada desde backup.
- [ ] Conteos y checksums por tabla validados antes y después del movimiento.
- [ ] Índices y constraints verificados en schemas destino.
- [ ] Secuencias movidas y `nextval`/`pg_get_serial_sequence` verificado.
- [ ] Permisos de roles probados con conexiones de Bot1 Python y Bot2 Rust simuladas.
- [ ] Bot1 Python probado con `search_path = bot1, shared, public` en entorno aislado.
- [ ] Bot2 Rust probado con queries calificadas contra schema fixture.
- [ ] Plan de rollback escrito y backup de recuperación verificado.
- [ ] Ventana de mantenimiento aprobada.

## 17. Resumen para aprobación

Se propone:

1. Crear schemas `shared`, `bot1` y `bot2`.
2. Configurar `search_path` a `bot1, shared, public` para el rol/base de datos de Bot1 Python.
3. Mover 6 tablas a `shared` y 12 tablas a `bot1` mediante `ALTER TABLE ... SET SCHEMA` durante una ventana de mantenimiento.
4. Mover secuencias asociadas explícitamente de `public` a `bot1`.
5. Validar estructura, índices, constraints, secuencias y conteos.
6. Configurar permisos por rol (`bot1_app`, `bot2_app`) o, si no es posible, reforzar aislamiento mediante calificación de tablas y `search_path`.
7. Configurar SQLx en Bot2 Rust para calificar tablas (`bot2.tabla`, `shared.tabla`) y usar `search_path` como defensa en profundidad.
8. Mantener Bot1 Python funcionando sin modificar su código, gracias a `search_path`.
9. No migrar tablas de Cheese Studio ni tablas legacy; permanecen en `public`.
10. No ejecutar migraciones ni conectarse a PostgreSQL real hasta obtener aprobación y completar el checklist.

**Se requiere aprobación para continuar con la creación formal de archivos de migración SQLx en `migrations/`.**
