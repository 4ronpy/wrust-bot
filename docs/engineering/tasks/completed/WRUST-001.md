# WRUST-001 — Data Architecture & Tenant Isolation Audit

## Metadata

- Status: REVIEW. Auditoría estática completada; pendiente de aceptación del propietario.
- Phase: Fase 0 — Foundation Audit.
- Priority: P0.
- Difficulty: L3.
- Risk: bajo (exclusivamente documental y de lectura); impacto alto si las conclusiones son incorrectas.
- Recommended tool: OpenCode Go.
- Dependencies: WRUST-000 (DONE, aprobada el 2026-12-16).
- Owner acceptance: pendiente; la aceptación final corresponde exclusivamente al propietario.

## Context

La auditoría estática inicial `WRUST_AUDIT.md` identificó 22 hallazgos, entre ellos aislamiento insuficiente por servidor en subsistemas de staff, consolidación de datos con posibles omisiones y estado operativo volátil. El propietario confirmó que WestBot está retirado, que solo WRust usa la base de datos, que el schema objetivo es `public`, que los datos sociales son globales y que el staff debe estar aislado por servidor (ADR-0004, ADR-0005, ADR-0006). No se ha inspeccionado la base de datos real. Esta tarea debe reconstruir el comportamiento implementado a partir de código y migraciones, contrastarlo con las decisiones aprobadas y producir un plan de remediación, sin implementar cambios.

## Objective

Producir una auditoría estática verificable de la arquitectura de datos de WRust: inventariar superficies de persistencia, entidades, consultas y estado en memoria; reconstruir el esquema esperado desde migraciones; evaluar el aislamiento de staff y la integridad de datos sociales globales; analizar la reconciliación hacia `public`; y entregar hallazgos con evidencia, matriz de pruebas futuras y plan de remediación ordenado.

## Scope

### Allowed files

- `docs/engineering/tasks/completed/WRUST-000.md`
- `docs/engineering/tasks/active/WRUST-001.md`
- `docs/engineering/tasks/completed/WRUST-001.md`
- `docs/engineering/reports/audits/WRUST_DATA_AUDIT.md`
- `docs/engineering/reports/audits/WRUST_DATA_INVENTORY.md`
- `docs/engineering/reports/audits/WRUST_SQL_QUERY_INVENTORY.md`
- `docs/engineering/PROJECT_STATE.md`
- `docs/engineering/ROADMAP.md`

El archivo `WRUST-001.md` debe existir en una única ubicación según su estado.

### Forbidden changes

No modificar código Rust, `Cargo.toml`, `Cargo.lock`, migraciones SQL, `Procfile`, configuración de despliegue o aplicación, `.gitignore`, documentación histórica, `WRUST_AUDIT.md`, ADRs existentes ni crear nuevas ADRs. No crear migraciones, dumps ni archivos temporales persistentes en el repositorio. No añadir archivos al staging, crear commits, push, cambiar de rama ni ejecutar operaciones Git destructivas.

## Requirements

- Respetar ADR-0001 a ADR-0006 sin cuestionarlas salvo contradicción técnica concreta que deba reportarse.
- No inventar semántica para AFK, recordatorios, borradores, preferencias, bloqueos, recuperaciones, integraciones u otras funcionalidades no cubiertas por las ADRs; clasificarlas como UNKNOWN cuando falte evidencia.
- Toda conclusión relevante debe incluir ruta, línea o rango, símbolo, comportamiento observado, condiciones, ADR afectada y nivel de evidencia (STATIC_CONFIRMED, POTENTIAL, UNKNOWN o NO_ISSUE_IDENTIFIED).
- Identificadores consistentes: ENT-NNN, QRY-NNN, MIG-NNN, MEM-NNN, DATA-NNN, TEST-NNN, REM-NNN.
- Severidad según impacto y condiciones de activación (CRITICAL, HIGH, MEDIUM, LOW, INFO), sin generar una nueva puntuación de preparación.
- No confundir comportamiento implementado, aprobado, riesgo estático, estado físico desconocido y recomendación futura.
- No ejecutar compilation, pruebas, migraciones, consultas, scripts, bot, red, Heroku, Discord ni leer `.env`, credenciales o secretos.
- No utilizar subagentes ni ejecutar WRUST-002.

## Implementation plan

Etapas de investigación, con evidencia suficiente antes de avanzar:

1. **A** — Inventario de superficies de persistencia (repositorios, SQL embebido, migraciones, DDL, cachés, HashMap, mutex, canales, trabajos).
2. **B** — Reconstrucción estática del esquema PostgreSQL desde migraciones; distinguir esperado, histórico, condicional y referenciado sin definición.
3. **C** — Clasificación semántica de entidades (GLOBAL, USER, PAIR, GUILD, GUILD_USER, UNKNOWN) con identidad lógica separada de clave física.
4. **D** — Inventario de consultas SQL con identificadores QRY-NNN, call sites y análisis de ámbito.
5. **E** — Trazabilidad de operaciones desde comandos, eventos, componentes, trabajos y callbacks hasta SQL.
6. **F** — Auditoría prioritaria de aislamiento de staff (identidad, lecturas, escrituras, reinicios, eliminaciones, permisos, configuración, procedencia histórica).
7. **G** — Auditoría de datos sociales globales (pair_key, matrimonios, besos, abrazos, rachas, bloqueos, privacidad).
8. **H** — Auditoría de migraciones hacia `public`, conflictos `ON CONFLICT DO NOTHING`, intersección de columnas, atomicidad y reejecución.
9. **I** — Inventario de estado en memoria y clasificación de durabilidad (DURABLE_REQUIRED, EPHEMERAL_ACCEPTABLE, CACHE, UNKNOWN).
10. **J** — Transacciones, concurrencia, integridad referencial, tipos de identificadores y tiempo.
11. **K** — Diseño de matriz de pruebas futuras con datos sintéticos; todas NOT_EXECUTED.
12. **L** — Plan de remediación ordenado con identificadores REM-NNN y evaluación de escalamiento a Codex.

Mantener inventarios canónicos para evitar releer archivos; registrar cobertura, exclusiones y límites.

## Acceptance criteria

- [x] WRUST-000 registrada como DONE con aprobación explícita.
- [x] Existe esta especificación persistente de WRUST-001.
- [x] Se inspeccionaron las seis ADRs aceptadas.
- [x] Se identificaron las superficies de persistencia relevantes.
- [x] Se reconstruyó el esquema esperado a partir de migraciones.
- [x] Se inventariaron y clasificaron las entidades localizadas.
- [x] Se inventariaron las consultas SQL y el SQL dinámico o no resuelto.
- [x] Se investigó la trazabilidad y el aislamiento de staff.
- [x] Se investigó la semántica global de los datos sociales y las identidades de pareja.
- [x] Se investigaron las migraciones hacia `public` y los posibles conflictos.
- [x] Se investigó la procedencia de registros históricos.
- [x] Se inventarió el estado operativo en memoria y su durabilidad.
- [x] Se analizaron transacciones y riesgos de concurrencia.
- [x] Existen matriz de pruebas futuras y plan de remediación ordenado.
- [x] Los hallazgos contienen evidencia verificable y distinguen certeza, riesgo e incertidumbre.
- [x] Existen los tres informes obligatorios con secciones completas.
- [x] Se documentaron cobertura, limitaciones y decisiones pendientes del propietario.
- [x] Se evaluó la necesidad de escalar a Codex.
- [x] No se modificó código, dependencias, migraciones ni archivos fuera del alcance.
- [x] No se accedió a base de datos ni producción; no se ejecutaron compilaciones, pruebas, commits ni push.
- [x] Las validaciones documentales fueron registradas.

## Validation plan

Validación documental: existencia y contenido de los tres informes, unicidad de identificadores, coherencia de totales del resumen con los inventarios, existencia de rutas y correspondencia de líneas citadas, revisión de enlaces relativos, `git status --short`, `git diff --stat` y `git diff --check`, revisión explícita de archivos nuevos no rastreados y comparación del estado inicial y final. No se ejecutan pruebas de Rust ni consultas SQL.

## Rollback considerations

Los cambios son documentales. La reversión consiste en restaurar los archivos autorizados a su contenido previo sin afectar cambios del propietario. No se realizan operaciones destructivas de Git ni sobre datos.

## Expected deliverables

- `docs/engineering/reports/audits/WRUST_DATA_INVENTORY.md`.
- `docs/engineering/reports/audits/WRUST_SQL_QUERY_INVENTORY.md`.
- `docs/engineering/reports/audits/WRUST_DATA_AUDIT.md`.
- Esta especificación con informe de ejecución y estado REVIEW al finalizar, o BLOCKED con punto de reanudación.

## Decisions requiring approval

- Semántica deseada de funcionalidades no cubiertas por ADR-0001 a ADR-0006.
- Procedencia y reasignación de registros históricos de staff sin evidencia de servidor.
- Cambios a claves, restricciones UNIQUE, identidad de entidades o ejecución de migraciones sobre datos existentes.
- Cualquier decisión funcional que pueda debilitar el aislamiento por servidor o la identidad social global.

## Execution report

### Changed files

- Actualizado: `docs/engineering/tasks/completed/WRUST-000.md` (cierre DONE con aprobación).
- Creado: `docs/engineering/tasks/active/WRUST-001.md` (movido a `completed/` al finalizar).
- Creados: `docs/engineering/reports/audits/WRUST_DATA_AUDIT.md`, `WRUST_DATA_INVENTORY.md`, `WRUST_SQL_QUERY_INVENTORY.md`.
- Actualizados: `docs/engineering/PROJECT_STATE.md`, `docs/engineering/ROADMAP.md`.
- Preservados: `AGENTS.md`, `WRUST_AUDIT.md`, `docs.zip`, ADRs, migraciones y código fuente.

### Validation results

- Tres informes creados, no vacíos, con las secciones obligatorias.
- 20 entidades, 79 consultas únicas, 3 migraciones y 3 estados en memoria inventariados; los totales coinciden entre informes. Corrección de WRUST-002: el resumen original indicaba 81.
- Identificadores ENT, QRY, MEM, DATA, TEST y REM únicos y referenciados entre informes.
- Rutas y líneas citadas verificadas por lectura directa.
- `git status --short`, `git diff --stat` y `git diff --check` ejecutados; sin errores de diff.
- Enlaces relativos revisados; sin secretos incluidos.

### Remaining risks

- Estado físico desconocido de schemas, tablas, registros, conflictos y backups.
- Riesgo CRITICAL de borrado entre servidores y riesgos HIGH de configuración global, agregación global y procedencia histórica.
- Riesgo de omisión silenciosa de filas en la migración de consolidación.

### Blockers

Ninguno que impida la auditoría estática. Las operaciones sobre datos reales quedan bloqueadas a la espera de autorización, decisiones del propietario y ensayo aislado.

### Unspecified decisions

OWN-001 a OWN-006 en el informe principal: AFK, durabilidad de recordatorios y borradores, semántica de bloqueos, procedencia de registros históricos de staff, comandos globales de prueba y política de zona horaria.

## Review

- Reviewer: pendiente de asignación; coordinador/propietario.
- Approval: pendiente; no se declara aprobación del propietario.
- Notes: informe principal en `reports/audits/WRUST_DATA_AUDIT.md`; escalamiento a Codex CONDITIONAL para REM-005 y REM-007. WRUST-002 queda propuesto, no ejecutado.
