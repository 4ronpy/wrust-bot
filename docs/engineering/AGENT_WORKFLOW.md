# Orquestación de agentes de WRust

El repositorio y sus documentos son el mecanismo de intercambio de contexto. No asumir que las herramientas se comunican automáticamente.

## Roles

Propietario:

- Aprueba decisiones.
- Define requisitos funcionales.
- Autoriza despliegues y operaciones de alto riesgo.

ChatGPT:

- Planificación y diseño.
- Especificaciones y criterios de aceptación.
- Revisión de resultados y coordinación técnica.

OpenCode Go:

- Implementación principal.
- Documentación.
- Pruebas.
- Refactorizaciones acotadas.
- Correcciones rutinarias.
- Validaciones locales.

Codex:

- Auditorías complejas.
- Diseño crítico.
- Problemas difíciles de concurrencia.
- Seguridad.
- Integridad de datos.
- Sistemas distribuidos.
- Revisión de cambios de alto riesgo.

## Clasificación de tareas

- L1 — Mecánica: documentación, cambios repetitivos, renombrados acotados. Modelos gratuitos o rápidos.
- L2 — Implementación: funcionalidades acotadas, repositorios, comandos, pruebas. Modelos económicos competentes.
- L3 — Avanzada: integraciones complejas, refactorizaciones relevantes, persistencia, concurrencia. Modelos más capaces de OpenCode.
- L4 — Crítica: integridad de datos, seguridad, migraciones complejas, sistemas distribuidos o problemas difíciles no resueltos. Codex cuando el riesgo lo justifique.

## Escalation policy

Escalar cuando:

- Exista una decisión arquitectónica no contemplada.
- Exista riesgo de pérdida de datos.
- Exista riesgo de seguridad.
- El modelo no pueda resolver un bloqueo después de dos intentos enfocados.
- Se requiera ampliar el alcance.
- Existan resultados contradictorios.
- Las pruebas revelen problemas cuya solución no sea evidente.

No repetir indefinidamente intentos similares. Al escalar, proporcionar objetivo, archivos relevantes, error exacto, intentos realizados, evidencia, hipótesis y decisión necesaria.

## Task lifecycle

Estados: BACKLOG, READY, IN_PROGRESS, BLOCKED, REVIEW y DONE.

Transiciones:

- BACKLOG a READY: especificación completa y alcance definido.
- READY a IN_PROGRESS: tarea asignada.
- IN_PROGRESS a BLOCKED: impedimento real.
- BLOCKED a IN_PROGRESS: impedimento resuelto.
- IN_PROGRESS a REVIEW: implementación y validaciones terminadas.
- REVIEW a DONE: aceptación explícita del propietario.
- REVIEW a IN_PROGRESS: correcciones solicitadas.

Ubicación según estado:

- `tasks/backlog/`: BACKLOG y READY.
- `tasks/active/`: IN_PROGRESS y BLOCKED.
- `tasks/completed/`: REVIEW y DONE.

Una tarea en `completed/` puede estar pendiente de revisión; su estado interno permanece REVIEW hasta la aceptación explícita. Cada tarea tiene un único archivo canónico y se mueve cuando cambia de directorio; no se duplica.

## Context efficiency

- Leer solo los archivos necesarios.
- Usar `AGENTS.md` como índice de instrucciones y `PROJECT_STATE.md` como resumen.
- Usar ADRs como fuente de decisiones y la especificación de la tarea como alcance.
- Evitar auditorías repetidas y releer archivos sin necesidad.
- Evitar respuestas extensas que dupliquen documentación.
- Guardar informes largos en archivos.
- No utilizar subagentes por defecto.

## Parallel execution

- No ejecutar dos agentes sobre los mismos archivos simultáneamente.
- No paralelizar tareas con dependencias sin resolver.
- No asumir que otro agente ha completado una tarea.
- Usar ramas o worktrees aislados solo con autorización y plan claro.
- Integrar cambios mediante revisión explícita.

## Completion report

Todo agente debe entregar identificador de tarea, estado, archivos modificados, resumen, validaciones, resultados, bloqueos, riesgos pendientes, decisiones no especificadas y siguiente acción recomendada.
