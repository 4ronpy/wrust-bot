# Arquitectura actual

> **AVISO DE VIGENCIA Y ALCANCE.** Este documento describe una configuración histórica de dos bots y contiene conclusiones estáticas ya desactualizadas. Para la revisión Fase 2 de WestBot usar `docs/audit/ARCHITECTURE_REVIEW.md`: `main.py` actual inicia Bot 1, `cogs/interacciones.py` parsea, no hay `tree.sync()` visible en `bot1_main.py`, y la migración Rust debe ser un único monolito modular, sin incluir Cheese Studio.

## Resumen

Python 3.11.11 declarado en `runtime.txt`; el entorno que generó artefactos también contiene bytecode de Python 3.13/3.14, lo que indica deriva local. La librería Discord es `discord.py==2.6.4`. La arquitectura es monolítica modular por cogs, con dos instancias `commands.Bot` en el mismo proceso.

## Flujo de arranque

`Procfile` ejecuta `python bot.py` → `asyncio.run(main())` → crea `start_bot1()` y `start_bot2()` en paralelo → cada bot construye intents, prefijo y `help_command=None` → Discord.py llama `setup_hook()` → carga extensiones desde la lista de configuración → los cogs inicializan stores, Views/tareas y, en Spotify, un `aiohttp` ClientSession → `bot.start(token)` mantiene la conexión Gateway.

Los errores de carga de extensión se imprimen y el bucle continúa. `asyncio.gather(..., return_exceptions=True)` evita que una excepción termine necesariamente el otro bot, pero también puede ocultar fallos de arranque. No hay logger estructurado: se usa `print`, con excepciones impresas y trazas puntuales.

## Capas y comunicación

1. **Entrada Discord:** Gateway, eventos, mensajes, slash commands e interacciones.
2. **Cogs:** comportamiento de dominio y presentación de embeds/respuestas; llaman a otros cogs mediante `get_cog` para comprobar configuración de canal.
3. **Utilidades/stores:** operaciones de PostgreSQL síncronas ejecutadas con `asyncio.to_thread` en varios stores; pool global `ThreadedConnectionPool` de 2–10 conexiones.
4. **Integraciones HTTP:** `aiohttp` para Spotify, imágenes y GIFs; Pillow/BytesIO para imágenes.
5. **Persistencia:** PostgreSQL por `DATABASE_URL` con `sslmode=require`; quedan SQLite y archivos JSON/temporales como legado o artefactos.

## Configuración

`python-dotenv` carga `.env`. Variables identificadas (valores omitidos): `DISCORD_TOKEN`, `DISCORD_TOKEN_BOT1`, `DISCORD_TOKEN_BOT2`, `TENOR_API_KEY`, `TENOR_API_KEY_BOT2`, `DATABASE_URL`, variables `SPOTIFY_*`, `PORT`, `DYNO`, `PRIVACY_POLICY_URL`. Hay un valor de fallback de API key embebido en dos configuraciones: se considera un riesgo y no se reproduce aquí.

Bot 1 usa `w.` y fallback al token común; Bot 2 usa `!`. El prefijo también acepta menciones. Las listas de cogs son explícitas y diferentes.

## Asincronía y tareas

Discord.py es asyncio. HTTP usa `aiohttp`; SQL bloqueante se desplaza a hilos en varios stores, pero el pool/uso debe auditarse antes de migrar. Tareas: recordatorios cada 30 min (Bot 1), tarea diaria de social/staff, expiración de pre-bans cada 5 min (Bot 2), y callback web opcional de Spotify. Hay sesiones HTTP compartidas en GIFs/Spotify, pero otras funciones crean sesiones por operación.

## Intents y Discord

Ambos parten de `Intents.default()`. Configuran `guilds`, `messages`, `dm_messages`, `reactions`, `members` y `message_content`; Bot 2 fuerza `message_content=True` antes de aplicar su configuración. `members` y `message_content` son privilegiados y deben habilitarse en Developer Portal además del código.

- `MESSAGE_CONTENT`: necesario para que los comandos por prefijo (`w.`/`!`) sean parseados y para listeners que inspeccionan contenido, menciones y comandos de Dyno.
- `GUILD_MEMBERS`: necesario para los listeners WestBot `on_member_join`/`on_member_remove`; `on_member_ban` usa `GUILD_MODERATION`.
- `GUILD_PRESENCES`: no configurado ni usado; cambiar presencia del propio bot no lo requiere.
- Slash commands/interactions no requieren `MESSAGE_CONTENT`, pero sí sincronización/registro y permisos adecuados.

Conservar ambos modos exige mantener `message_content` habilitado para cada bot que use prefijo. Si se retira ese intent por política, deben conservarse los slash y eliminarse o sustituirse los prefijos por interacciones; no existe un bypass legítimo de la restricción. Esto es una limitación de Discord, no de `discord.py`. La limitación específica de la librería es el registro/sincronización de híbridos y la necesidad de adaptar `Context` frente a `Interaction`.

## Errores y seguridad

Bot 2 maneja `CheckFailure`, `CommandNotFound` y el resto con `print`. Bot 1 delega en `cogs/eventos.py` para cooldown, permisos, argumentos y errores genéricos; también tiene `utils/security.py`. No se observó logging con niveles, redacción de secretos, tracing ni health check general. Spotify sí ofrece `/health` solo si habilita servidor web.

## Persistencia

Tablas detectadas: `staff_metrics`, `dyno_commands`, `tickets`, `staff_reports`, `staff_config`, `report_logs`, `ticket_activity_logs`, `guild_config`, `cases`, `appeals`, `prebans`, `marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats`, `interaction_blocks`, `spotify_tokens`, `spotify_oauth_state`, `spotify_whitelist`, `ticket_panels`, `ticket_config`, `ticket_panel_config`, `suggestion_config`. Las tablas se crean desde código con `CREATE TABLE IF NOT EXISTS`; no hay sistema versionado de migraciones.

## Inconsistencias relevantes

- La afirmación histórica de que `cogs/interacciones.py` falla el parseo por carácter Unicode en línea 17 está obsoleta; el working tree revisado en Fase 2 parsea. Runtime/paridad social aún no están verificados.
- Los documentos de moderación describen archivos que no están en el árbol y un modelo SQLite/PostgreSQL más amplio que el código actual.
- La documentación dice sync slash y producción, pero no se encontró en los dos main una llamada explícita a `tree.sync()`; debe verificarse el comportamiento real de discord.py/cogs y del despliegue.
- Hay código legado no cargado (`message (1).txt`, `message_builder.py`) y SQLite presentes.
