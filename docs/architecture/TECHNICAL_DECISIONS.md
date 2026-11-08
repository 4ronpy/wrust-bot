# Decisiones técnicas — RustBot

Fecha: 2026-11-08. Alcance: RustBot, el segundo bot de Discord migrado progresivamente a Rust. WestBot (Python) permanece en su propio repositorio y no forma parte de este proyecto.

## Decisiones aprobadas para diseño

| ID | Decisión | Motivo | Estado |
|---|---|---|---|
| TD-001 | Una aplicación, un token, un cliente Discord | RustBot es un proceso independiente; no comparte Gateway con WestBot | DECIDED |
| TD-002 | Monolito modular asíncrono | El dominio es uno y no justifica microservicios | DECIDED |
| TD-003 | Serenity + Poise | Serenity cubre Gateway/REST; Poise ofrece slash commands, grupos, checks y cooldowns | DECIDED; validar API al implementar |
| TD-004 | Sin prefijo heredado de WestBot | RustBot no usa `w.`; sus comandos se registran según su propio contrato | DECIDED |
| TD-005 | `MESSAGE_CONTENT` solo si se implementa prefijo o listeners de contenido | Se solicitará únicamente si un módulo lo justifica; no se asume por defecto | PENDING |
| TD-006 | `GUILD_MEMBERS` solo si un módulo lo requiere | Bienvenida/despedida no está definida para RustBot en esta fase | PENDING |
| TD-007 | No solicitar `GUILD_PRESENCES` | No se lee presencia de otros usuarios | DECIDED |
| TD-008 | `GUILD_MODERATION` solo si se implementan eventos de ban/warn | Es estándar; no sustituye permisos de servidor | PENDING |
| TD-009 | SQLx + migraciones versionadas PostgreSQL | Reemplaza pool bloqueante y schema implícito; schema `bot2` para tablas propias, `shared` para tablas compartidas | DECIDED |
| TD-010 | Reqwest compartido con políticas por proveedor | Conserva HTTP async, timeouts y límites en un único cliente | DECIDED |
| TD-011 | Axum solo para callback Spotify/health si aplica | No se añade servidor web general; Spotify es exclusivo de WestBot a menos que se decida lo contrario | DECIDED |
| TD-012 | `tracing` + `tracing-subscriber`; `thiserror` en dominios y `anyhow` en frontera | Logs estructurados y errores tipados sin sobreingeniería | DECIDED |
| TD-013 | No portar comandos sin validación | Cada comando requiere contrato funcional, tests y paridad antes de registrarse | DECIDED |
| TD-014 | Buildpack `emk/rust` para compilar en Heroku | Buildpack de terceros documentado y probado por la comunidad; el dyno es únicamente Rust | DECIDED; verificar compatibilidad con la stack activa antes del primer despliegue |

## Decisiones pendientes

- Definir el prefijo o modalidad de comandos de RustBot (slash únicamente, slash + prefijo, etc.).
- Confirmar el contrato funcional de los módulos compartidos (interacciones y matrimonios) antes de pruebas de paridad.
- Medir usuarios accesibles y estado actual de aprobación de intents en Developer Portal.
- Fijar versiones en `Cargo.lock` durante la fase de implementación, no en esta fase.
- Decidir si RustBot reimplementará funcionalidades de Cheese Studio o solo las que correspondan al segundo bot.
