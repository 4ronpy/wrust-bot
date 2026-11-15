# Plan de migración de datos

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

No se ejecuta ninguna operación en PostgreSQL real en esta fase.

## Alcance de datos

Usar el catálogo verificado en `docs/architecture/DATA_DESIGN.md`:

- `channel_configs`, `command_usage`
- `staff_metrics`, `dyno_commands`, `tickets`, `staff_reports`, `staff_config`, `report_logs`, `ticket_activity_logs`
- `marriage_state`, `marriage_recoveries`, `kiss_stats`, `kiss_recoveries`, `hug_stats`, `interaction_blocks`
- `spotify_tokens`, `spotify_oauth_state`, `spotify_whitelist`

No migrar tablas de Cheese Studio (`guild_config`, `cases`, `appeals`, `prebans`, paneles de tickets/sugerencias) salvo que el schema real demuestre que una tabla compartida pertenece a WestBot. Esa decisión requiere evidencia de despliegue.

## Evidencia disponible

Existe `docs/database/westbot_schema.sql`, un dump schema-only del repositorio. Sirve como evidencia declarada de estructura, no como conexión ni snapshot operativo actual. Incluye objetos internos de Heroku y tablas ajenas a WestBot; debe filtrarse conceptualmente y compararse con un dump actual antes de generar SQLx.

## Precondiciones

1. Identificar instancia, propietario y ventana de mantenimiento.
2. Obtener dump lógico y, si aplica, backup físico mediante procedimiento del proveedor.
3. Verificar checksum, tamaño, fecha, restauración en PostgreSQL aislado y conteos/checksums por tabla.
4. Congelar el schema vivo con `pg_dump --schema-only` o equivalente aprobado; el archivo del repositorio no sustituye este paso y no debe ejecutarse desde este agente.
5. Comparar schema real con `DATA_DESIGN.md`: tipos, defaults, columnas añadidas, índices, constraints, extensiones y permisos.
6. Definir política para tokens Spotify: cifrado/rotación antes de cualquier copia.

## Migraciones SQLx

- Crear archivos versionados e inmutables solo después del diff de schema.
- Separar baseline existente de cambios Rust nuevos; no recrear tablas existentes a ciegas.
- Usar PostgreSQL como único driver y transacciones explícitas.
- Validar con SQLx contra una restauración aislada, no contra producción.
- Prohibir `DROP`, truncado o fusión de tablas sin revisión y backup aprobado.
- Registrar checksum de migraciones y resultado de `sqlx migrate info` en el runbook.

## Compatibilidad de transición

La transición de WestBot no debe ejecutar su Python y Rust simultáneamente con el mismo token. Cheese Studio conserva su proceso/token fuera del alcance; hoy comparte seis tablas sociales mediante los mismos stores Python, por lo que el Rust de WestBot debe conservar su schema y semántica para interoperar con ese consumidor.

1. Mantener Python como versión activa.
2. Crear entorno Discord de pruebas, token separado y PostgreSQL restaurado/anonimizado.
3. Validar Rust completamente en entorno separado.
4. Preparar migraciones sobre una copia y realizar ensayo de restore/rollback.
5. En ventana de cambio, detener Python, verificar que no quedan jobs activos, hacer backup final y aplicar migraciones aprobadas.
6. Iniciar una única instancia Rust y observar Gateway, comandos, jobs y DB.

Durante la transición no hacer doble escritura de WestBot ni permitir dos instancias WestBot ejecutando reminders/OAuth/jobs. Bot 2 puede seguir escribiendo las seis tablas sociales una vez validada la compatibilidad; cualquier DDL/copia de filas que toque esas tablas requiere coordinación/pausa aprobada de Bot 2. Esta fase no toca producción ni coordina un corte real.

## Migración de filas

- Mantener snowflakes como BIGINT sin transformar.
- Conservar `pair_key` exactamente mientras se verifica su normalización por IDs ordenados.
- No cambiar `TEXT` a `JSONB`, ni timestamps TEXT a timestamptz, sin plan de conversión y pruebas de formato.
- Validar unicidad y filas huérfanas lógicas, especialmente `command_id`, `report_id` y `ticket_id`, porque no hay FK declaradas.
- Para `interaction_blocks.json`, realizar import idempotente a una copia; no borrar el archivo legacy hasta verificar conteos y restore. El Python actual sí intenta borrarlo tras inserciones, pero Rust no debe repetir esa acción sin aprobación.
- Excluir states OAuth expirados; tokens activos requieren prueba de refresh y rotación segura.

## Validación post-migración

Para cada tabla comparar:

- conteo total;
- conteo por clave/fecha/status;
- min/max de IDs y timestamps;
- checksum de filas normalizadas sin secretos;
- constraints e índices esperados;
- lectura de casos representativos y escritura transaccional en entorno aislado.

No registrar valores de `access_token`, `refresh_token`, contenido de reportes ni credenciales en estas evidencias.

## Rollback

- Si falla antes de activar Rust: descartar entorno de prueba y conservar Python activo.
- Si falla durante ventana: detener Rust, restaurar backup final en la instancia de rollback o revertir solo migraciones reversibles aprobadas, y volver a iniciar Python una sola vez.
- No intentar rollback destructivo sobre producción sin backup restaurado y decisión explícita.
- Invalidar/rotar credenciales OAuth si Rust pudo emitir o almacenar tokens antes del rollback.

## Criterio de seguridad

No se considera migración de datos completada hasta demostrar restore íntegro, conteos equivalentes, ausencia de doble ejecución y capacidad de rollback hacia Python sin pérdida.