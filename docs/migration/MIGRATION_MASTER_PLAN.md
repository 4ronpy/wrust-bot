# Plan maestro de migración — WestBot Python a Rust

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

**Fecha:** 2026-11-14.  
**Alcance:** WestBot (Bot 1). Cheese Studio (Bot 2) queda fuera.  
**Estado arquitectónico:** propuesta definitiva de monolito modular; **NO APROBADA PARA CORTE** mientras sigan abiertos los bloqueadores críticos de `docs/audit/ARCHITECTURE_REVIEW.md`.

**Arquitectura objetivo:** un proceso Rust stable con Serenity + Poise, Tokio, Reqwest, Serde, SQLx/PostgreSQL, Axum en el mismo proceso solo para callback Spotify, Tracing, Thiserror y Anyhow. No usar microservicios ni dividir dominios en crates separados.

> Este documento integra y da prioridad a la información de `WESTBOT_PARITY.md`, `MIGRATION_ROADMAP.md`, `BLOCKERS_AND_DEPENDENCIES.md`, `TESTING_STRATEGY.md` y `DATA_MIGRATION_PLAN.md`. No las duplica: consulta esos documentos para detalles técnicos.

---

## 1. Estado actual (línea de base)

- **Código Python:** compilable (`python -m py_compile` pasó en Fase 1); referencia fuente, no se verificó arranque/runtime en esta revisión.
- **Código Rust:** trasladado a `/home/aron/Documents/rustbot` en la corrección de contexto de 2026-11-15. Este documento describe la implementación ya compilada y probada allí; no reside en el repositorio Python.
- **Documentación:** contiene contradicciones que la revisión Fase 2 registra abajo; debe leerse con los avisos de alcance y evidencia.
- **Base de datos:** el dump schema-only enumera **18 tablas candidatas de WestBot referenciadas por el código**. No prueba el schema vivo; la atribución de otras tablas del dump requiere evidencia separada.
- **Comandos declarados:** 71 comandos individuales (65 públicos + 6 ocultos), 2 grupos raíz (`spotify`, `staff`), 1 grupo anidado (`spotify whitelist`) y 30 subcomandos hoja = 104 nodos/callbacks declarados; serían 73 entradas de nivel superior si se sincronizan todos. No se verificó que el árbol Slash haya sido sincronizado.
- **Eventos/UI:** 10 listeners declarados; 2 loops con trabajo y 1 loop placeholder; 9 clases `View` + vistas temporales inline; 4 clases `Modal`. No hay vistas persistentes/reanudables verificadas.

---

## 2. Principios directores

1. **Paridad confirmada**, no supuesta. Cada funcionalidad debe pasar pruebas antes de declararse lista.
2. **Migración por dominios**, no por capa. Se entrega un dominio vertical completo (comando + persistencia + eventos + tests).
3. **Sin regresiones de seguridad.** Tokens, IDs y credenciales solo por variables de entorno; sin valores hardcodeados.
4. **Persistencia fiel.** Mismo schema de PostgreSQL, migraciones versionadas con SQLx; no inventar columnas ni tipos.
5. **Cheese Studio fuera de alcance funcional.** No migrar sus comandos/tablas exclusivas ni compartir implementación Rust con Bot 2. Conservar compatibilidad con las seis tablas sociales de `public` que Bot 2 Python también consume; no moverlas ni cambiar sus claves/tipos.
6. **Cambios pequeños y revisables.** Un PR por dominio o subdominio.
7. **Documentación viva.** Actualizar matriz de paridad y progreso tras cada dominio.

---

## 3. Fases

### Fase 0 — Fundamentos (pre-requisito)

- Crear un único paquete/binario Rust `rustbot` con módulos internos; no crear un workspace de crates por dominio.
- Configurar CI básico: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.
- Fijar versiones de dependencias y verificar compatibilidad.
- Configurar entorno de desarrollo con PostgreSQL aislado y fixture versionado.
- Crear esquema de configuración por variables de entorno (`DISCORD_TOKEN`, `DATABASE_URL`, `SPOTIFY_CLIENT_ID`, etc.).
- Implementar cliente Poise mínimo con un comando `/ping` de prueba (guild-only) para validar el pipeline.

**Entregables:** paquete compilable, CI verde, bot conecta a guild de pruebas. El toolchain actual sí está disponible (`rustc/cargo 1.96.0`, `cc` GCC 16.2.1; verificación 2026-11-14); el bloqueador es la ausencia de código Rust, no el linker.

### Fase 1 — Núcleo compartido

- Pool SQLx + fixture/migraciones iniciales a partir del schema observado, una vez definido preflight frente al schema real.
- Módulo de configuración (`config`) con validación.
- Sistema de errores (`thiserror`/`anyhow`) + tracing estructurado.
- Helpers compartidos: HTTP client con timeout y retry, validación de URLs, seguridad (redactar secretos).
- Framework de tests: unitarios, integración con PostgreSQL (`sqlx::test`), mocks de Discord.

**Entregables:** CRUD de prueba sobre PostgreSQL, tests de integración ejecutándose.

### Fase 2 — Dominios básicos y ayuda

- `basicos`: `ping`, `avatar`, `banner`, `userinfo`, `serverinfo`, `botinfo`, `afk`.
- `ayuda`: `help`, `privacidad`.
- `eventos`: listeners base (`on_ready`, `on_command_error`, `on_guild_join/remove`).

**Criterio de salida:** nueve comandos de ayuda/básicos y listeners asignados a la fase con pruebas de paridad; no basarse en el número anterior de 14.

### Fase 3 — Interacciones y relaciones

- `interacciones`: bloqueos + 27 comandos de acción social.
- `casamiento`: propuesta, pareja, divorcio, recuperación.
- `social`: `perfil`, `frase`, `ig`.

**Criterio de salida:** dominios sociales completos, incluyendo los componentes temporales observados y persistencia de pareja. No prometer recuperación de estado de views tras reinicio: Python no la implementa.

### Fase 4 — Diversión

- `diversion`: todos los minijuegos y comandos divertidos.

**Criterio de salida:** 13 comandos con generación de imágenes (`ship`) verificada.

### Fase 5 — Moderación

- `moderacion`: `clear`, `timeout`, `untimeout`, `adwarn`, listener `on_member_ban`.

**Criterio de salida:** jerarquía de roles, permisos y timeouts probados.

### Fase 6 — Staff y métricas

- `staff`: grupo completo + configuración, métricas, reportes, tracking Dyno.
- Tarea programada de recordatorios. `cleanup_old_data` es un placeholder; no implementar limpieza sin política/decisión de retención.

**Criterio de salida:** todos los subcomandos `staff` con tests de permisos y persistencia.

### Fase 7 — Configuración de canales

- `channel_config`: comandos por canal, límites, deshabilitación.

**Criterio de salida:** integración con todos los comandos anteriores que consultan `channel_configs`.

### Fase 8 — Spotify

- OAuth con state + expiración.
- Comandos de control y grupo `spotify whitelist`.
- Callback HTTP con Axum (guild-only/whitelist).

**Criterio de salida:** flujo OAuth completo probado sin exponer tokens.

### Fase 9 — Corte y operación

- Smoke tests end-to-end en guild de staging.
- Validación de intents y permisos.
- Data migration y rollback plan ejecutados en base aislada.
- Runbook de despliegue como un único proceso Rust; no usar un supervisor Python ni un buildpack Python salvo decisión de despliegue revisada por separado.
- Deprecación gradual del bot Python.

---

## 4. Priorización por riesgo y dependencias

| Orden | Dominio | Riesgo principal | Dependencias |
|---|---|---|---|
| 1 | Fundamentos + núcleo | Resuelto: código Rust trasladado a `/home/aron/Documents/rustbot` y compilado | Ninguna |
| 2 | Básicos / ayuda | Bajo | Fundamentos |
| 3 | Interacciones / relaciones | Alto: persistencia compartida, imágenes, GIFs | Fundamentos |
| 4 | Diversión | Medio: generación de imágenes, estados de juego | Fundamentos |
| 5 | Moderación | Alto: permisos, jerarquía, daño potencial | Fundamentos |
| 6 | Staff | Alto: datos sensibles, reportes, Dyno | Moderación, básicos |
| 7 | Channel config | Medio: afecta a casi todos los comandos | Básicos, diversión, interacciones |
| 8 | Spotify | Medio: OAuth, secretos, callback HTTP | Fundamentos |

---

## 5. Hitos y métricas

| Hito | Indicador de éxito |
|---|---|
| H0 — Workspace listo | `cargo build` y `cargo test` pasan en CI. |
| H1 — Primer comando guild | `/ping` responde en Discord test. |
| H2 — Persistencia real | Al menos un CRUD con PostgreSQL en tests de integración. |
| H3 — Dominio social completo | Paridad de `kiss`, `hug`, `casamiento`, `pareja`, `perfil`. |
| H4 — Moderación segura | `timeout`, `clear`, `adwarn` respetan permisos y jerarquía. |
| H5 — Staff operativo | Métricas, reportes y Dyno tracking funcionan. |
| H6 — Spotify funcional | Conexión OAuth y control de reproducción en whitelist. |
| H7 — Corte | Bot Rust reemplaza Python en producción sin pérdida de datos. |

---

## 6. Riesgos y mitigaciones

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Código Rust mal ubicado en fases anteriores | Riesgo de mezclar repositorios | Resuelto: traslado a `/home/aron/Documents/rustbot`; no queda código Rust en el repo Python |
| Falta de base de datos de desarrollo | Bloquea tests de persistencia | Levantar PostgreSQL local/contenedor con schema del dump |
| APIs de GIF cambian o fallan | Comandos sociales rotos | Mantener fallback triple; tests con mocks |
| Imagen `ship`/`perfil` requiere fuentes/assets | Salida visual diferente | Documentar fuentes exactas; usar crate de imágenes equivalente |
| `OWNER_ID` y secretos hardcodeados en Python | Riesgo de seguridad en Rust | Variables de entorno obligatorias desde Fase 0 |
| Dependencias no verificadas | Incompatibilidades | Fijar versiones exactas; CI con `cargo audit` |
| Schema compartido o clasificación incierta | Pérdida/mezcla de datos | Mantener las tablas WestBot en `public` inicialmente; no mover schemas ni migrar Cheese Studio |

---

## 7. Revisión independiente Fase 2 — decisiones definitivas

### Hallazgos que corrigen la línea base

1. La matriz contaba `spotify whitelist` como grupo raíz. Es un subgrupo de `/spotify`; hay **2 grupos raíz**, **1 subgrupo anidado** y **30 subcomandos hoja**.
2. El dump/catálogo da **18**, no 19, tablas referenciadas por el código WestBot.
3. Los 9 `View` son clases/componentes temporales, no vistas persistentes. Existen 3 construcciones inline adicionales. No hay registro de handlers persistentes ni recuperación tras reinicio.
4. Discord.py no muestra llamada `tree.sync()` en el entrypoint de WestBot; el registro Slash de producción no se puede inferir de decoradores.
5. Poise aliases son únicamente para prefijo. Discord Slash no soporta alias de comando; la paridad se evalúa por separado por modalidad.
6. `GUILD_MEMBERS` sí es necesario para los listeners join/remove presentes y cargados. Comentarios de configuración que niegan su uso son obsoletos. Las reacciones se solicitan en Python pero no tienen listener confirmado.
7. El diseño previo de mover tablas a schemas `bot1/shared/bot2` es ajeno a esta migración y se suspende: la primera fase SQLx conserva `public` y los tipos/constraints existentes. El código de Bot 2 importa los mismos stores de parejas/besos/abrazos/bloqueos, por lo que sigue siendo consumidor concurrente de seis tablas.

La lista priorizada, evidencia y estado de aprobación está en `docs/audit/ARCHITECTURE_REVIEW.md`.

### Estructura definitiva del monolito

```text
src/
  main.rs                 # composición, señales, arranque y apagado
  app.rs                  # AppState/Poise Data, wiring de servicios
  config.rs               # variables, validación y redacción
  discord/
    events.rs             # eventos Gateway
    registration.rs       # árbol de comandos y sincronización explícita
    checks.rs             # permisos, roles y jerarquía
    commands/{help,basic,channel_config,fun,interactions,relationships,
              moderation,staff,spotify}.rs
    components.rs         # botones/selects/modals temporales y autorización
    responses.rs          # respuesta slash/prefix y errores públicos
  domain/{...}.rs         # tipos e invariantes puros por dominio
  services/{...}.rs       # casos de uso que coordinan dominio/infra
  integrations/{gifs,spotify}.rs
  persistence/{pool,repositories}.rs
  jobs/{mod.rs,reminders.rs,spotify.rs}
  http/spotify_callback.rs # router Axum montado en el mismo proceso
migrations/               # SQL versionado, append-only
```

**Responsabilidades/contratos:** los comandos convierten argumentos Discord y llaman servicios; servicios reciben tipos de dominio/IDs y devuelven resultados tipados; dominio no importa Serenity, SQLx, HTTP ni Discord; repositorios reciben `&PgPool` y ejecutan SQL parametrizado; adaptadores Reqwest/Axum no deciden reglas de negocio. `AppState` comparte pool, clientes HTTP y servicios mediante `Arc`; no hay bus de eventos ni repositorio genérico sin necesidad.

### Errores

- `thiserror` para errores explícitos de dominio, persistencia e integración; variantes no exponen tokens, SQL ni payloads externos.
- `anyhow::Context` solo en composición (`main`, setup, job supervisor) para diagnóstico interno.
- Un handler central registra con `tracing` campos redactados y convierte cada clase a respuesta pública segura; `FrameworkError` de Poise cubre prefijo, slash y componentes.

### Persistencia y migraciones

- Un `PgPool` SQLx async por proceso; snowflakes como `BIGINT/i64`; no bloquear Tokio con psycopg2 o `spawn_blocking` para SQL.
- Primera migración: crear/reconciliar en schema `public` solamente las 18 tablas confirmadas contra fixture; no mover tablas ni convertir `TEXT`, fechas, `INTEGER`, secuencias o timestamps.
- Antes de aplicar una migración a una DB existente, comparar schema real con el fixture aprobado. No usar `CREATE TABLE IF NOT EXISTS` como sustituto de esa comparación.
- Migraciones nuevas son append-only, no destructivas y ejecutadas explícitamente en CI/entornos aprobados; nunca autoejecutarlas al conectar el bot.
- Consultas estáticas parametrizadas con SQLx; serialización JSON conserva columnas `TEXT`. Operaciones multi-escritura usan transacción. Añadir `FOR UPDATE`/advisory transaction lock cuando una clave no tenga constraint de unicidad y el patrón read-modify-write lo requiera; no inventar constraints.
- OAuth state se consume con `DELETE ... RETURNING` condicionado por expiración. Incrementos/recuperaciones concurrentes usan actualización SQL atómica/locks y no read-then-write sin protección.
- Tokens Spotify requieren cifrado de aplicación en reposo y redacción; definir cómo leer tokens actuales antes de cualquier migración de datos.

### Pruebas

- Unitarias de dominio con reloj/RNG inyectables.
- Integración SQLx contra PostgreSQL efímero con schema proveniente de migraciones, incluyendo concurrencia, rollback, secuencias y SQL real.
- Pruebas HTTP con mocks para GIF/Spotify; no proveedores ni secretos reales.
- Snapshot de árbol de comandos y pruebas de serialización de registro antes del Gateway; smoke tests solo en guild/token/PostgreSQL aislados.
- Pruebas Gateway por intents y permisos por separado; intents privilegiados requieren autorización Portal.

### Registro de comandos

- Una sola definición Poise por caso de uso, `prefix_command` y/o `slash_command` según contrato probado. Alias se conservan solo para `w.`; Slash usa nombre canónico, salvo que se apruebe agregar comandos Slash independientes.
- Raíces actuales: 71 comandos individuales declarados + grupos `/spotify` y `/staff`; `/spotify whitelist` es grupo anidado. Poise/Discord soportan esa estructura de un nivel.
- Registrar en guild de desarrollo durante pruebas. La publicación global es una acción explícita de release, no una tarea en cada arranque/reconnect; snapshot esperado y diff obligatorio antes de reemplazar/retirar comandos remotos.
- `hide_in_help` no equivale a excluir del árbol Slash. Los seis `test_*` requieren decisión de exposición y autorización antes de formar parte del registro de producción.
- El parent group sin subcomando puede responder en prefijo; la estructura Slash con subcomandos no permite invocar el parent solo. Documentar esta diferencia en cada grupo.

### Versiones verificadas

Docs.rs y el `Cargo.toml` oficial de Poise consultados el 2026-11-14 indican Poise 0.7.1 (`rust-version 1.82.0`) depende de Serenity 0.12.5; la compatibilidad directa queda verificada para el diseño. Usar el re-export `poise::serenity_prelude` para evitar dos versiones de Serenity. `Cargo.lock` y versiones de las demás dependencias se fijarán en la implementación con compile/test CI.

### Puerta de aprobación

La arquitectura se mantiene como **NO APROBADA PARA CORTE** hasta cerrar los bloqueadores críticos: revisar/rotar el API key literal encontrado en configuración, validar estrategia de comandos Slash (Python no muestra sincronización), y obtener schema real/backup en entorno aislado antes de cualquier operación de datos. La ausencia de Rust no impide cerrar el diseño, pero bloquea declarar compilación o paridad.

---

## 8. Documentos relacionados

- `docs/migration/WESTBOT_PARITY_WESTBOT_PORT.md` — matriz de funcionalidades WB-001..WB-042.
- `docs/migration/COMMANDS_PARITY.md` — matriz detallada de comandos/subcomandos/listeners/views.
- `docs/migration/MIGRATION_PROGRESS_WESTBOT_PORT.md` — seguimiento de avance por dominio.
- `docs/migration/BLOCKERS_AND_DEPENDENCIES.md` — bloqueadores y dependencias técnicas.
- `docs/migration/TESTING_STRATEGY.md` — estrategia de pruebas.
- `docs/migration/DATA_MIGRATION_PLAN.md` — plan de migración de datos y rollback.
- `docs/architecture/westbot-port/INTENTS_AUDIT.md` — intents requeridos.
- `docs/database/westbot_schema.sql` — schema de referencia.