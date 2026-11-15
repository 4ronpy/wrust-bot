# Diseño de datos WestBot

## Alcance

Se excluyen las tablas y funcionalidades exclusivas de Cheese Studio, incluidos sus paneles/configuración de tickets, sugerencias, `modlog_store`, pre-bans y configuración de moderación avanzada. Seis tablas de relaciones/interacciones sí son consumidas por ambos bots mediante los mismos stores Python y deben conservar schema/semántica para interoperabilidad. La tabla `public.tickets` descrita abajo es el tracking de actividad de staff de WestBot (`utils/staff_metrics.py`), no el sistema de paneles de Cheese Studio. No se ejecutan migraciones ni se toca ninguna base existente.

## Tablas WestBot identificadas

| Dominio | Tablas | Uso |
|---|---|---|
| Canal | `channel_configs`, `command_usage` | habilitación, límites, comandos deshabilitados y contador por canal |
| Staff | `staff_metrics`, `dyno_commands`, `staff_reports`, `report_logs`, `staff_config`, `tickets`, `ticket_activity_logs` | actividad, comandos Dyno, reportes, configuración, relación de tickets |
| Relaciones | `marriage_state`, `marriage_recoveries` | pareja, estado, frase, fechas, recuperación mensual |
| Interacciones | `kiss_stats`, `kiss_recoveries`, `hug_stats`, `interaction_blocks` | rachas, totales, recuperaciones y bloqueos por guild/usuario |
| Spotify | `spotify_tokens`, `spotify_oauth_state`, `spotify_whitelist` | credenciales/token, state temporal y autorización beta |

La lista suma **18 tablas candidatas WestBot**. Las tablas compartidas con Bot 2 son `marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats`, `interaction_blocks`; Bot 2 continúa siendo consumidor Python concurrente. `report_logs` se crea y se usa en borrado por `clear_stats`, pero no se encontró una ruta actual de inserción. La atribución de tablas no referenciadas por código se mantiene sin confirmar.

## Catálogo SQL verificado en código

La siguiente definición procede de los `CREATE TABLE`, `ALTER TABLE`, índices y consultas presentes en los módulos WestBot. No representa una inspección de la base real. El código no declara claves foráneas; las relaciones indicadas son lógicas por ID.

### Configuración de canal

- `channel_configs`: `channel_id BIGINT PRIMARY KEY`, `enabled BOOLEAN DEFAULT TRUE`, `limits TEXT DEFAULT '{}'`, `disabled_commands TEXT DEFAULT '[]'`, `created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`.
- `command_usage`: `id SERIAL PRIMARY KEY`, `channel_id BIGINT`, `command_type TEXT`, `command_name TEXT`, `user_id BIGINT`, `used_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`. No se declara índice.
- Consultas: SELECT por `channel_id`; UPSERT de `enabled`, `limits` o `disabled_commands`; COUNT por `channel_id`, `command_type`, `used_at`; INSERT de uso.
- `limits` y `disabled_commands` son JSON serializado en columnas TEXT, no JSONB.

### Relaciones e interacciones

- `marriage_state`: `pair_key TEXT PRIMARY KEY`, `sender_id BIGINT NOT NULL`, `target_id BIGINT NOT NULL`, `marriage_unlocked BOOLEAN DEFAULT FALSE`, `unlocked_at TEXT`, `married_at TEXT`, `married_by BIGINT`, `divorced_at TEXT`, `love_phrase TEXT DEFAULT NULL`.
- `marriage_recoveries`: `pair_key TEXT PRIMARY KEY`, `recovery_month TEXT NOT NULL`, `uses_used INTEGER DEFAULT 0`.
- `kiss_stats`: `pair_key TEXT PRIMARY KEY`, `sender_id BIGINT NOT NULL`, `target_id BIGINT NOT NULL`, `total_kisses INTEGER DEFAULT 0`, `current_streak INTEGER DEFAULT 0`, `last_kiss_date DATE`, `last_channel_id BIGINT DEFAULT NULL`.
- `kiss_recoveries`: `pair_key TEXT PRIMARY KEY`, `recovery_month TEXT NOT NULL`, `uses_used INTEGER DEFAULT 0`.
- `hug_stats`: `pair_key TEXT PRIMARY KEY`, `sender_id BIGINT NOT NULL`, `target_id BIGINT NOT NULL`, `total_hugs INTEGER DEFAULT 0`.
- `interaction_blocks`: `guild_id BIGINT NOT NULL`, `owner_user_id BIGINT NOT NULL`, `blocked_user_id BIGINT NOT NULL`, `created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`; PK compuesta `(guild_id, owner_user_id, blocked_user_id)` e índice `idx_interaction_blocks_target(guild_id, blocked_user_id)`.
- Consultas: UPSERT/SELECT/UPDATE/DELETE por `pair_key`; pareja activa por `sender_id/target_id` y fechas; bloqueos por las tres claves, lista por owner ordenada por `created_at`; migración legacy desde `data/interaction_blocks.json` con `ON CONFLICT DO NOTHING`.
- Reglas observadas: clave de pareja ordena IDs; desbloqueo matrimonial con racha de 15; recuperación de besos máximo 3 por mes. Son reglas de dominio, no constraints SQL.

### Staff y tracking

- `staff_metrics`: `id SERIAL PRIMARY KEY`, `user_id BIGINT NOT NULL`, `username TEXT NOT NULL`, `date DATE NOT NULL`, contadores `messages_sent`, `commands_used`, `warns_issued`, `mutes_issued`, `bans_issued`, `kicks_issued`, `timeouts_issued`, `other_commands`, `tickets_handled`, `tickets_participated`, `reports_made`, `voice_time` como INTEGER con default 0, `created_at` y `updated_at` TIMESTAMP. Índice `idx_staff_metrics_user_date(user_id,date)`.
- `dyno_commands`: `id SERIAL PRIMARY KEY`, `user_id BIGINT NOT NULL`, `username TEXT NOT NULL`, `command TEXT NOT NULL`, `command_type TEXT NOT NULL`, `channel_id BIGINT NOT NULL`, `channel_name TEXT NOT NULL`, `message_id BIGINT`, `timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP`, `reported BOOLEAN DEFAULT FALSE`, `report_message_id BIGINT`, `report_channel_id BIGINT`, `target_user TEXT`, `reason TEXT`, `evidence_url TEXT`. Índices por `(user_id,timestamp)` y `(reported,user_id)`.
- `tickets`: `id SERIAL PRIMARY KEY`, `ticket_id BIGINT NOT NULL UNIQUE`, `channel_id BIGINT NOT NULL`, `channel_name TEXT NOT NULL`, `creator_id BIGINT NOT NULL`, `creator_name TEXT NOT NULL`, `first_responder_id BIGINT`, `first_responder_name TEXT`, `participants TEXT`, `created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`, `closed_at TIMESTAMP`, `status TEXT DEFAULT 'open'`, `category TEXT`, `messages_count INTEGER DEFAULT 0`. Índice `idx_tickets_responder(first_responder_id)`.
- `staff_reports`: `id SERIAL PRIMARY KEY`, `user_id BIGINT NOT NULL`, `username TEXT NOT NULL`, `command_id INTEGER NOT NULL`, `report_type TEXT NOT NULL`, `target_user TEXT`, `reason TEXT NOT NULL`, `evidence_url TEXT`, `report_message_id BIGINT`, `report_channel_id BIGINT`, `created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`. Índices por `(user_id,created_at)` y `(command_id)`.
- `staff_config`: `key TEXT PRIMARY KEY`, `value TEXT NOT NULL`, `updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`.
- `report_logs`: `id SERIAL PRIMARY KEY`, `report_id INTEGER`, `staff_id BIGINT`, `staff_name TEXT`, `action_type TEXT`, `reason TEXT`, `timestamp TEXT`.
- `ticket_activity_logs`: `id SERIAL PRIMARY KEY`, `ticket_id INTEGER`, `staff_id BIGINT`, `staff_name TEXT`, `activity_type TEXT`, `description TEXT`, `timestamp TEXT`.
- Consultas principales: UPSERT/SELECT/UPDATE de métricas por usuario/fecha; INSERT y SELECT de Dyno por ID/status; INSERT/UPDATE de tickets y participantes; INSERT/SELECT de reports; INSERT de `ticket_activity_logs`; UPSERT/SELECT de configuración; DELETE de métricas, Dyno, staff_reports y report_logs al limpiar estadísticas. No se encontró una ruta de inserción de `report_logs`.
- No se declaran FK entre `command_id`, `report_id`, `ticket_id` y sus tablas; la migración debe conservar ese comportamiento inicialmente y evaluar constraints solo con datos reales.

### Spotify

- `spotify_tokens`: `user_id BIGINT PRIMARY KEY`, `access_token TEXT NOT NULL`, `refresh_token TEXT NOT NULL`, `scope TEXT`, `expires_at BIGINT NOT NULL`, `updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`.
- `spotify_oauth_state`: `state TEXT PRIMARY KEY`, `user_id BIGINT NOT NULL`, `expires_at BIGINT NOT NULL`, `created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`.
- `spotify_whitelist`: `user_id BIGINT PRIMARY KEY`, `added_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP`.
- Consultas: SELECT/UPSERT/DELETE de tokens por usuario; INSERT/SELECT/DELETE de state; limpieza por expiración; INSERT/DELETE/SELECT de whitelist. No se declaran índices adicionales ni FK.

## Confirmación adicional mediante dump del repositorio

`docs/database/westbot_schema.sql` contiene un dump schema-only documentado como PostgreSQL 17.10, generado con pg_dump 18.6. Se inspeccionó estáticamente sin ejecutarlo. No contiene bloques `COPY` de datos y contiene objetos internos `_heroku`, la extensión `pg_stat_statements` y tablas de otros dominios, por lo que no debe tratarse como una migración SQLx ni como prueba de estado vivo de Heroku.

Para las tablas WestBot listadas arriba, el dump confirma columnas, tipos, defaults, claves primarias, secuencias para columnas `SERIAL`, índices declarados y ausencia de foreign keys/triggers en el archivo. Confirma también la restricción única `tickets.ticket_id`. No confirma permisos efectivos, filas actuales ni que la base viva de Heroku coincida con el dump.

El dump contiene además tablas de apuestas, fútbol, Cheese Studio y configuración histórica. No deben incorporarse al diseño Rust de WestBot sin evidencia de pertenencia y aprobación.

### Lo que sigue sin poder verificarse

- Columnas añadidas por `ALTER TABLE` en despliegues previos y tipos efectivos de `JSON`/`TEXT` en la base real.
- Filas, permisos efectivos, estado vivo de triggers/extensiones y cualquier cambio posterior al dump.
- Si `tickets` Staff contiene datos de otra versión del bot.
- Migración y existencia actual del JSON legacy de bloqueos.

## Reglas de migración

1. Crear migraciones SQLx versionadas e inmutables a partir del schema real, no de la documentación histórica.
2. Comparar columnas, tipos, índices, claves únicas, `NULL`, timestamps y zona horaria con PostgreSQL existente.
3. Leer datos existentes solo en una ventana controlada y con backups aprobados; esta fase no ejecuta lecturas ni migraciones.
4. No fusionar tablas semánticamente parecidas (`tickets` staff vs tickets Bot 2).
5. Usar transacciones para operaciones de pareja, OAuth state y actualización de métricas.
6. Mantener IDs Discord como `BIGINT`/`i64` compatible con snowflakes y evitar conversiones con pérdida.

## Datos sensibles

- `spotify_tokens`: access token, refresh token, scope y expiración. Cifrar en reposo o usar envelope encryption; limitar acceso al repositorio Spotify; nunca registrar valores.
- `spotify_oauth_state`: nonce temporal con TTL de 180 s; el store Python actual hace SELECT y DELETE separados, por lo que no garantiza consumo atómico bajo concurrencia. Rust debe usar `DELETE ... RETURNING` condicionado por expiración.
- Reportes/staff: IDs, usernames, razones, URLs y adjuntos. Definir retención, acceso por rol y redacción.
- No almacenar contenido general de mensajes salvo los campos que el comportamiento de reportes exige; el tracking debe procesar lo mínimo y documentar retención.

## Repositorios

Cada repositorio recibe `&PgPool` y devuelve modelos de dominio. Las consultas deben ser parametrizadas y preferentemente `sqlx::query!`/`query_as!` tras validar schema. El uso de `QueryBuilder` queda restringido a fragmentos estructurales con whitelist. Los stores no deben construir respuestas Discord ni leer secretos.
