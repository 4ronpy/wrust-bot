# Roadmap de migración de WestBot

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

Orden recomendado por dependencias. Cada fase debe cerrar sus criterios antes de avanzar; ninguna fase implica implementación realizada.

## M0 — Baseline y controles

- **IDs:** WB-001, WB-003, WB-040, WB-041.
- **Python referencia:** `bot1_main.py`, `config/bot1_config.py`, `config/config.py`, `utils/db.py`.
- **Rust previsto:** configuración tipada, `AppState`, error global, tracing, manejo de señales, tabla de inventario de comandos y feature flags de intents.
- **Dependencias:** ninguna.
- **Riesgos:** fijar comportamiento de una fuente que no arranca completamente; exponer secretos.
- **Pruebas/aceptación:** inventario de nombres/aliases reproducible; configuración falla sin secretos; logs no contienen tokens; bits de intent explícitos; `4013/4014` se clasifican correctamente.

## M1 — Cliente Discord, comandos y componentes base

- **IDs:** WB-002, WB-003, WB-004, WB-005, WB-039, WB-042.
- **Python:** `bot1_main.py`, `cogs/ayuda.py`, `utils/helpers.py`, `utils/security.py`.
- **Rust:** Serenity client, Poise framework, registro central, response adapter slash/prefix, checks, cooldowns, help View temporal y privacy command.
- **Dependencias:** M0.
- **Riesgos:** grupos/aliases distintos (aliases son prefijo solamente), límites de comandos, defer/ephemeral y sincronización global explícita. El entrypoint Python no muestra `tree.sync()`.
- **Pruebas:** snapshots del árbol; slash y `w.` con argumentos; permisos/cooldowns; botones y timeout; registro guild de desarrollo.
- **Aceptación:** misma lista de comandos WestBot, mismos aliases y respuestas equivalentes sin incluir comandos Cheese.

## M2 — PostgreSQL y repositorios

- **IDs:** WB-038.
- **Python:** `utils/db.py`, `utils/*_store.py`, `cogs/channel_config.py`, `utils/staff_metrics.py`.
- **Rust:** SQLx `PgPool`, modelos, repositorios por dominio, migraciones versionadas y transacciones.
- **Dependencias:** M0; requiere schema aprobado antes de ejecutar.
- **Riesgos:** datos reales distintos del dump; timestamps TEXT/DATE; falta de FK; doble escritura; seis stores sociales también son consumidos por Bot 2 Python.
- **Pruebas:** PostgreSQL efímero con schema fixture, queries de lectura/escritura, rollback, concurrencia, datos legacy de bloqueos simulados.
- **Aceptación:** queries verificadas contra schema fixture, idempotencia de migraciones, compatibilidad de las seis tablas compartidas y ninguna escritura en DB real durante pruebas. Mantener `public`; no ejecutar la estrategia histórica de mover schemas.

## M3 — Básicos, configuración de canal y juegos

- **IDs:** WB-006–WB-013, WB-019.
- **Python:** `cogs/basicos.py`, `cogs/channel_config.py`, `cogs/diversion.py`, `utils/nekosapi_handler.py`.
- **Rust:** servicios puros de juegos, repositorio de canal, cliente GIF, renderizador de imágenes aislado.
- **Dependencias:** M1 y M2; M3 puede usar mocks de integración.
- **Riesgos:** azar no reproducible en tests, embeds/imágenes diferentes, límites almacenados como TEXT JSON.
- **Pruebas:** property/unit tests de juegos; fixtures JSON GIF; fallback por status/timeout/JSON inválido; permisos Manage Channels; golden tests de embeds.
- **Aceptación:** comportamiento de entradas válidas/ inválidas, cooldowns y fallback coinciden; no se llama red en unit tests.

## M4 — Relaciones e interacciones sociales

- **IDs:** WB-014–WB-022.
- **Python:** `cogs/interacciones.py`, `cogs/casamiento.py`, `cogs/social.py`, stores de hug/kiss/marriage/block.
- **Rust:** `InteractionService`, `RelationshipService`, repositorios SQLx, componentes temporales equivalentes a Python y GIF resolver.
- **Dependencias:** M1–M3 y contrato social compartido con Bot 2 (`pair_key`, tipos, columnas y semántica de stores).
- **Riesgos:** el módulo Python actual parsea, pero runtime sigue sin verificar; autorización del destinatario; pair keys; rachas/fechas; estado de botón en memoria se pierde tras reinicio.
- **Pruebas:** compilar el módulo Python recuperado; tabla de casos de bloqueo; racha días 0/1/salto; unlock a 15; divorcio; recuperación mensual 3; callbacks solo por usuario objetivo.
- **Aceptación:** solo tras comparar cada comando social y sus respuestas/Views con baseline recuperado. Esta fase es bloqueante para declarar paridad.

## M5 — Moderación WestBot

- **IDs:** WB-023–WB-025, WB-032.
- **Python:** `cogs/moderacion.py`, `cogs/eventos.py`.
- **Rust:** checks de jerarquía, adaptador de permisos Discord, servicios clear/timeout/untimeout/adwarn, listener ban.
- **Dependencias:** M1 y M2; no importar `modlog_store` de Cheese.
- **Riesgos:** permisos Discord vs intents, bulk delete, roles superiores, errores de acción parcial.
- **Pruebas:** matriz owner/bot/self/role superior; permisos bot insuficientes; timeout boundaries; ban event; `GUILD_MODERATION` sin `GUILD_MEMBERS` como prueba separada.
- **Aceptación:** mismas denegaciones, acciones y embeds; ninguna acción ejecutada si falla jerarquía/check.

## M6 — Staff, reportes y tracking

- **IDs:** WB-026–WB-030.
- **Python:** `cogs/staff.py`, `cogs/eventos.py`, `utils/staff_metrics.py`.
- **Rust:** tracking pipeline, parser Dyno, report service, metrics repository, config service, Views de confirmación.
- **Dependencias:** M2, M5 y `MESSAGE_CONTENT` habilitado.
- **Riesgos:** captura de contenido/attachments sensibles, rate de mensajes, duplicados por `_should_log`, reportes vinculados a reminders.
- **Pruebas:** mensajes fuera/dentro de canales configurados; staff/no staff; prefijo Dyno y comandos no reportables; reply con attachment y usuario/canal incorrectos; limpieza transaccional.
- **Aceptación:** no se persiste mensaje fuera del contrato; conteos y estados de reportes coinciden; logs redaccionados.

## M7 — Recordatorios y jobs

- **IDs:** WB-030, WB-042.
- **Python:** `cogs/eventos.py`, `cogs/staff.py`.
- **Rust:** scheduler Tokio supervisado, cancelación y pending reminders en memoria para paridad inicial (se pierden tras reinicio igual que Python); cualquier persistencia nueva requiere aprobación separada.
- **Dependencias:** M2 y M6.
- **Riesgos:** pérdida de pending al reiniciar es comportamiento actual; impedir ejecución doble dentro del proceso, fechas UTC/local, tareas huérfanas.
- **Pruebas:** fake clock; >2 h ignorado; reply antes/después; cancelación; reinicio; una sola ejecución por reminder.
- **Aceptación:** tareas observables, cancelables y sin duplicar logs ni reportes.

## M8 — Spotify OAuth y reproducción

- **IDs:** WB-033–WB-037.
- **Python:** `cogs/spotify.py`, `utils/spotify_store.py`.
- **Rust:** Reqwest Spotify client, Axum callback, state service, token repository cifrado, commands.
- **Dependencias:** M1, M2, seguridad de M0; callback debe diseñarse antes de commands connect/complete.
- **Riesgos:** state replay, redirect mismatch, refresh token, 401/429, secretos y permisos owner/whitelist.
- **Pruebas:** OAuth con proveedor mock; state válido/expirado/repetido/usuario distinto; refresh; 401/429/5xx; caché TTL; endpoints playback.
- **Aceptación:** ningún token en respuesta/log; state atómico; mismas rutas, scopes, parámetros y mensajes funcionales.

## M9 — Endurecimiento y transición

- **IDs:** todos, especialmente WB-039–WB-042.
- **Dependencias:** M1–M8.
- **Acciones:** pruebas de paridad completas, backup/restore, observabilidad, carga, runbook, rollback y decisión de apagado Python.
- **Aceptación:** checklist de `TESTING_STRATEGY.md` al 100%; una sola instancia activa; aprobación explícita para Fase 4/producción.