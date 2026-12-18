# WRust Remediation Plan

## Metadata

- Date: 2026-12-16.
- Related task: WRUST-002 — Data Architecture Decisions & Remediation Planning.
- Source audit: `reports/audits/WRUST_DATA_AUDIT.md` (WRUST-001, REVIEW).
- Companion inventories: `reports/audits/WRUST_DATA_INVENTORY.md`, `reports/audits/WRUST_SQL_QUERY_INVENTORY.md`.
- Status: propuesta pendiente de aceptación del propietario. No autoriza implementación, migraciones, despliegue ni acceso a producción.
- Scope: secuencia propuesta de tareas posteriores a WRUST-002, derivada de DATA-001..DATA-020, REM-001..REM-011, TEST-001..TEST-028 y ADR-0001..ADR-0012.

## Basis

Hallazgos: 20 — CRITICAL 1, HIGH 4, MEDIUM 8, LOW 2, INFO 5. Entidades: 20. Consultas únicas: 79. Migraciones: 3. Estados en memoria: 3. Pruebas: TEST-001 a TEST-028, todas NOT_EXECUTED. Remediaciones: REM-001 a REM-011.

ADRs aplicables: ADR-0001 a ADR-0006 (arquitectura base y semántica de datos), ADR-0007 (AFK por servidor), ADR-0008 (estado operativo durable), ADR-0009 (bloqueos globales direccionales), ADR-0010 (preservación histórica), ADR-0011 (operaciones privilegiadas y OWN-005), ADR-0012 (política de tiempo).

## Proposed task roadmap

| ID | Task | Priority | Difficulty |
|---|---|---|---|
| WRUST-003 | Compilation & Testing Baseline | P0 | L2 |
| WRUST-004 | Critical Operations Containment | P0 | L2 |
| WRUST-005 | Physical Data Inventory & Protection | P0 | L3 |
| WRUST-006 | Safe Tenant Migration Design | P0 | L4 |
| WRUST-007 | Staff Tenant Isolation Implementation | P0 | L3 |
| WRUST-008 | Data Integrity & Isolation Tests | P0 | L3 |
| WRUST-009 | Historical Data Reconciliation, if required | P1 | L4 |
| WRUST-010 | Durable Operational State | P1 | L3 |

El orden refleja prioridad de evidencia; las dependencias reales pueden requerir ajustes justificados. Ninguna de estas tareas se ha creado ni ejecutado.

## Task details

### WRUST-003 — Compilation & Testing Baseline

- Objetivo: establecer una baseline reproducible de compilación y pruebas en entorno aislado.
- Hallazgos: DATA-019, DATA-018 y límites de cobertura de WRUST-001.
- Remediaciones: REM-004.
- ADRs: ADR-0001, ADR-0002.
- Dependencias: acceso a entorno aislado; ninguna base real.
- Riesgos: bajo; no debe conectarse a producción ni corregir masivamente problemas fuera de alcance.
- Criterios de aceptación: comandos de `TESTING.md` adaptados y ejecutados; resultados reales registrados; fallos preexistentes distinguidos de regresiones.
- Validaciones: `cargo fmt --all -- --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` en entorno aislado.
- Herramienta: OpenCode Go (L2).
- Autorizaciones: entorno de pruebas aislado aprobado.
- Escalamiento: no previsto salvo bloqueo técnico justificado.

### WRUST-004 — Critical Operations Containment

- Objetivo: contener operaciones destructivas inseguras sin modificar aún las identidades físicas de las tablas.
- Hallazgos: DATA-001, DATA-012.
- Remediaciones: REM-011 (y coordinación con REM-001/REM-008).
- ADRs: ADR-0006, ADR-0011, ADR-0005.
- Dependencias: WRUST-003.
- Riesgos: alto; rutas alternativas no completamente trazadas. Los comandos actualmente existen en el código; no se afirma que estén deshabilitados.
- Contenido obligatorio:
  - Contención de los reinicios inseguros de staff (`clear_stats` por `user_id`).
  - Contención de las operaciones sociales globales destructivas (`test_setstreak`, `test_setkisses`, reinicios de recuperaciones).
  - Investigación de rutas alternativas: comandos slash, prefix, componentes, eventos, trabajos y callbacks.
  - Rechazo seguro incluso para el propietario; ausencia de bypasses por identidad, rol, confirmación o auditoría.
  - Ausencia de modificación de datos cuando una operación es rechazada.
  - Preservación de las operaciones sociales ordinarias autorizadas y de las operaciones de staff aisladas por servidor.
- La prohibición de comandos globales destructivos es un requisito vigente, no una medida temporal. No se planifica su reactivación automática. No se implementan confirmaciones ni tokens de habilitación.
- Criterios de aceptación: TEST-021 a TEST-028 pasan; el propietario no puede ejecutar la operación; no hay bypasses; las funciones ordinarias siguen operativas.
- Validaciones: pruebas con datos sintéticos, sin producción.
- Herramienta: OpenCode Go (L2); Codex (L4) solo si aparecen rutas ocultas que no puedan contenerse con evidencia clara.
- Autorizaciones: no para despliegue automático.

### WRUST-005 — Physical Data Inventory & Protection

- Objetivo: separar inventario físico de solo lectura, backup y restauración comprobada en entorno aislado.
- Hallazgos: DATA-004, DATA-009, DATA-013.
- Remediaciones: REM-002.
- ADRs: ADR-0003, ADR-0010.
- Dependencias: autorización explícita de acceso de solo lectura; entorno aislado.
- Riesgos: alto; no asumir capacidades del plan Heroku Postgres Essential 0 sin verificarlas.
- Criterios de aceptación: esquemas y tablas reales inventariados; historial de migraciones conocido; backup verificado; restauración comprobada en aislado; clasificación de procedencia por tipo de registro.
- Validaciones: comprobaciones de solo lectura y restauración aislada; ninguna operación destructiva en producción.
- Herramienta: OpenCode Go (L3); Codex si aparecen ambigüedades de procedencia.
- Autorizaciones: acceso de solo lectura y backup; cada operación requiere aprobación apropiada.

### WRUST-006 — Safe Tenant Migration Design

- Objetivo: diseñar la migración segura de staff hacia aislamiento por servidor, sin ejecutarla.
- Hallazgos: DATA-001, DATA-002, DATA-003, DATA-004, DATA-009, DATA-020.
- Remediaciones: REM-005, REM-007 (diseño).
- ADRs: ADR-0003, ADR-0006, ADR-0010.
- Dependencias: WRUST-005 y decisión de procedencia.
- Riesgos: crítico; cambios de claves, restricciones y registros sin procedencia.
- Contenido: estrategia de recuperación; rollback o recuperación hacia adelante según corresponda; detección explícita de conflictos en lugar de omisión silenciosa; ninguna asignación arbitraria de `guild_id`.
- Criterios de aceptación: diseño revisado por especialista; ensayo aislado documentado; sin pérdida de datos en el ensayo; registro de divergencias.
- Validaciones: migración en copia aislada, integridad y restauración; nunca contra datos reales.
- Herramienta: Codex (L4) por riesgo de pérdida irreversible.
- Autorizaciones: aprobación explícita antes de cualquier ejecución real.

### WRUST-007 — Staff Tenant Isolation Implementation

- Objetivo: implementar el aislamiento de staff solo después de aprobado el diseño.
- Hallazgos: DATA-001, DATA-002, DATA-003, DATA-005.
- Remediaciones: REM-006.
- ADRs: ADR-0006, ADR-0011 (OWN-007).
- Dependencias: WRUST-006 aprobado; WRUST-004 contenido.
- Riesgos: alto si se implementa antes del diseño o sin migración de procedencia.
- Criterios de aceptación: configuraciones, métricas, consultas, reinicios y operaciones por servidor; identidad social global preservada.
- Validaciones: TEST-001 a TEST-005, TEST-007 a TEST-011 y TEST-028.
- Herramienta: OpenCode Go (L3).
- Autorizaciones: diseño aprobado y despliegue autorizado por separado.
- Escalamiento: Codex si aparecen contradicciones de identidad no resueltas.

### WRUST-008 — Data Integrity & Isolation Tests

- Objetivo: ampliar la matriz de pruebas con datos sintéticos y verificar aislamiento, integridad y prohibiciones.
- Hallazgos: DATA-001 a DATA-020 según corresponda; TEST-001 a TEST-028 como base.
- Remediaciones: REM-006, REM-008, REM-011.
- ADRs: ADR-0005, ADR-0006, ADR-0011.
- Dependencias: WRUST-003 y entorno aislado.
- Riesgos: medio; no usar identificadores reales.
- Contenido: mismo usuario en dos servidores, lecturas y escrituras independientes, reinicios independientes, rankings independientes, autorización, concurrencia y validación de la prohibición global.
- Criterios de aceptación: escenarios ejecutados y resultados registrados; ninguna prueba de producción.
- Validaciones: ejecución real en entorno sintético aislado.
- Herramienta: OpenCode Go (L3).

### WRUST-009 — Historical Data Reconciliation, if required

- Objetivo: reconciliar datos históricos solo si el inventario físico demuestra necesidad.
- Hallazgos: DATA-004, DATA-009, DATA-013.
- Remediaciones: REM-007 (ejecución).
- ADRs: ADR-0010.
- Dependencias: WRUST-005, WRUST-006, backup y restauración verificados.
- Riesgos: crítico; pérdida irreversible de atribución.
- Criterios de aceptación: datos originales preservados; registros sin procedencia aislados; no duplicación automática; reconciliación autorizada y validada.
- Validaciones: ensayo aislado y verificación posterior.
- Herramienta: Codex (L4) cuando el riesgo o la ambigüedad lo justifiquen.
- Autorizaciones: explícita del propietario antes de cualquier operación real.

### WRUST-010 — Durable Operational State

- Objetivo: persistir recordatorios y borradores conforme a ADR-0008, con límites y expiración.
- Hallazgos: DATA-006, DATA-007, DATA-008.
- Remediaciones: REM-008, REM-009.
- ADRs: ADR-0007, ADR-0008, ADR-0003.
- Dependencias: WRUST-003 y decisión de parámetros técnicos.
- Riesgos: medio; puede dividirse en subtareas.
- Criterios de aceptación: recordatorios persistentes con reintentos acotados y estados diferenciados; borradores con expiración y acceso restringido; AFK aislado por servidor; sin retención indefinida; sin infraestructura adicional no justificada.
- Validaciones: pruebas de reinicio, reintento, expiración y concurrencia en entorno aislado.
- Herramienta: OpenCode Go (L3); Codex si la coordinación entre workers resulta compleja.

## REM-001 to REM-011 mapping

| REM | Tarea propuesta | Notas |
|---|---|---|
| REM-001 | WRUST-004, WRUST-005 | Proteger datos y congelar resets; backup antes de cambios. |
| REM-002 | WRUST-005 | Inventario físico autorizado y clasificación de procedencia. |
| REM-003 | WRUST-002 (resuelta), WRUST-010 | Las decisiones funcionales quedaron aprobadas; quedan parámetros técnicos. |
| REM-004 | WRUST-003 | Baseline de compilación y pruebas. |
| REM-005 | WRUST-006 | Diseño de esquema y migración con aislamiento por servidor. |
| REM-006 | WRUST-007 | Implementación de consultas y autorización por servidor. |
| REM-007 | WRUST-006, WRUST-009 | Diseño y, solo si procede, reconciliación. |
| REM-008 | WRUST-004, WRUST-008 | Identidad social global y contención de comandos destructivos. |
| REM-009 | WRUST-010 | Estado en memoria con límites, TTL y persistencia aprobada. |
| REM-010 | WRUST-003, WRUST-006, WRUST-007 | Índices como candidatos pendientes de medición. |
| REM-011 | WRUST-004 | Contención crítica; no duplicar; sin confirmaciones ni owner exceptions. |

Ninguna remediación se elimina sin justificación. REM-011 se mantiene íntegra y vigente.

## Additional proposals without definitive identifiers

Las siguientes propuestas se registrarán con identificadores provisionales cuando el coordinador las asigne:

- Aislamiento AFK y comportamiento en mensajes directos.
- Migración de bloqueos hacia identidad global direccional.
- Política temporal y migración de fechas históricas.
- Revisión general de autorización administrativa.
- Integridad y seguridad de datos, incluida la revisión de credenciales de integraciones.

No se crean archivos individuales para ellas en WRUST-002.

## Pending technical decisions

Registradas para resolverse dentro de la tarea concreta que las requiera, sin inventar respuestas:

- Durabilidad de AFK y comportamiento en DM.
- TTL de borradores, cuotas y límites de tamaño.
- Reintentos y backoff de recordatorios; política de trabajos fallidos y entregas ambiguas.
- Semántica exacta de las operaciones sociales afectadas por bloqueos.
- Migración y reconciliación de bloqueos históricos.
- Mecanismo físico de aislamiento de datos sin procedencia.
- Permisos de staff distintos de la configuración.
- Retención de auditoría administrativa general, si corresponde.
- Zona horaria predeterminada, efecto de cambiarla e interpretación de fechas históricas.

No incluir mecanismos de confirmación destinados a habilitar comandos globales destructivos.

## Model strategy

- ChatGPT: arquitectura, planificación y revisión.
- OpenCode Go: herramienta principal de implementación, documentación y pruebas L1-L3.
- Codex: migraciones delicadas, reconciliación histórica, cambios de claves y restricciones, concurrencia compleja y bloqueos justificados (L4).
- No se recomienda Codex para WRUST-002 ni para tareas documentales o mecánicas.

## Constraints

Este plan no autoriza código, migraciones, despliegue ni acceso a producción. Las operaciones de mantenimiento de base de datos requieren autorización independiente. La prohibición de comandos globales destructivos permanece vigente sin excepciones. Las tareas WRUST-003 a WRUST-010 son propuestas, no ejecutadas.
