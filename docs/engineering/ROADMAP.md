# Roadmap de WRust

Versión: 1.0. Estado: propuesta operativa inicial. Las fases pueden solaparse cuando las dependencias y el riesgo lo permitan. No se marcan tareas como completadas sin evidencia.

## Fase 0 — Foundation Audit

Objetivo: establecer documentación persistente, clasificar datos y obtener un baseline verificable sin modificar producción.

Dependencias: ninguna.

Tareas:

- [x] Crear infraestructura documental de ingeniería.
- [x] Auditar arquitectura de datos (WRUST-001, auditoría estática; pendiente de aceptación).
- [x] Clasificar entidades por ámbito: global, USER, PAIR, GUILD, GUILD_USER u UNKNOWN (WRUST-001).
- [x] Revisar migraciones existentes y su coherencia (3 migraciones en WRUST-001).
- [ ] Definir estrategia de backup y restauración en entorno aislado.
- [ ] Inventariar permisos e intents.
- [x] Identificar estado durable y efímero (3 estados en memoria en WRUST-001).
- [ ] Establecer baseline de compilación y pruebas.

Criterios de aceptación: documentos creados y validados; auditorías previas registradas; clasificación de datos aprobada; baseline ejecutado y registrado.

Estado: EN CURSO. WRUST-000 está DONE (aprobada el 2026-12-16). WRUST-001 ejecutada y en REVIEW; WRUST-002 en IN_PROGRESS durante su ejecución documental y en REVIEW al cierre. La aceptación formal de WRUST-001 sigue pendiente y no marca la Fase 0 completa. Quedan pendientes backup/restore, inventario de permisos e intents y baseline de compilación y pruebas.

## Fase 1 — Multi-tenant Safety

Objetivo: garantizar que el comportamiento y la persistencia respeten el ámbito real de cada entidad.

Dependencias: Fase 0.

Tareas:

- [ ] Corregir aislamiento por servidor donde corresponda.
- [ ] Reconciliar migraciones y datos en entorno aislado.
- [ ] Validar permisos y jerarquía en comandos sensibles.
- [ ] Persistir estado AFK cuando corresponda.
- [ ] Persistir recordatorios cuando corresponda.
- [ ] Implementar pruebas de aislamiento entre servidores.

Criterios de aceptación: entidades clasificadas; consultas y claves coherentes con su ámbito; pruebas de aislamiento ejecutadas; migraciones probadas sin acceso a producción.

Estado: PENDIENTE. Requisito vigente para WRUST-004 (Critical Operations Containment): contener los reinicios inseguros de staff (DATA-001) y las operaciones sociales globales destructivas (DATA-012), sin bypasses ni reactivación automática. ADR-0011 prohíbe estas operaciones en producción incluso para el propietario; WRUST-004 no se ha creado ni ejecutado.

## Fase 2 — Runtime Reliability

Objetivo: hacer que el worker sea supervisable, cancellable y recuperable.

Dependencias: Fase 1.

Tareas:

- [ ] Supervisión de tareas Tokio.
- [ ] Graceful shutdown.
- [ ] Manejo de SIGTERM.
- [ ] Reintentos acotados.
- [ ] Idempotencia de trabajos.
- [ ] Límites de procesamiento de imágenes.
- [ ] Límites de concurrencia.
- [ ] Revisión de errores y panics.
- [ ] Supervisión del callback de Spotify si está habilitado.

Criterios de aceptación: tareas con cancelación y apagado ordenado; reintentos acotados; pruebas de reinicio y concurrencia registradas.

Estado: PENDIENTE.

## Fase 3 — Production Operations

Objetivo: preparar operaciones repetibles y seguras sin asumir crecimiento inmediato.

Dependencias: Fases 1 y 2.

Tareas:

- [ ] Registro independiente de comandos.
- [ ] Health y readiness.
- [ ] Métricas.
- [ ] Logs estructurados.
- [ ] Redacción de datos sensibles.
- [ ] CI/CD.
- [ ] Entorno de staging.
- [ ] Backups y rollback verificados.
- [ ] Auditoría de dependencias.
- [ ] Gestión de secretos.
- [ ] Evaluación de Docker si aporta valor al despliegue.

Criterios de aceptación: despliegue reproducible; salud observable; secretos gestionados fuera del repositorio; backup y restore probados en entorno aislado; rollback documentado.

Estado: PENDIENTE. Docker no es un requisito obligatorio inmediato.

## Fase 4 — Performance Engineering

Objetivo: medir antes de optimizar y definir capacidad inicial con evidencia.

Dependencias: Fase 3.

Tareas:

- [ ] Benchmark de CPU y memoria.
- [ ] Pruebas de carga.
- [ ] Optimización de caché e intents.
- [ ] Dimensionamiento del pool SQLx.
- [ ] Análisis de consultas e índices.
- [ ] Pruebas de fallos.
- [ ] Pruebas de reconexión.
- [ ] Definición de SLO y capacidad inicial.

Criterios de aceptación: resultados medidos y conservados como informes; optimizaciones justificadas por evidencia; SLO propuesto y aprobado.

Estado: PENDIENTE.

## Fase 5 — Horizontal Scaling

Objetivo: permitir crecimiento horizontal solo cuando la evidencia lo justifique.

Dependencias: Fase 4.

Tareas:

- [ ] Sharding configurable.
- [ ] Asignación exclusiva de shards.
- [ ] Coordinación distribuida de trabajos.
- [ ] Gestión de rate limits REST.
- [ ] Despliegues escalonados.
- [ ] Resharding.
- [ ] Recuperación ante caída de nodos.

Criterios de aceptación: no duplicación de eventos por shard; trabajos compartidos coordinados; pruebas de fallo de nodo; plan de resharding revisado.

Estado: PENDIENTE.

## Fase 6 — Public Launch

Objetivo: abrir el bot a una beta controlada con criterios operativos y de cumplimiento claros.

Dependencias: Fases 0 a 5 según el riesgo aceptado.

Tareas:

- [ ] Beta controlada.
- [ ] Verificación de Discord cuando corresponda.
- [ ] Revisión de privileged intents.
- [ ] Política de privacidad.
- [ ] Términos de servicio.
- [ ] Documentación de usuario.
- [ ] Soporte.
- [ ] Alertas operativas.
- [ ] Validación final.

Criterios de aceptación: aprobación explícita del propietario; intents justificados; documentación pública disponible; alertas probadas; validación final registrada.

Estado: PENDIENTE.

## Roadmap técnico propuesto (WRUST-002)

Propuesta pendiente de aceptación; no autoriza ejecución. Fuente canónica: `reports/WRUST_REMEDIATION_PLAN.md`.

| ID | Tarea | Prioridad | Dificultad |
|---|---|---|---|
| WRUST-003 | Compilation & Testing Baseline | P0 | L2 |
| WRUST-004 | Critical Operations Containment | P0 | L2 |
| WRUST-005 | Physical Data Inventory & Protection | P0 | L3 |
| WRUST-006 | Safe Tenant Migration Design | P0 | L4 |
| WRUST-007 | Staff Tenant Isolation Implementation | P0 | L3 |
| WRUST-008 | Data Integrity & Isolation Tests | P0 | L3 |
| WRUST-009 | Historical Data Reconciliation, if required | P1 | L4 |
| WRUST-010 | Durable Operational State | P1 | L3 |

Estado de referencia: WRUST-000 DONE; WRUST-001 REVIEW; WRUST-002 REVIEW al cierre; WRUST-003 siguiente tarea propuesta. No se han creado archivos individuales para WRUST-003 a WRUST-010.
