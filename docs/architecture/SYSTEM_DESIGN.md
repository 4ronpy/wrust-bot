# Diseño del sistema — WestBot

## Objetivo

WestBot es el bot principal de Discord implementado en Python. Conserva las funcionalidades verificables del Bot 1: comandos básicos/ayuda, diversión, interacciones y bloqueos, relaciones, moderación, staff/métricas/reportes, tracking Dyno, recordatorios, Spotify/OAuth, configuración por canal, privacidad y proveedores GIF/imagen.

RustBot (Bot 2) se ha separado a un repositorio y dyno independiente. WestBot no contiene scaffold Rust ni supervisor híbrido.

## Flujo de ejecución

```text
main.py
 ├─ carga configuración desde config/bot1_config.py
 ├─ construye WestBot1 (discord.py)
 ├─ carga extensiones desde cogs/
 ├─ inicia listeners de eventos y tareas programadas
 └─ inicia sesión de Gateway con intents aprobados
```

Cada comando es una capa delgada dentro de un cog: extrae y valida entrada → llama a helpers/stores → transforma resultado a respuesta Discord.

## Ejecución en Heroku

`Procfile` inicia un único proceso worker:

```text
worker: python main.py
```

`main.py` ejecuta únicamente `start_bot1()` desde `bot1_main.py`. No inicia Bot 2; ese rol corresponde a RustBot en su propio dyno.

WestBot utiliza `DISCORD_TOKEN_BOT1` (con fallback a `DISCORD_TOKEN` en la configuración). RustBot utiliza su propio token; nunca se reutiliza el mismo token para ambos procesos.

## Arquitectura de despliegue

```text
Heroku
├── dyno worker: WestBot (Python)
│   └── Procfile: python main.py
└── dyno worker: RustBot (Rust)
    └── Procfile: ./target/release/rustbot

PostgreSQL compartida
├── bot1  → tablas exclusivas de WestBot
├── bot2  → tablas exclusivas de RustBot
└── shared → matrimonios e interacciones (6 tablas)
```

La separación de datos mediante schemas (`bot1`, `bot2`, `shared`) está diseñada pero pendiente de migración y validación.

## PostgreSQL compartido

Ambos dynos leen `DATABASE_URL` desde su configuración y se conectan a la misma instancia PostgreSQL. WestBot accede a:

- Schema `bot1` para sus tablas exclusivas.
- Schema `shared` para matrimonios e interacciones.

No accede al schema `bot2` de RustBot.

Hasta que se ejecuten las migraciones de separación de schemas, WestBot continúa usando el schema `public`. Ver `docs/database/westbot-port/SQLX_MIGRATION_DESIGN.md` para el plan de migración.

## Capas Python

- `config`: configuración, intents y constantes.
- `cogs`: comandos, eventos y componentes Discord.
- `utils`: helpers, stores de persistencia y clientes de integración.
- `message_builder`: composición de imágenes de bienvenida.

## Estado y persistencia

- La autoridad de datos es PostgreSQL.
- Los stores (`utils/*_store.py`) usan el pool compartido de `utils/db.py`.
- No se cachea estado de negocio en memoria entre interacciones; los componentes persistentes se reconstruyen desde el payload de interacción y se validan contra PostgreSQL.

## Tareas programadas

WestBot ejecuta tareas asyncio propias:

- `cogs/eventos.py:check_ignored_reminders`
- `cogs/social.py:kiss_reminder_loop`
- `cogs/staff.py:cleanup_old_data`

Estas tareas deben permanecer únicas: RustBot no las ejecuta.

## Errores y logging

- Errores se registran mediante `print` y trazas estándar.
- No se registran tokens, códigos OAuth ni contenido privado.
- `4013`/`4014` de Gateway indican configuración incorrecta de intents y detienen el proceso.

## Apagado

El proceso principal maneja SIGTERM/SIGINT, cancela tareas asyncio y cierra la conexión de Gateway antes de salir.
