# Evaluación de migrabilidad

> **AVISO DE VIGENCIA Y ALCANCE.** Este assessment es una instantánea histórica que mezcla Bot 1 y Bot 2 y afirma que `cogs/interacciones.py` no compila. No es la línea base de la migración actual, que cubre solo WestBot. La Fase 2 verificó que ese módulo parsea, que no hay vistas persistentes registradas en WestBot y que el Rust no está en este repositorio. Usar `docs/audit/ARCHITECTURE_REVIEW.md` y `docs/migration/MIGRATION_MASTER_PLAN.md` como autoridad vigente.

## Dictamen

Migración de dificultad **alta**: WestBot declara 104 nodos/callbacks de comando, 10 listeners, estado temporal de componentes, moderación con jerarquía Discord, OAuth/callback HTTP, tareas y PostgreSQL. La paridad debe definirse por modalidad; la publicación de comandos Slash del Python no está confirmada.

## Clasificación

### Transferencia directa (con adaptación de tipos)

- Prefijos, aliases, respuestas y embeds.
- Juegos deterministas/aleatorios sin estado externo.
- Cooldowns y validaciones simples.
- Enlaces de Instagram y assets estáticos.
- Stores SQL si primero se congelan esquemas y migraciones.

### Rediseño necesario

- Carga de cogs: reemplazar por módulos/handlers explícitos y registro centralizado.
- Contexto híbrido: separar comandos slash y prefijo o abstraer respuesta para no perder ephemeral/defer/followup.
- Componentes temporales de WestBot: no se encontró registro de Views persistentes ni recuperación tras reinicio. Los paneles persistentes de tickets/sugerencias pertenecen a Cheese Studio y quedan fuera del alcance.
- Pool bloqueante psycopg2 y creación de schema; usar SQLx async y migraciones versionadas.
- Arquitectura objetivo: un proceso/cliente/token Rust para WestBot; los dos bots/configuración Bot 2 son fuera de alcance.
- Servidor callback Spotify y estado OAuth: integrar con Tokio/hyper/axum y almacenamiento transaccional.
- Tareas `tasks.loop`: supervisión, cancelación y backoff explícitos.

### Complejidad alta / riesgo de paridad

- Moderación: permisos, jerarquía de roles, pre-ban, apelaciones DM, casos y expiración.
- Staff: detección de mensajes Dyno, reportes, recordatorios, métricas y configuración.
- Spotify OAuth y refresh de tokens.
- Tickets: permisos overwrites, categorías adicionales, panel persistente y estado por canal.
- Generación de imágenes Pillow, fuentes disponibles y limpieza de temporales.
- `cogs/interacciones.py`: el working tree actual parsea; falta comprobar comportamiento runtime y contrato exacto antes de migrar.

## Evaluación del stack Rust

| Componente | Evaluación |
|---|---|
| Serenity | Candidato para Gateway, modelos Discord, comandos e interacciones. Verificar versión y soporte exacto de modals/components, slash sync, intents y dos clientes antes de fijar dependencia. |
| Poise | Útil para ergonomía de comandos/checks/cooldowns sobre Serenity; evaluar si cubre todos los híbridos, grupos y respuestas deferred sin abstraer demasiado. No es obligatorio. |
| Tokio | Necesario para runtime async, tareas, HTTP y coordinación de ambos bots. |
| Reqwest | Candidato para APIs GIF, imágenes y Spotify; configurar timeouts, headers, JSON y límites de tamaño. |
| Serde | Necesario para contratos JSON de GIF/Spotify/configuración. Usar structs tolerantes donde el proveedor sea inestable. |
| SQLx | Candidato para PostgreSQL async, queries verificables y migraciones. Confirmar compatibilidad con esquema existente antes de activar `offline`/compile-time checking. |
| Pillow equivalente | `image`/`imageproc`/`rusttype` o `ab_glyph`; no asumir equivalencia visual: comparar píxel/formatos/fuentes. |

No se seleccionan versiones: deben verificarse en fase de diseño, junto con MSRV, soporte de Serenity/Poise y compatibilidad de PostgreSQL.

## Riesgos técnicos

1. Pérdida de comandos por confundir declaraciones fuente con comandos registrados; especialmente grupos Spotify/Tickets.
2. Pérdida de compatibilidad por eliminar `MESSAGE_CONTENT` o no habilitar privilegios en Developer Portal.
3. Divergencia entre Bot 1 y Bot 2 por duplicación de cogs.
4. Datos incompatibles: stores sin migraciones versionadas y SQLite binario no inspeccionado.
5. El estado temporal de componentes se pierde tras reinicio; preservar ese comportamiento salvo aprobación de persistencia nueva.
6. OAuth: exposición de code/state, redirect URI incorrecto o refresh token inválido.
7. Bloqueo del event loop al trasladar mal operaciones SQL, Pillow o descargas.
8. Permisos/jerarquía de moderación y canales mal replicados.
9. Proveedores GIF/Spotify con cambios, 429 y respuestas incompletas.
10. Secretos embebidos, logs con excepciones y URLs de usuario sin política de tamaño/SSRF.
11. Documentación histórica que declara funciones no presentes.
12. La disponibilidad Slash no está confirmada: el entrypoint no muestra `tree.sync()`; las declaraciones no prueban árbol remoto.

## Plan de pruebas requerido

- Pruebas estáticas: parseo/compilación, inventario automatizado de comandos, aliases y permisos.
- Tests unitarios de cooldowns, selección de GIF/fallback, normalización de pareja, parseo de estados OAuth y serialización JSON.
- Tests de stores contra PostgreSQL temporal: schema, concurrencia, rollback, migración desde datos existentes.
- Contract tests HTTP simulados para cada endpoint y status 200/401/403/404/429/5xx/timeout.
- Tests de Gateway con intents mínimos justificados; verificar prefijo, menciones, Slash, contexto DM solo donde esté confirmado, join/ban.
- Tests de interacción: defer, ephemeral, botón, select, modal, timeout y respuesta segura tras reinicio sin recuperación no implementada en Python.
- Tests de permisos y jerarquía para cada acción de moderación.
- Golden tests de embeds y de imágenes con fuentes disponibles.
- Pruebas de cancelación/supervisión de tareas de un único proceso WestBot.
- Pruebas de seguridad: secretos en logs, SSRF de fondos, límites de descargas, OAuth state/replay y autorización de owner/admin.

## Estructura propuesta (solo diseño, no implementada)

```text
rust-bot/
├── Cargo.toml
├── migrations/
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── discord/
│   │   ├── bot_client.rs
│   │   ├── intents.rs
│   │   ├── commands.rs
│   │   ├── interactions.rs
│   │   └── events.rs
│   ├── domain/{fun,moderation,staff,relationships,spotify}/
│   ├── integrations/{gifs,spotify,images}.rs
│   ├── persistence/{pool,stores}.rs
│   └── jobs.rs
└── tests/
```

Esta estructura es histórica y no debe aplicarse literalmente: la arquitectura Fase 2 define un único paquete `westbot` con módulos internos, sin tickets/sugerencias de Cheese Studio ni crates por dominio. La revisión actual requiere contrato de paridad y schema fixture, pero el toolchain está instalado y el módulo de interacciones parsea.
