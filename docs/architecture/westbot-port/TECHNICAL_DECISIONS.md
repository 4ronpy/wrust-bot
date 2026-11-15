# Decisiones técnicas — WestBot Rust

Fecha: 2026-11-02. Alcance: únicamente WestBot (`cogs/`); Cheese Studio queda excluido.

## Decisiones aprobadas para diseño

| ID | Decisión | Motivo | Estado |
|---|---|---|---|
| TD-001 | Una aplicación, un token, un cliente Discord | El objetivo explícito elimina Cheese Studio y evita duplicación de Gateway | DECIDED |
| TD-002 | Monolito modular asíncrono | El dominio es uno y no justifica microservicios | DECIDED |
| TD-003 | Serenity + Poise | Serenity cubre Gateway/REST; Poise permite definir acciones prefix y/o slash, grupos y parsing. Aliases aplican solo a prefijo, no a Slash. | DECIDED; API verificada contra Poise 0.7.1 / Serenity 0.12.5 el 2026-11-14 |
| TD-004 | Conservar `w.` temporalmente | Es comportamiento visible de WestBot y requiere `MESSAGE_CONTENT` | DECIDED |
| TD-005 | Conservar `MESSAGE_CONTENT` solo mientras existan prefijo y listeners de contenido | Paridad con AFK, staff/Dyno, recordatorios y respuestas | DECIDED; justificar/revisar anualmente |
| TD-006 | Conservar `GUILD_MEMBERS` | `on_member_join` y `on_member_remove` publican bienvenida/despedida reales | DECIDED |
| TD-007 | No solicitar `GUILD_PRESENCES` | No se lee presencia de otros usuarios | DECIDED |
| TD-008 | Solicitar `GUILD_MODERATION` únicamente para ban events | Es estándar; no sustituye permisos de servidor | DECIDED |
| TD-009 | SQLx + migraciones versionadas PostgreSQL | Reemplaza pool bloqueante y schema implícito | DECIDED |
| TD-010 | Reqwest compartido con políticas por proveedor | Conserva HTTP async, timeouts y límites en un único cliente | DECIDED |
| TD-011 | Axum solo para callback Spotify/health | No se añade servidor web general | DECIDED |
| TD-012 | `tracing` + `tracing-subscriber`; `thiserror` en dominios y `anyhow` en frontera | Logs estructurados y errores tipados sin sobreingeniería | DECIDED |
| TD-013 | No portar comandos declarados sin validación | `cogs/interacciones.py` ya parsea tras corregir el texto concatenado; la documentación histórica aún contiene funciones inexistentes | DECIDED |
| TD-014 | Buildpack de terceros `emk/rust` + `heroku/python` | Era una propuesta para conservar runtime Python junto a Rust y no forma parte de la arquitectura objetivo de un único monolito Rust | **SUSPENDIDA**; no aplicar a esta migración sin decisión de despliegue separada |
| TD-015 | Un paquete/binario Rust `rustbot` con módulos internos | Conserva el monolito modular acordado sin fragmentar los dominios en crates desplegables | DECIDED para diseño; corte no aprobado |
| TD-016 | Mantener tablas WestBot en schema `public` en primer corte | Evita movimiento y cambio de resolución; seis tablas sociales son compartidas con los stores Python de Bot2; 18 tablas candidatas deben compararse con schema vivo | DECIDED como estrategia inicial, no como autorización de producción |
| TD-017 | Un solo proceso Rust y un `PgPool`/cliente Reqwest por proceso | Evita supervisor Python, microservicios y duplicación de Gateway | DECIDED para arquitectura objetivo |
| TD-018 | Slash global sync explícito de release; guild sync en pruebas | Registro HTTP es distinto del Gateway y no debe mutar comandos en cada arranque | DECIDED para estrategia, sujeto a snapshot de comandos |

## Decisiones pendientes

- Confirmar con el propietario las respuestas funcionales exactas de bienvenida/despedida; en el código cargado actual sí están implementadas y requieren `GUILD_MEMBERS`.
- Confirmar el contrato funcional de las 30 interacciones sociales antes de pruebas de paridad runtime.
- Confirmar si `w.` debe mantenerse indefinidamente o tener deprecación documentada después de una transición slash.
- Medir usuarios accesibles y estado actual de aprobación de intents en Developer Portal.
- Fijar versiones en `Cargo.lock` durante la fase de implementación, no en esta fase.
- Confirmar si el valor literal de API key en configuración es real; rotarlo si corresponde y eliminar cualquier fallback.
- Obtener y restaurar un schema real/anónimo en PostgreSQL aislado; no ejecutar el plan histórico de separación de schemas.
- Capturar árbol Slash Python en staging: `bot1_main.py` no muestra `tree.sync()`.
- Resolver si los 6 comandos `test_*` se exponen en el registry de producción; `hidden=True` solo se refiere a help.

## Verificación de compatibilidad Serenity/Poise

Docs.rs 0.7.1 y el `Cargo.toml` oficial consultados el 2026-11-14: Poise 0.7.1 declara `rust-version = 1.82.0` y depende de Serenity 0.12.5. El entorno de auditoría tiene Rust 1.96.0. Usar `poise::serenity_prelude` para no incorporar una versión Serenity independiente; confirmar el build real al crear el crate.
