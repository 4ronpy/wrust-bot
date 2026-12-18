# Tareas de WRust

Convención de nombres: `WRUST-NNN.md`. Cada tarea tiene un único archivo canónico y se mueve de directorio cuando cambia su estado; no se duplica.

## Clasificación

- L1 — Mecánica: documentación, cambios repetitivos y renombrados acotados.
- L2 — Implementación: funcionalidades acotadas, repositorios, comandos y pruebas.
- L3 — Avanzada: integraciones complejas, persistencia y concurrencia.
- L4 — Crítica: integridad de datos, seguridad, migraciones complejas y sistemas distribuidos.

## Prioridades

- P0: riesgo inmediato de seguridad, integridad o funcionamiento crítico.
- P1: requisito importante de fiabilidad o producción.
- P2: mejora necesaria para crecimiento o mantenimiento.
- P3: optimización o mejora no urgente.

## Ciclo de vida y ubicación

- BACKLOG y READY: `backlog/`.
- IN_PROGRESS y BLOCKED: `active/`.
- REVIEW y DONE: `completed/`.

Una tarea en `completed/` puede estar pendiente de revisión; su estado interno permanece REVIEW hasta que el propietario la acepte explícitamente. No marcar DONE sin aprobación.

## Requisitos

Toda tarea debe usar la plantilla de [TEMPLATE.md](TEMPLATE.md), definir criterios de aceptación verificables y registrar validaciones reales. No inventar resultados ni ocultar bloqueos.
