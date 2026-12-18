# WRUST-002 — Data Architecture Decisions & Remediation Planning

## Metadata

- Status: REVIEW. Trabajo documental completado; pendiente de aceptación del propietario.
- Phase: Fase 0 — Foundation Audit.
- Priority: P0.
- Difficulty: L1.
- Risk: bajo (exclusivamente documental).
- Recommended tool: OpenCode Go.
- Dependencies: WRUST-001 (REVIEW).
- Dependency exception: WRUST-002 se ejecuta aunque WRUST-001 no haya sido aceptada formalmente por el propietario. Se registró la excepción; WRUST-001 permanece en REVIEW y no se marca DONE.

## Context

WRUST-001 produjo 20 hallazgos con evidencia estática y dejó ocho decisiones funcionales abiertas. El propietario las confirmó el 2026-12-16 y revocó la decisión anterior sobre OWN-005. Esta tarea registra las decisiones, completa las ADRs pendientes, corrige precisiones documentales de WRUST-001 y crea el plan de remediación canónico. No implementa soluciones.

## Objective

Completar las correcciones documentales pendientes de WRUST-001, registrar las ocho decisiones aprobadas, crear ADR-0007 a ADR-0012, verificar ADR-0011, crear el plan de remediación con el roadmap WRUST-003 a WRUST-010, actualizar el estado del proyecto y dejar WRUST-002 en REVIEW.

## Scope

### Allowed files

Los enumerados en la sección 5 del prompt de WRUST-002, incluyendo `AGENTS.md`, documentos de `docs/engineering/`, las ADRs indicadas, los tres informes de auditoría, `docs/engineering/reports/WRUST_REMEDIATION_PLAN.md` y los archivos de tarea WRUST-001/WRUST-002.

### Forbidden changes

No modificar código Rust, Cargo.toml, Cargo.lock, migraciones, configuración de despliegue, documentación histórica ni `WRUST_AUDIT.md`. No modificar ADR-0001 a ADR-0006. No crear especificaciones de WRUST-003, WRUST-004 ni tareas posteriores. No ejecutar código, pruebas, migraciones ni acceso a producción, base de datos o red. No crear commits ni staging. No utilizar subagentes.

## Requirements

- Registrar las decisiones OWN-001, OWN-002A, OWN-002B, OWN-003, OWN-004, OWN-005, OWN-006 y OWN-007 como aprobadas por Project Owner el 2026-12-16.
- Preservar la revocación de OWN-005 y el historial en ADR-0011; no reintroducir la decisión anterior.
- Mantener WRUST-001 en REVIEW; registrar las correcciones como revisión posterior sin alterar silenciosamente los hallazgos originales.
- Preservar TEST-001 a TEST-028 y REM-001 a REM-011 sin duplicados.
- Distinguir arquitectura aprobada de implementación verificada.
- No inventar parámetros técnicos pendientes.

## Implementation plan

1. Verificar estado inicial y cambios previos.
2. Corregir conteos y precisiones de WRUST-001; conservar la evidencia original.
3. Crear ADR-0007, 0008, 0009, 0010 y 0012; verificar ADR-0011.
4. Indexar las doce ADRs aceptadas.
5. Actualizar PROJECT_STATE.md, ARCHITECTURE.md, AGENTS.md y ROADMAP.md.
6. Crear `WRUST_REMEDIATION_PLAN.md` con el roadmap propuesto y el mapeo REM.
7. Validar y mover esta tarea a `completed/` con estado REVIEW.

## Acceptance criteria

- [x] Especificación canónica WRUST-002 creada.
- [x] Correcciones pendientes de WRUST-001 completadas.
- [x] WRUST-001 permanece REVIEW.
- [x] Doce ADRs aceptadas e indexadas.
- [x] Ocho decisiones funcionales trazables.
- [x] Prohibición OWN-005 preservada e historial de revocación conservado.
- [x] Arquitectura objetivo actualizada.
- [x] PROJECT_STATE.md actualizado.
- [x] Plan de remediación creado.
- [x] Roadmap actualizado.
- [x] REM-001 a REM-011 mapeadas.
- [x] TEST-001 a TEST-028 preservadas.
- [x] Dependencias y riesgos documentados.
- [x] Decisiones técnicas pendientes registradas.
- [x] Estrategia de escalamiento definida.
- [x] No se modificó código ni migraciones; no se accedió a producción; no se ejecutaron tareas posteriores.
- [x] Validaciones registradas.

## Validation plan

Verificación documental: doce ADRs ACCEPTED, trazabilidad de las ocho decisiones, conteos de hallazgos contra las fichas, ausencia de identificadores de hallazgo incompletos, unicidad de TEST y REM, mapeo de remediaciones, enlaces relativos, `git status --short`, `git diff --stat` y `git diff --check`. No se ejecutan pruebas ni compilaciones.

## Rollback considerations

Los cambios son documentales. La reversión consiste en restaurar los archivos autorizados a su estado previo sin afectar cambios del propietario.

## Expected deliverables

- Cinco ADRs nuevas y verificación de ADR-0011.
- Especificación canónica de WRUST-002 en REVIEW.
- `docs/engineering/reports/WRUST_REMEDIATION_PLAN.md`.
- Documentación de estado, arquitectura y roadmap actualizada.

## Decisions requiring approval

No quedan decisiones funcionales abiertas. Los parámetros técnicos pendientes se registran en el plan de remediación y se resolverán dentro de la tarea concreta que los requiera.

## Execution report

### Changed files

- Creados: `ADR-0007-guild-scoped-afk.md`, `ADR-0008-durable-operational-state.md`, `ADR-0009-global-directional-blocks.md`, `ADR-0010-historical-data-preservation.md`, `ADR-0012-timezone-policy.md`.
- Creados: `docs/engineering/tasks/active/WRUST-002.md` (movido a `completed/`), `docs/engineering/reports/WRUST_REMEDIATION_PLAN.md`.
- Actualizados: `AGENTS.md`, `docs/engineering/decisions/README.md`, `PROJECT_STATE.md`, `ARCHITECTURE.md`, `ROADMAP.md`, `WRUST_DATA_AUDIT.md`, `WRUST_SQL_QUERY_INVENTORY.md`, `tasks/completed/WRUST-001.md`.
- Verificado sin cambios: `ADR-0011-privileged-operations.md`, ADR-0001 a ADR-0006, `WRUST_AUDIT.md`, `docs.zip`, código fuente y migraciones.

### Validation results

- Doce ADRs ACCEPTED e indexadas; ADR-0011 conserva la revocación de OWN-005.
- Ocho decisiones funcionales trazadas a ADR-0007 a ADR-0012.
- Hallazgos recalculados: 20 — CRITICAL 1, HIGH 4, MEDIUM 8, LOW 2, INFO 5; 79 consultas únicas; sin identificadores de hallazgo incompletos.
- TEST-001 a TEST-028 (28, únicos, NOT_EXECUTED) y REM-001 a REM-011 (11, únicos) preservados; REM-011 no duplicado.
- Plan de remediación con roadmap WRUST-003 a WRUST-010 y mapeo de las 11 remediaciones.
- Enlaces relativos válidos; `git status --short`, `git diff --stat` y `git diff --check` ejecutados sin errores.

### Remaining risks

- Estado físico de PostgreSQL desconocido.
- Parámetros técnicos pendientes registrados en el plan de remediación.
- WRUST-001 sigue en REVIEW; su aceptación formal no ha ocurrido.

### Blockers

Ninguno que impida el cierre documental. Ninguna operación sobre datos reales fue autorizada ni ejecutada.

### Unspecified decisions

No quedan decisiones funcionales abiertas. Los parámetros técnicos se resolverán en cada tarea concreta, sin inventarlos ahora.

## Review

- Reviewer: pendiente de asignación.
- Approval: pendiente; no se declara aprobación del propietario.
- Notes: excepción de dependencia registrada (WRUST-001 en REVIEW). Plan canónico en `reports/WRUST_REMEDIATION_PLAN.md`. WRUST-003 propuesto, no ejecutado.
