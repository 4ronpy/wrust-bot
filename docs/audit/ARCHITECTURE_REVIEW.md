# Revisión de arquitectura — WestBot

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

**Fecha:** 2026-11-14.  
**Alcance:** WestBot (Bot 1). Se compara la arquitectura aprobada (documentos `docs/architecture/` y `AGENTS.md`) con el estado real del código en `cogs/`, `utils/` y `config/`.

**Dictamen:** revisión arquitectónica terminada; arquitectura objetivo definida abajo, pero **NO APROBADA PARA CORTE**. Bloquean el corte una clave API literal en configuración que requiere confirmación/rotación, la falta de schema vivo/restauración aislada para cualquier decisión de datos y la ausencia de evidencia del árbol Slash efectivamente sincronizado. La implementación Rust fue trasladada a `/home/aron/Documents/rustbot` y compila; ver `MIGRATION_PROGRESS.md` para el estado actual.

## Hallazgos clasificados por criticidad

| ID | Criticidad | Hallazgo/evidencia | Consecuencia / resolución requerida |
|---|---|---|---|
| F2-01 | **Crítica** | Fallback con valor literal de apariencia API key en `config/bot1_config.py` y `config/config.py`. | Confirmar propietario; si es real, revocar/rotar antes de publicar y quitar fallback. No se reproduce aquí. |
| F2-02 | **Crítica para datos** | Schema real, filas y backup restaurado no están disponibles; `westbot_schema.sql` es solo dump de referencia. Un diseño anterior propone mover schemas. | No ejecutar migraciones/DDL en real. Mantener tablas en `public`, probar fixture restaurado y exigir aprobación de datos. |
| F2-03 | **Alta** | El entrypoint Python no muestra `tree.sync()`; los decoradores no prueban publicación Slash. | No afirmar Slash en paridad hasta snapshot local y comprobación en guild aislado. |
| F2-04 | **Alta** | 71 comandos individuales + 2 grupos raíz + 1 grupo anidado + 30 hojas. `spotify whitelist` no es raíz. | Corregido en `COMMANDS_PARITY.md`; revisar árbol Poise conforme a Discord. |
| F2-05 | **Alta** | Poise y Discord no ofrecen alias Slash; aliases de Python son de prefijo. La matriz anterior insinuaba equivalencia de modalidades. | Conservar aliases `w.`; Slash usa nombre canónico. Alias Slash adicional requiere comandos nuevos y aprobación. |
| F2-06 | **Alta** | OAuth state se consume con SELECT/DELETE separadas; contadores/recuperaciones y métricas usan read-modify-write no protegido. | Riesgo de replay y pérdida/exceso de actualizaciones; locks/transacciones + pruebas concurrentes SQLx. |
| F2-07 | **Alta** | Plan histórico `SQLX_MIGRATION_DESIGN.md` propone mover datos a `bot1/shared/bot2` e incluye Cheese Studio. | Aviso de no aplicabilidad agregado; no usarlo para esta migración. |
| F2-08 | **Alta** | 18 tablas candidatas WestBot, no 19. `report_logs` no tiene ruta de inserción encontrada; `tickets` es tracking de staff WestBot y se distingue de paneles Cheese. | Conteos y scope corregidos; verificar schema/ownership sin inferir por nombre. |
| F2-09 | **Media** | Las 9 clases `View` no son persistentes; además hay 3 vistas inline y componentes dinámicos. | Corregido: 0 views de reinicio verificadas. Igualar semántica temporal Python, no prometer reanudación. |
| F2-10 | **Media** | Ayuda menciona `/staff report` no registrado y sintaxis `config_* add/remove/list` distinta: Python usa opción `accion` en un callback. `clear_stats` limpia cuatro tablas, no `tickets`/`ticket_activity_logs` a pesar del texto “todas”. | Matriz debe contener firmas y efectos exactos; no traducir el texto estático como contrato. |
| F2-11 | **Media** | `KissStore._force_set_kisses_sync` puede insertar `''` en `last_kiss_date DATE`; puede fallar en PostgreSQL. Es ruta de comando de prueba. | Mantener visible como comportamiento defectuoso de test; reparar en implementación de test sin alterar datos funcionales. |
| F2-12 | **Media** | AFK, reminders y game/component state viven en memoria y se pierden tras reinicio; loop `cleanup_old_data` es no-op. | No añadir persistencia/jobs inventados como equivalencia; cualquier mejora requiere decisión separada. |
| F2-13 | **Resuelta** | Auditoría previa decía que faltaban Rust/cargo y linker; búsqueda no encontró Rust, pero el entorno ahora sí tiene toolchain. | Toolchain queda fuera de bloqueadores; la ausencia de crate Rust sí bloquea compile/parity. |
| F2-14 | **Alta** | Los cogs de `cogs_bot2/` importan los mismos `KissStore`, `HugStore`, `MarriageStore` e `InteractionBlockStore` de `utils/`. | Bot 2 permanece consumidor concurrente de seis tablas sociales; conservar `public`, pair key y semántica SQL. No tocar su código ni sus tablas exclusivas. |

---

## 1. Arquitectura aprobada vs. real

| Aspecto | Arquitectura aprobada | Estado real (Python) | Estado real (Rust) | Observaciones |
|---|---|---|---|---|
| Lenguaje / runtime | Rust stable + Tokio | Python 3.x, `discord.py` 2.6.4 | Existente en `/home/aron/Documents/rustbot` | Implementación Rust compilable y probada. |
| Framework Discord | Serenity + Poise | `discord.py` (commands + slash híbridos) | — | Migración requiere reescribir todos los cogs. |
| HTTP client | Reqwest | `aiohttp` + requests sync en helpers | — | Cambio de API y patrones de error. |
| Serialización | Serde | `discord.py` Embed/dict, JSON manual | — | Necesitar modelos Rust por dominio. |
| Persistencia | SQLx + PostgreSQL, migraciones versionadas | `psycopg2` sync con `run_in_executor` | — | Pool sync envuelto en async; riesgo de contención. |
| Migraciones | SQLx versionadas | Ninguna; schema gestionado manualmente | — | Requerirá extraer schema del dump. |
| Callbacks HTTP | Axum solo para Spotify | Sin servidor HTTP | — | Spotify requiere Axum. |
| Logging / tracing | Tracing estructurado | `logging` básico de Python | — | Cambio cultural y de observabilidad. |
| Errores | Thiserror + Anyhow | Excepciones Python, mensajes hardcodeados | — | Requerirá tipado de errores por dominio. |
| Configuración | Variables de entorno centralizadas | Mix: `config/bot1_config.py`, `config/config.py`, hardcoded | — | `OWNER_ID` y secretos deben migrar a env. |

---

## 2. Hallazgos por capa

### 2.1 Capa Discord

- **Entrypoint:** `main.py` inicia Python WestBot; `bot1_main.py` carga cogs. `main.py` comenta que Rust corre en proceso/repositorio separado, incompatible con el objetivo de un único monolito Rust como despliegue final.
- **Intents declarados:**
  - `GUILDS`, `GUILD_MESSAGES`, `DIRECT_MESSAGES`, `GUILD_MEMBERS`, `MESSAGE_CONTENT`; `GUILD_MODERATION` puede venir del default de discord.py y el listener lo necesita.
  - `GUILD_PRESENCES` **no está justificado** ni declarado; cumple con la arquitectura aprobada.
- **Comandos declarados:** 71 comandos individuales + 2 grupos raíz + 1 subgrupo Spotify + 30 hojas = 104 nodos/callbacks. El código no llama `tree.sync()` desde el entrypoint; no se puede afirmar que Slash esté publicado.
- **Aliases:** los decoradores híbridos declaran aliases de prefijo; Discord Slash no ofrece alias. Poise documenta también aliases como prefix-only.
- **Listeners:** 10 declarados. `on_member_join/remove` está implementado y cargado; el comentario en config que dice que no se usa es obsoleto.
- **Componentes:** 9 clases `View`, tres vistas temporales inline, más elementos dinámicos; 4 clases `Modal`. No hay registro persistente `add_view` ni recuperación tras restart.

**Recomendación:** Poise unifica prefix/slash donde el contrato lo permite, pero tests separados por modalidad. Usar nombres Slash canónicos y conservar aliases solo para `w.`; diferenciar cada grupo padre del subcomando hoja. El registro real se hace por HTTP y debe ser una acción explícita.

### 2.2 Capa de dominio

Los cogs de Python mezclan lógica de dominio, acceso a datos y presentación. La arquitectura aprobada propone separar en módulos internos:

- `basicos`, `ayuda`, `diversión`, `interacciones`, `relaciones`, `moderación`, `staff`, `recordatorios`, `privacidad`, `spotify`.

**Hallazgos:**

- `cogs/interacciones.py` mezcla 27 acciones sociales y 3 funciones de bloqueo. Se separan por submódulos internos, no crates.
- `cogs/casamiento.py`, `cogs/social.py` e interacciones comparten relaciones/besos/abrazos; deben coordinar por `RelationshipService`/`InteractionService` y repositorios, no duplicar reglas.
- `cogs/staff.py` contiene 12 subcomandos, listeners, reportes y tracking. Se divide en módulos internos de config/metrics/reports/Dyno dentro del único crate.

**Decisión:** un paquete/binario `rustbot` con módulos internos de dominio; no un crate publicado por dominio ni un `shared` genérico. Abstracciones solo en límites con responsabilidad real.

### 2.3 Capa de persistencia

**Tablas candidatas WestBot (18, citadas por código y dump):**

`channel_configs`, `command_usage`, `dyno_commands`, `hug_stats`, `interaction_blocks`, `kiss_recoveries`, `kiss_stats`, `marriage_recoveries`, `marriage_state`, `report_logs`, `spotify_oauth_state`, `spotify_tokens`, `spotify_whitelist`, `staff_config`, `staff_metrics`, `staff_reports`, `ticket_activity_logs`, `tickets`.

**Hallazgos:**

- El código Python usa `psycopg2.pool.ThreadedConnectionPool` sincrónico, llamado desde corutinas con `asyncio.to_thread`/executor. Rust no debe conservar esa capa ni bloquear Tokio.
- No hay migraciones versionadas; el schema se actualiza manualmente.
- Varios stores usan JSON en columnas `text` (`staff_config.value`, `channel_configs.limits`, etc.).
- `staff_config` es clave-valor y `tickets.participants`/límites de canal son JSON en TEXT; el primer corte debe preservar tipos y bytes/semántica.
- `StaffMetricsDB` hace SELECT-then-INSERT en `staff_metrics` sin unique `(user_id,date)`, así que concurrencia puede crear duplicados. No añadir índice sin inspeccionar/deduplicar datos.
- `KissStore` calcula contadores en aplicación antes del UPSERT; dos solicitudes concurrentes pueden sobrescribir incrementos. `record_recovery_use` también lee cuota y luego la escribe sin lock.
- `MarriageStore` valida antes de escribir y puede enviar resultados duplicados en operaciones concurrentes.
- Participantes de tickets están en columna TEXT con read-modify-write; hay riesgo de actualización perdida. `channel_id` no tiene unique constraint en dump, aunque se usa como clave lógica en queries.
- `spotify_oauth_state` se consume con SELECT y DELETE separados: dos requests pueden aceptar el mismo state concurrentemente. La afirmación histórica de consumo atómico es incorrecta.
- `report_logs` se crea y se borra al limpiar estadísticas, pero no se encontró ruta de inserción en WestBot actual.
- Los cogs de `cogs_bot2/` importan estos mismos stores para `marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats` e `interaction_blocks`. Bot 2 es consumidor concurrente de esas seis tablas; sus comandos exclusivos quedan fuera de alcance, pero el schema y el contrato de datos compartidos no se pueden mover ni romper.

**Recomendación:**

- Migrar a SQLx con pool async y migraciones versionadas.
- Mantener schema `public` en primera etapa Rust; no mover tablas a schemas nuevos ni transformar tipos. Cualquier cambio posterior requiere evidencia del schema vivo, pruebas de datos y aprobación.
- Crear repositorios por agregado (`MarriageRepository`, `SpotifyRepository`, etc.).
- Hacer SQL dinámico solo para identificadores desde una allowlist estática. Usar transacciones/row locks o advisory transaction locks para read-modify-write; no declarar uniqueness que el schema no tiene.
- Ejecutar migraciones versionadas fuera del arranque del bot. `CREATE TABLE IF NOT EXISTS` no reemplaza preflight estructural.

### 2.4 Capa de integraciones

| Integración | Estado Python | Estado Rust recomendado |
|---|---|---|
| GIFs (OtakuGIFs, Nekos.best, waifu.pics, Tenor) | Fallback triple en `utils/nekosapi_handler.py` | Módulo `integrations::gifs` con fallback y límites; sin circuit breaker salvo necesidad medida |
| Spotify Web API | OAuth manual + `aiohttp` | `reqwest` + Axum callback + token store |
| Discord CDN | URLs construidas manualmente | Helpers tipados para avatares/banners |

**Decisión:** clientes concretos de aplicación; traits solo en límites que realmente se mockean (proveedores GIF/Spotify si los tests lo requieren), no un trait por cada módulo/servicio.

### 2.5 Seguridad

- **Problema:** `OWNER_ID` hardcodeado (`901132193185820682`) en `cogs/casamiento.py` y `cogs/spotify.py`.
- **Crítico:** configuración contiene un valor literal con apariencia de API key como fallback (`config/bot1_config.py` y `config/config.py`). No se copia el valor a la documentación. Confirmar si es activo y revocarlo/rotarlo antes de usar.
- **Problema:** Comandos `test_*` permiten manipular estado de producción sin logs de auditoría.
- **Problema:** URLs de imágenes en reportes se descargan sin validación de protocolo ni tamaño (riesgo SSRF/límite).
- **Problema:** `utils/security.py` existe pero no se verifica su uso completo.
- **Problema:** el callback Spotify devuelve el detalle de excepción al navegador y no debe filtrar mensajes/payloads externos.

**Recomendación:**

- Variables de entorno para owners y coordinadores.
- Middleware de autorización en Poise (`checks`).
- Validación de URLs y tamaños antes de descargar.
- Logs de auditoría para comandos destructivos y owner-only.

---

## 3. Arquitectura definitiva propuesta (monolito modular)

```text
src/{main.rs,app.rs,config.rs}
src/discord/{events.rs,registration.rs,checks.rs,responses.rs,components.rs,
              commands/{help,basic,channel_config,fun,interactions,relationships,
                        moderation,staff,spotify}.rs}
src/domain/{interactions,relationships,staff,moderation,spotify,fun}.rs
src/services/{interactions,relationships,staff,moderation,spotify}.rs
src/integrations/{gifs,spotify}.rs
src/persistence/{pool,repositories}.rs
src/jobs/{reminders,spotify}.rs
src/http/spotify_callback.rs
migrations/*.sql
```

- **Comandos Discord:** adaptar contexto/argumentos/permisos y responder. No contienen SQL ni reglas de negocio.
- **Servicios:** casos de uso asíncronos; coordinan repositorios e integraciones, devuelven resultado de dominio.
- **Dominio:** tipos/invariantes puros, sin dependencias Serenity/Poise/SQLx/Reqwest.
- **Repositorios:** SQLx parametrizado, `&PgPool`, devuelve modelos de dominio/persistencia sin embeds.
- **Integraciones:** Reqwest `Client` compartido con límites/timeouts por proveedor; Axum montado en el mismo proceso solo para Spotify.
- **Jobs:** supervisor Tokio, cancelación y una instancia activa por proceso; el placeholder cleanup no se implementa como comportamiento sin decisión.
- **AppState/Poise Data:** contiene pool, clientes y servicios clonables vía `Arc`; no event bus, microservicios, CQRS ni crates de dominio.

### Contrato de errores

Errores de dominio/infraestructura tipados con `thiserror`; `anyhow` se limita a arranque/supervisión. Handler central Poise mapea error de prefijo, slash y componente a respuestas públicas por modalidad; `tracing` registra contexto redactado, nunca SQL/token/payload OAuth ni IDs privados innecesarios.

### Registro de comandos

- Una fuente Poise central. Prefix y Slash son capacidades independientes; alias solo afectan prefijo.
- Guild commands para pruebas; publicación global mediante sincronización explícita de release, nunca en cada reconnect.
- Snapshot serializado de raíces/opciones/alias prefix/permisos y comparación antes de escribir comandos remotos.
- Discord permite hasta 100 comandos globales `CHAT_INPUT`, hasta 25 opciones por comando y una profundidad de grupo como `/spotify whitelist add`; la raíz `/spotify whitelist` no se cuenta como comando top-level. Los seis `test_*` son `hide_in_help`, no una garantía de no registro; se debe decidir si el registry de producción los incluye.
- Poise 0.7.1 documenta aliases prefix-only. Su manifest oficial depende de Serenity 0.12.5 y requiere Rust 1.82; se verificó compatibilidad de esa pareja el 2026-11-14. Usar re-export de Serenity desde Poise y validar con compile CI.

### Persistencia, migraciones y pruebas

- Mantener `public` y el schema observado; 18 tablas candidatas, con schema vivo todavía no confirmado. No aplicar `docs/database/westbot-port/SQLX_MIGRATION_DESIGN.md` a esta migración.
- Migraciones SQLx inmutables, no destructivas y preflight; nunca corren al iniciar Discord. Fixture PostgreSQL aislado refleja constraints y tipos existentes; sin convertir `TEXT` JSON/timestamps o `INTEGER` ni agregar PK/unique/FK sin revisión de datos.
- SQL estático parametrizado con macros verificadas por CI contra el fixture; transacciones para cambios de estado; `DELETE RETURNING` para OAuth state. Locks donde hay conteo/lectura seguida de escritura y no existe constraint que serialice.
- Pruebas unitarias dominio, SQLx contra PostgreSQL temporal, HTTP mocks, snapshot árbol Slash y pruebas Gateway aisladas; nunca producción ni proveedores reales.
- Componentes se mantienen temporales si esa es la conducta Python; no añadir persistencia tras reinicio como si fuera paridad.

---

## 4. Riesgos arquitectónicos

| Riesgo | Severidad | Mitigación |
|---|---|---|
| Clave API literal no confirmada/rotada | Crítica | Confirmar propietario y rotar si es credencial activa antes de publicar. |
| Schema real/backup no verificados | Crítica para cambios de datos | Mantener `public`; no migrar filas ni tocar producción hasta restore aislado y aprobación. |
| Registro Slash no confirmado en Python | Alta | Snapshot del árbol y pruebas en guild/token separado; no afirmar equivalencia por decorador. |
| Read-modify-write concurrente | Alta | SQL transaccional, actualización atómica y pruebas bajo concurrencia. |
| Métodos de alias prefix frente a Slash | Alta de paridad | Documentar diferencias; solo crear nuevos Slash si se autoriza. |
| Paridad visual de imágenes | Media | Definir assets y golden tests. |
| Intents privilegiados | Alta operativa | Confirmar Portal y probar `GUILD_MEMBERS`/`MESSAGE_CONTENT` por separado. |

---

## 5. Recomendaciones inmediatas

1. Mantener Cheese Studio fuera del código Rust; conservar las seis tablas sociales compartidas y no moverlas.
2. Crear paquete Rust único con CI; toolchain ya disponible.
3. Confirmar/rotar clave de API y fijar configuración secreta obligatoria sin defaults.
4. Levantar PostgreSQL aislado desde fixture validado; no usar DB real.
5. Hacer prueba transaccional/concurrente de repositorios desde su primer commit.
6. Confirmar registro Slash actual en entorno aislado antes de definir el contrato de equivalencia.
7. Mantener intents `GUILD_MEMBERS` y `MESSAGE_CONTENT` mientras sus comportamientos confirmados existan; no pedir presences/reactions.

### Fuentes oficiales consultadas el 2026-11-14

- [Poise 0.7.1 command macro](https://docs.rs/poise/0.7.1/poise/macros/attr.command.html): aliases son solo prefijo; versión requiere Rust 1.82.
- [Poise 0.7.1 Cargo.toml](https://raw.githubusercontent.com/serenity-rs/poise/current/Cargo.toml): Serenity 0.12.5.
- [Discord Application Commands](https://discord.com/developers/docs/interactions/application-commands): HTTP registration, 100 comandos globales CHAT_INPUT, 25 opciones, límites de grupos/subcomandos.
- [Discord Gateway Events](https://docs.discord.com/developers/events/gateway-events): intents `GUILD_MEMBERS`, `GUILD_MODERATION` y eventos.

---

## 6. Documentos relacionados

- `docs/architecture/SYSTEM_DESIGN.md`
- `docs/architecture/westbot-port/DISCORD_DESIGN.md`
- `docs/architecture/DATA_DESIGN.md`
- `docs/architecture/westbot-port/INTEGRATIONS_DESIGN.md`
- `docs/architecture/westbot-port/INTENTS_AUDIT.md`
- `docs/architecture/westbot-port/TECHNICAL_DECISIONS.md`
- `docs/audit/ARCHITECTURE.md`
- `docs/audit/API_INTEGRATIONS.md`
- `docs/migration/MIGRATION_MASTER_PLAN.md`
- `docs/migration/MIGRATION_BLOCKERS.md`

**Aprobación:** la propuesta técnica de monolito modular queda definida, pero la arquitectura continúa **NO APROBADA PARA CORTE** hasta cerrar los bloqueadores críticos listados en este documento y `docs/migration/MIGRATION_BLOCKERS.md`.