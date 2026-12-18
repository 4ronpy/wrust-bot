# Estado actual de WRust

Resumen operativo breve. Actualizar solo cuando cambie el estado real del proyecto.

## Project identity

- Nombre: WRust.
- Tipo: bot de Discord en Rust.
- Estado: beta.
- Servidores actuales: 2, según el propietario.
- Objetivo a largo plazo: crecimiento progresivo hasta 100.000 servidores; capacidad no demostrada.

## Current infrastructure

- Hosting: Heroku.
- Dyno: Basic.
- Proceso: worker.
- Comando observado: `./target/release/rustbot`.
- Base de datos: Heroku Postgres.
- Plan PostgreSQL: Essential 0.
- Coste mensual estimado observado: 12 USD.
- Configuración exacta de recursos y utilización real: pendiente de verificar.

## Current architecture

- Serenity.
- Poise.
- Tokio.
- SQLx.
- PostgreSQL.
- Axum.
- Reqwest.
- Tracing.

## Current phase

Fase 0 — Foundation Audit.

## Accepted architecture decisions

- [ADR-0001](decisions/ADR-0001-retain-serenity.md) — Retener Serenity y Poise: ACCEPTED el 2026-12-15.
- [ADR-0002](decisions/ADR-0002-modular-monolith.md) — Monolito modular: ACCEPTED el 2026-12-15.
- [ADR-0003](decisions/ADR-0003-postgresql-first.md) — PostgreSQL First: ACCEPTED el 2026-12-15.
- [ADR-0004](decisions/ADR-0004-wrust-exclusive-database.md) — Base de datos exclusiva de WRust y schema `public`: ACCEPTED el 2026-12-15.
- [ADR-0005](decisions/ADR-0005-global-social-data.md) — Datos sociales globales: ACCEPTED el 2026-12-15.
- [ADR-0006](decisions/ADR-0006-guild-scoped-staff.md) — Staff aislado por servidor: ACCEPTED el 2026-12-15.

## Owner-confirmed data architecture

Confirmaciones del propietario del 2026-12-15:

- WestBot (Python) está retirado; actualmente solo WRust utiliza la base de datos y no se requiere compatibilidad operativa con WestBot.
- El schema objetivo es `public`; la documentación histórica sobre `bot1`, `bot2` y `shared` es referencia, no diseño vigente.
- Los datos sociales son globales entre servidores: matrimonios, besos, abrazos y rachas sociales asociadas.
- El sistema de staff funciona de forma independiente por servidor; un mismo usuario puede tener información distinta en cada servidor.

Estas confirmaciones describen el contexto operativo y el comportamiento deseado. No son evidencia de que las tablas, consultas y migraciones existentes ya implementen correctamente ese comportamiento. No se ha inspeccionado PostgreSQL.

## Latest known audit

- Informe: `reports/audits/WRUST_AUDIT.md` (copia documental del original).
- Fecha del informe: 2026-12-15.
- Tipo: auditoría estática selectiva.
- Hallazgos: 22.
- Severidad alta: 8.
- Severidad media: 12.
- Severidad baja: 2.
- Puntuación final declarada: 22/100.
- Inconsistencia del informe: el encabezado menciona 30/100, pero el desglose y la puntuación final indican 22/100.
- El informe original no se modifica para corregir esa inconsistencia.

## Latest data audit

- Informe principal: `reports/audits/WRUST_DATA_AUDIT.md`.
- Inventarios: `reports/audits/WRUST_DATA_INVENTORY.md` y `reports/audits/WRUST_SQL_QUERY_INVENTORY.md`.
- Fecha: 2026-12-16. Tipo: auditoría estática de arquitectura de datos y aislamiento multi-tenant.
- Totales: 20 entidades, 79 consultas únicas, 3 migraciones y 3 estados en memoria.
- Hallazgos: 20 — CRITICAL 1, HIGH 4, MEDIUM 8, LOW 2, INFO 5 (recalculados en WRUST-002 desde las fichas individuales).
- Principales riesgos: borrado de estadísticas entre servidores, configuración de staff global, agregaciones globales, procedencia desconocida de registros históricos y omisión silenciosa de filas en la migración a `public`.
- Datos sociales globales: coherentes con ADR-0005 en las funcionalidades confirmadas; semántica de bloqueos pendiente.
- Estado físico de PostgreSQL: desconocido; no se accedió a la base de datos.

## Main risks

- Aislamiento entre servidores: `clear_stats` y las consultas de staff no filtran por `guild_id` (DATA-001, DATA-003).
- Configuración de staff y honeypot global (DATA-002, DATA-005).
- Procedencia desconocida de registros históricos de staff (DATA-004).
- Migraciones potencialmente conflictivas: `ON CONFLICT DO NOTHING` puede omitir filas divergentes (DATA-009).
- Estado operativo volátil.
- Trabajos sin supervisión suficiente.
- Procesamiento de imágenes.
- Registro de comandos durante el arranque.
- Observabilidad insuficiente.
- Escalabilidad no demostrada.

## Current task

WRUST-002 — Data Architecture Decisions & Remediation Planning. Estado REVIEW, pendiente de aceptación del propietario. Ejecutada con excepción de dependencia: WRUST-001 sigue en REVIEW porque su aceptación formal está pendiente.

## Last completed task

WRUST-000 — Engineering Foundation & Agent Orchestration System. Estado DONE; aprobada explícitamente por el propietario el 2026-12-16.

## Next proposed task

WRUST-003 — Compilation & Testing Baseline. Siguiente tarea propuesta en el plan de remediación; no crear ni ejecutar en WRUST-002.

## Owner decisions (2026-12-16)

Todas aprobadas por el propietario y trazables en ADRs:

- OWN-001 — AFK independiente por servidor, identidad `guild_id + user_id` (ADR-0007).
- OWN-002A — Recordatorios persistentes con reintentos limitados y estados diferenciados (ADR-0008).
- OWN-002B — Borradores con persistencia temporal y expiración (ADR-0008).
- OWN-003 — Bloqueos sociales globales y direccionales (ADR-0009).
- OWN-004 — Preservar y aislar registros históricos sin procedencia; sin `guild_id` arbitrarios (ADR-0010).
- OWN-005 — Prohibición total de comandos globales destructivos en producción, sin excepciones para el propietario (ADR-0011). La decisión anterior que los permitía con confirmación y auditoría quedó revocada y se conserva solo como historial en esa ADR.
- OWN-006 — UTC interno; zona configurable por servidor para métricas de staff; UTC para rachas sociales (ADR-0012).
- OWN-007 — Los administradores configuran staff solo en su propio servidor, sin bypass global implícito (ADR-0011).

Estas decisiones describen arquitectura y comportamiento aprobados, no implementación verificada. La contención de rutas destructivas corresponde a WRUST-004 y aún no está implementada; no se afirma que los comandos estén deshabilitados. No se han ejecutado WRUST-003 ni WRUST-004.

## Pending decisions

- Verificación física de schemas y tablas existentes; no se ha inspeccionado PostgreSQL.
- Reconciliación de migraciones y existencia de datos históricos.
- Clasificación detallada de las entidades aún no confirmadas; usar `UNKNOWN` hasta verificar su semántica.
- Integridad de las consultas SQL respecto al aislamiento de staff y a la identidad global de las relaciones sociales.
- Estrategia de migración de los registros históricos de staff a su servidor correspondiente; no inventar `guild_id` cuando la procedencia sea desconocida.
- Persistencia de los estados operativos, incluidos recordatorios y AFK.
- Capacidad real de la infraestructura y estrategia futura de escalabilidad.
- Decisiones funcionales: las ocho fueron aprobadas el 2026-12-16 (ADR-0007 a ADR-0012). No quedan decisiones de producto abiertas.
- Detalles técnicos pendientes documentados en `reports/WRUST_REMEDIATION_PLAN.md`: durabilidad y DM de AFK, TTL de borradores, límites y cuotas, reintentos y backoff, semántica y migración de bloqueos, mecanismo físico de aislamiento histórico, zona horaria predeterminada y tratamiento de fechas históricas.
- Remediación P0/P1: REM-001 (proteger datos y congelar resets), REM-002 (inventario físico autorizado) y REM-003 (decisiones funcionales). Escalamiento a Codex CONDITIONAL para REM-005 y REM-007.

## Verification status

- Confirmado por el propietario: nombre del proyecto, estado beta, 2 servidores, hosting y tipo de dyno, plan PostgreSQL, coste estimado, stack principal, herramientas de trabajo, autoridad final y aprobación explícita de ADR-0001 a ADR-0006 el 2026-12-15 y de ADR-0007 a ADR-0012 el 2026-12-16; retirada de WestBot, base de datos exclusiva de WRust, schema objetivo `public`, datos sociales globales, staff aislado por servidor y prohibición sin excepciones de comandos globales destructivos en producción.
- Hallazgos de auditoría estática: 22 hallazgos y puntuación documental declarada; no son validaciones en ejecución.
- Validaciones realizadas: WRUST-000 y WRUST-000 DONE con aprobación; WRUST-001 auditoría estática y validaciones documentales registradas en su archivo de tarea.
- Validaciones pendientes: compilación, pruebas, despliegue, cargas, benchmarks, inspección física de PostgreSQL, restauración real y verificación de Discord/intents.

## Update policy

Actualizar este archivo únicamente cuando cambie el estado real del proyecto. No convertirlo en historial extenso de tareas.
