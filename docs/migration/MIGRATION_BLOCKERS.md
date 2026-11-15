# Bloqueadores y riesgos de la migración — WestBot

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

**Fecha:** 2026-11-14.  
**Alcance:** migración de WestBot Python a Rust. Cheese Studio queda fuera.

Este documento resume los bloqueadores actuales identificados en la auditoría. Para dependencias técnicas detalladas ver `docs/migration/BLOCKERS_AND_DEPENDENCIES.md`.

---

## 1. Bloqueadores activos

### B1 — Código Rust y build

- **Severidad:** Resuelto en Fase 5.
- **Evidencia:** `Cargo.toml`, `src/`, `tests/` y `Cargo.lock`; `cargo fmt --check`, `cargo check`, `cargo clippy -D warnings` y `cargo test` ejecutados.
- **Impacto:** Ya no bloquea compilación, pruebas ni integración.
- **Resolución:** Paquete único `rustbot` con módulos internos y CI local. Mantener verificación en CI reproducible.
- **Responsable:** Equipo de migración.

### B2 — Toolchain presente; el informe anterior quedó obsoleto

- **Severidad:** Resuelto en el entorno actual; validar también en CI.
- **Evidencia:** Verificación 2026-11-14: `rustc 1.96.0`, `cargo 1.96.0`, GCC `cc` 16.2.1.
- **Impacto:** No bloquea compilación; sigue faltando un crate Rust que permita probar build.
- **Resolución:** Añadir target/CI reproducible y ejecutar checks cuando exista `Cargo.toml`.
- **Responsable:** Infra / desarrollador.

### B3 — Entorno PostgreSQL y schema real

- **Severidad:** Alta parcialmente mitigada.
- **Evidencia:** Existe PostgreSQL 18.6 aislado en `/tmp/opencode/westbot_pgdata` y una migración baseline; no hay dump real, backup restaurado ni fixture versionado en el repositorio.
- **Impacto:** Las pruebas de integración corren, pero no prueban el schema vivo ni datos reales.
- **Resolución:** Obtener dump/backup aprobado, restaurarlo en una base aislada y comparar columnas/tipos/índices antes de producción. Añadir script reproducible de PostgreSQL para CI.
- **Responsable:** Equipo de migración / DBA.

### B12 — Registro Slash Python no probado y posiblemente ausente

- **Severidad:** Alta.
- **Evidencia:** No se encontró `tree.sync()` en `bot1_main.py`; los decoradores solo registran comandos en el árbol local de discord.py.
- **Impacto:** No se puede afirmar que las declaraciones híbridas estén publicadas o sean invocables como Slash en producción.
- **Resolución:** Snapshot del árbol local y verificación en guild/token de prueba. En Rust, sincronización explícita de guild durante pruebas y global solo como acción de release aprobada.

### B13 — Valor literal con apariencia de API key en configuración

- **Severidad:** Crítica hasta confirmar/rotar.
- **Evidencia:** Fallback literal para Tenor en `config/bot1_config.py` y `config/config.py` (no reproducido en este documento).
- **Impacto:** Si es una credencial activa, está expuesta en el repositorio; una variable de entorno opcional no elimina el valor por defecto.
- **Resolución:** Propietario confirma si es real; si lo es, revocarla/rotarla y retirar el fallback del código Rust. No copiar secretos ni valor a logs/docs.

### B14 — Operaciones concurrentes no atómicas

- **Severidad:** Alta para migración de persistencia.
- **Evidencia:** `KissStore` y `MarriageStore` hacen lecturas seguidas de escrituras para contadores/recuperaciones; `StaffMetricsDB` usa SELECT-then-INSERT sin unique `(user_id,date)`; `tickets.participants` es JSON en TEXT con read-modify-write; state OAuth usa SELECT y DELETE separados.
- **Impacto:** Rachas/contadores perdidos, cuota mensual excedida, duplicación de métricas, participantes sobrescritos o replay de state con solicitudes concurrentes.
- **Resolución:** Implementado en Rust: transacciones, advisory locks por pareja/usuario-fecha, incrementos atómicos y `DELETE ... RETURNING` para OAuth. Probado en integración PostgreSQL. Falta prueba de concurrencia bajo carga y smoke test real.

### B15 — Conflicto de diseño de schemas y posible pérdida de datos

- **Severidad:** Alta.
- **Evidencia:** `docs/database/westbot-port/SQLX_MIGRATION_DESIGN.md` y `DATA_ISOLATION_AUDIT.md` proponen mover datos a `bot1/shared/bot2`, cambiar `search_path` y abarcar Bot2. Seis tablas de relaciones/interacciones en realidad son consumidoras compartidas por ambos procesos.
- **Impacto:** `ALTER TABLE SET SCHEMA` cambia resolución de nombres de Python y rompería Bot 2 y su acceso a esas seis tablas; el dump no demuestra estado vivo.
- **Resolución:** El plan maestro Fase 2 suspende esas instrucciones. Mantener `public`, keys y tipos para las seis tablas sociales en la primera migración Rust; verificar schema/restauración aislada y requerir aprobación antes de cualquier cambio estructural.

### B16 — OAuth state puede aceptarse concurrentemente más de una vez

- **Severidad:** Alta.
- **Evidencia:** `utils/spotify_store.py:_consume_state_sync` hace `SELECT`, luego `DELETE`, y después `COMMIT`; dos transacciones pueden leer la fila antes de que cualquiera la elimine.
- **Impacto:** Replay concurrente del mismo state antes del commit y emisión concurrente de tokens.
- **Resolución:** Implementado con `DELETE ... RETURNING` y prueba de un solo consumo (`oauth_state_consumed_once`). Falta prueba concurrente explícita con dos consumidores simultáneos.

### B17 — SQL de comandos de prueba no es compatible con tipo `DATE`

- **Severidad:** Media (ruta oculta de prueba).
- **Evidencia:** `KissStore._force_set_kisses_sync` inserta `last_kiss_date=''` en columna `DATE` cuando no existe fila.
- **Impacto:** `test_setkisses` puede fallar en ese camino por conversión de fecha inválida.
- **Resolución:** Implementado: `force_set_kisses` no inserta cadena vacía en `DATE`; el comando de prueba usa el repositorio seguro.

### B18 — `staff clear_stats` no borra todas las familias descritas

- **Severidad:** Media (semántica de operación destructiva).
- **Evidencia:** `ConfirmClearStatsView` elimina `staff_metrics`, `dyno_commands`, `staff_reports`, `report_logs`, pero no `tickets` ni `ticket_activity_logs`.
- **Impacto:** La confirmación promete más que lo que borra; ampliar el borrado al migrar eliminaría historial que hoy se conserva.
- **Resolución:** Para paridad, replicar exactamente las cuatro tablas actuales y documentar el límite. Cambiarlo requiere decisión de producto, backup y aprobación; no ejecutar en producción en esta fase.

---

## 2. Bloqueadores de seguridad

### B4 — IDs y secretos hardcodeados en el código Python

- **Severidad:** Alto.
- **Evidencia:**
  - `cogs/casamiento.py`: `OWNER_ID = 901132193185820682` en comandos de testing.
  - `cogs/spotify.py`: `OWNER_ID` usado para whitelist.
  - URLs/tokens no se listan aquí por seguridad.
- **Impacto:** Riesgo de filtración y de comportamiento no portable.
- **Resolución:** Variables de entorno obligatorias; validar al inicio; fallar si faltan.
- **Responsable:** Seguridad / equipo Rust.

### B5 — Tokens de Spotify almacenados en texto plano

- **Severidad:** Alto.
- **Evidencia:** `spotify_tokens` contiene access/refresh tokens `TEXT` sin cifrado de aplicación; el callback también devuelve detalles de excepción al navegador.
- **Impacto:** Replay o exposición de tokens.
- **Resolución:** Mantener state aleatorio de un solo uso y atómico, no revelar errores externos, cifrar tokens a nivel de aplicación con key separada, y definir lectura/rotación antes de migrar datos. PKCE solo tras verificar soporte actual de Spotify y compatibilidad OAuth.
- **Responsable:** Equipo Rust.

---

## 3. Bloqueadores funcionales / de paridad

### B6 — Generación de imágenes (`ship`, `perfil`)

- **Severidad:** Medio-Alto.
- **Evidencia:** Python usa Pillow con fuentes y assets locales. No existe equivalente seleccionado en Rust.
- **Impacto:** Salida visual puede diferir; puede bloquear dominios sociales.
- **Resolución:** Elegir crate de imágenes (`image`, `resvg`, `skia-safe`, etc.) y documentar assets/fuentes exactos.
- **Responsable:** Implementación / diseño.

### B7 — Dependencia de proveedores externos de GIF

- **Severidad:** Medio.
- **Evidencia:** `utils/nekosapi_handler.py` con fallback triple (OtakuGIFs → Nekos.best → waifu.pics → Tenor estático).
- **Impacto:** Cambios en APIs pueden afectar hasta 27 comandos de acción social.
- **Resolución:** Tests con mocks + monitoreo de respuestas; mantener fallback actualizado.
- **Responsable:** Implementación.

### B8 — Comandos de prueba owner-only con owner ID hardcodeado

- **Severidad:** Medio.
- **Evidencia:** Los 6 comandos `test_*` comprueban `ctx.author.id == OWNER_ID`, pero el ID está hardcodeado en `cogs/casamiento.py`; los no-owner reciben retorno silencioso. `hidden=True` los oculta de help, no demuestra que estén excluidos del registro Slash.
- **Impacto:** Permiten mutar estado real para el owner y pueden aparecer en el árbol de comandos. Hay que reproducir el check solo si se decide conservarlos.
- **Resolución:** Implementado: `WESTBOT_OWNER_IDS` configurable, comandos `test_*` owner-only y `hide_in_help`. Falta decisión de producto sobre su presencia en el registro global de producción.
- **Responsable:** Producto / seguridad.

---

## 4. Riesgos arquitectónicos

### B9 — Seis tablas sociales compartidas con el consumidor Bot 2

- **Severidad:** Alta.
- **Evidencia:** `cogs_bot2/{casamiento,interacciones,social}.py` importa `utils/{kiss,hug,marriage,interaction_block}_store.py`; ambas aplicaciones operan esas mismas seis tablas.
- **Impacto:** Bot 2 Python también importa los stores de relaciones/interacciones. Mover, renombrar o cambiar tipos/keys puede romper esas funcionalidades aunque Bot 2 esté fuera del alcance de implementación.
- **Resolución:** Mantener las seis tablas sociales en `public`, preservar pair_key/tipos/semántica y probar concurrencia. No migrar Cheese Studio ni sus tablas exclusivas; no mover schemas ni separar datos.
- **Responsable:** Arquitecto / DBA.

### B10 — Transición de `discord.py` sync-encapsulado a Serenity/Poise async

- **Severidad:** Medio.
- **Evidencia:** Python usa `psycopg2` (sincrónico) dentro de corutinas con `loop.run_in_executor`; Rust usará SQLx totalmente async.
- **Impacto:** Posibles deadlocks o fugas de conexión si no se gestiona el pool correctamente.
- **Resolución:** Usar `sqlx::Pool`, transacciones explícitas, tests de carga y cancelación.
- **Responsable:** Equipo Rust.

### B11 — Comando `staff cleanup_old_data` sin implementación real

- **Severidad:** Bajo.
- **Evidencia:** Tarea declarada en `cogs/staff.py` como placeholder.
- **Impacto:** No hay paridad que replicar; requiere decisión de producto.
- **Resolución:** Definir política de retención antes de migrar.
- **Responsable:** Producto.

---

## 5. Dependencias externas a validar

| Dependencia | Uso | Riesgo |
|---|---|---|
| `discord.py` 2.6.4 | Bot Python actual | Bloquea evolución; no hay soporte Rust |
| `psycopg2-binary` | Pool sync | Reemplazo por SQLx |
| `aiohttp` | HTTP general | Reemplazo por `reqwest` |
| `Pillow` | Imágenes `ship`/`perfil` | Reemplazo por crate de imágenes |
| OAuth manual (`aiohttp`) | Spotify | `reqwest` + callback Axum en el mismo proceso |

---

## 6. Checklist de desbloqueo

- [x] Paquete Rust `rustbot` creado y compilable.
- [x] Toolchain Rust/C disponible en el entorno actual; CI reproducible pendiente.
- [x] Verificaciones locales `fmt`, `clippy` y tests ejecutadas. CI remota pendiente.
- [ ] Variables de entorno documentadas; sin secretos hardcodeados.
- [x] PostgreSQL 18.6 aislado con migración baseline aplicada.
- [x] Datos sintéticos únicos por prueba; fixture versionado pendiente.
- [ ] Decisiones sobre imágenes y assets tomadas.
- [x] 18 tablas validadas contra dump schema-only; 6 en `shared`, 12 en `bot2`; sin `bot1` ni tablas Rust en `public`.
- [ ] Aprobación de seguridad para OAuth Spotify y comandos owner.
- [ ] Confirmar que la clave literal de Tenor es inválida o rotada; retirar el fallback.
- [ ] Verificar árbol y sincronización Slash en guild aislado (árbol Rust verificado: 104 nodos).
- [x] Contratos SQL Rust corregidos con transacciones/advisory locks/`DELETE RETURNING` y pruebas de integración.
- [x] Documentos históricos marcados como no aplicables; baseline reconciliada con dump schema-only.

---

## 7. Documentos relacionados

- `docs/migration/BLOCKERS_AND_DEPENDENCIES.md`
- `docs/migration/MIGRATION_MASTER_PLAN.md`
- `docs/migration/MIGRATION_PROGRESS_WESTBOT_PORT.md`
- `docs/migration/TESTING_STRATEGY.md`
- `docs/migration/DATA_MIGRATION_PLAN.md`
- `docs/architecture/westbot-port/INTENTS_AUDIT.md`
- `docs/audit/ARCHITECTURE_REVIEW.md`


## 8. Integración Fase 5 — pendientes de validación

- Smoke test de comandos slash/prefix en guild/token aislados.
- OAuth Spotify real con credenciales y dispositivo Premium.
- Verificación de permisos, jerarquía de roles y componentes/modales en Discord.
- Prueba de concurrencia con múltiples procesos Rust y Bot 2 Python sobre las seis tablas sociales compartidas.
- Confirmar que no se ejecutan migraciones automáticamente: ahora requieren `rustbot migrate` o `WESTBOT_RUN_MIGRATIONS=1`.

### B20 — Contradicción de schema/alcance entre RustBot y la implementación trasladada

- **Severidad:** Resuelto para código y migración; residual solo para datos compartidos reales.
- **Evidencia:** la migración crea únicamente `shared` y `bot2`. Las 6 tablas sociales están en `shared`; las 12 tablas exclusivas en `bot2`. No se crea `bot1`. Las queries Rust están calificadas explícitamente. Una prueba de integración verifica 18 tablas en `bot2`/`shared`, cero tablas de negocio en `public` y ausencia de `bot1`.
- **Resolución:** No se copian datos desde `public` en esta fase. La eventual carga de datos compartidos desde la base Python requiere backup/restauración aislada y aprobación; nunca se escribirá en `bot1`.
- **Responsable:** Arquitectura / DBA / propietario del proyecto.

### B21 — Compatibilidad de la migración con el dump

- **Severidad:** Resuelto para estructura en base aislada; residual para datos vivos.
- **Evidencia:** el dump `docs/database/westbot_schema.sql` se restauró en `rustbot_schema_dump`; la migración se aplicó en `rustbot_staging_test`. La comparación de las 18 tablas confirmó coincidencia de columnas, tipos, nulabilidad, defaults, claves primarias, restricción única de `tickets.ticket_id`, secuencias y nombres/columnas de índices. El dump no contiene filas (`COPY`/`INSERT`: 0).
- **Resolución:** Estructura validada. No se pudo probar preservación de filas porque el dump es schema-only. No ejecutar sobre producción; obtener backup real si se migrarán datos.


## 9. Cierre de preparación staging

- B20 resuelto para código/migración: `shared` y `bot2` únicamente.
- B21 resuelto para estructura: comparación sin diferencias en 18 tablas contra dump schema-only.
- Migración probada en `rustbot_staging_test`; 49 tests verdes.
- Sigue pendiente: datos reales/backup, smoke test Discord, OAuth real, `cargo audit` y diferencias funcionales documentadas.
- Procedimiento: `docs/deployment/STAGING_SETUP.md`.


### B22 — Advisory de auditoría en dependencia opcional no enlazada

- **Severidad:** Media/política, no de runtime.
- **Evidencia:** `cargo audit` reporta `RUSTSEC-2026-0459` para `libsqlite3-sys 0.30.1`. El paquete entra en `Cargo.lock` por la dependencia opcional `sqlx-sqlite`, pero `cargo tree --target all -i libsqlite3-sys` no encuentra ruta compilada y el binario usa solo PostgreSQL.
- **Impacto:** No hay código SQLite enlazado ni ruta de ejecución afectada. Una política que exija `cargo audit` limpio fallará igualmente.
- **Resolución:** Actualizar SQLx cuando publique una combinación con `libsqlite3-sys >= 0.39`; mientras tanto, usar `cargo audit --ignore RUSTSEC-2026-0459` con esta justificación y revisar la excepción al actualizar. `cargo deny check` pasa con `deny.toml`.
- **Responsable:** Dependencias / seguridad.
