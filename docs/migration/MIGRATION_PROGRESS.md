# Seguimiento de migración — RustBot

**Fecha de actualización:** 2026-11-15 (corrección de contexto + traslado).  
**Estado:** Fase 8 preparada. B20/B21 resueltos para estructura aislada; **49 tests verdes**. Staging documentado, sin desplegar. El veredicto de producción sigue sujeto a validación real de Discord/OAuth/datos.

## 1. Rutas oficiales

| Elemento | Ruta |
|---|---|
| Repositorio Rust de destino | `/home/aron/Documents/rustbot` |
| Repositorio Python de referencia | `/home/aron/Documents/westbot` |
| Repositorio Git activo | `/home/aron/Documents/rustbot` |
| Rama activa | `main` |
| Remoto Rust | `https://github.com/4ronpy/wrust-bot.git` |
| Remoto Python | `https://github.com/4ronpy/westbot.git` |

Todo cambio Rust, prueba, migración local y documentación de implementación debe ejecutarse en `/home/aron/Documents/rustbot`. El repositorio Python es únicamente fuente de referencia funcional.

## 2. Estado del traslado

- Se movieron desde el repositorio Python a RustBot, sin copiar repositorio ni historiales:
  - `Cargo.toml`, `Cargo.lock`
  - `src/`, `tests/`, `migrations/`
  - documentación de migración/auditoría indicada abajo
- El paquete y binario se renombraron de `westbot` a `rustbot`.
- El scaffold anterior `/ping` se conservó en `docs/legacy/rustbot_ping_scaffold.rs.txt`.
- El repositorio Python quedó sin `Cargo.toml`, `Cargo.lock`, `src/`, `tests/`, `migrations/` ni `target/` de Rust.
- No se movió ni modificó código Python funcional. Los cambios tracked preexistentes en el repo Python permanecen intactos.

## 3. Verificación en RustBot

```bash
cargo fmt -- --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
env -u DATABASE_URL cargo test --all-targets --all-features
RUSTBOT_TEST_DATABASE_URL=postgres://.../rustbot_test cargo test --all-targets --all-features
```

Resultado: **49 tests verdes**, Clippy sin warnings, `cargo check` correcto. Las pruebas de integración solo usan `RUSTBOT_TEST_DATABASE_URL` (loopback y DB con `test`); nunca recurren a `DATABASE_URL`.

## 4. Implementación integrada

- 71 comandos individuales, 2 grupos raíz, 1 subgrupo y 30 subcomandos hoja.
- Árbol verificado: 73 raíces, 104 nodos totales, 16 subcomandos Spotify (incluido `whitelist`) y 12 de Staff.
- Persistencia: canal/config, comandos, staff, Dyno, tickets, reportes, relaciones, matrimonio, bloqueos y Spotify.
- Eventos: AFK, bienvenida/despedida, ban, Dyno/tickets, reportes con adjunto, recordatorios.
- Integraciones: GIFs, imágenes `ship`/`perfil`, Spotify OAuth/callback.
- Migraciones explícitas: `rustbot migrate` o `RUSTBOT_RUN_MIGRATIONS=1`.
- Registro global explícito: `RUSTBOT_REGISTER_GLOBAL_COMMANDS=true`.
- Callback Spotify opt-in: `RUSTBOT_SPOTIFY_ENABLE_WEB=true` o `SPOTIFY_ENABLE_WEB=1`.

## 5. Documentación autorizada

- `docs/PROJECT_RELATIONSHIP.md`
- `docs/migration/MIGRATION_MASTER_PLAN.md`
- `docs/migration/COMMANDS_PARITY.md`
- `docs/migration/MIGRATION_BLOCKERS.md`
- `docs/migration/MIGRATION_PROGRESS_WESTBOT_PORT.md` (detalle de implementación y pruebas)
- `docs/migration/WESTBOT_PARITY_WESTBOT_PORT.md`
- `docs/migration/MIGRATION_ROADMAP.md`
- `docs/migration/DATA_MIGRATION_PLAN.md`
- `docs/migration/BLOCKERS_AND_DEPENDENCIES.md`
- `docs/migration/TESTING_STRATEGY.md`
- `docs/audit/ARCHITECTURE_REVIEW.md` y documentos de auditoría trasladados
- `docs/deployment/STAGING_SETUP.md`
- `docs/architecture/westbot-port/` y `docs/database/westbot-port/` para documentos que colisionaban con la documentación previa de RustBot

## 6. Conexión a PostgreSQL de Heroku

La conexión se toma de `DATABASE_URL` (o `RUSTBOT_DATABASE_URL`), sin credenciales hardcodeadas:

- Heroku inyecta `DATABASE_URL`; también se admite `DATABASE_URL` desde `.env` local.
- Para Heroku Postgres, incluir `?sslmode=require` en la URL si el proveedor lo exige.
- No se ejecutan migraciones automáticamente. Usar `rustbot migrate` o `RUSTBOT_RUN_MIGRATIONS=1` de forma explícita y aprobada.
- No se ha conectado ni migrado ninguna base de producción durante esta corrección.

## 6.1 Bloqueador de schema pendiente

La decisión de usar la misma instancia PostgreSQL vía `DATABASE_URL` está tomada. Queda pendiente la separación física/lógica de tablas:

- `AGENTS.md` y `docs/PROJECT_RELATIONSHIP.md` describen `shared`/`bot2`.
- La implementación trasladada usa `public` con nombres de WestBot.
- No se cambió el schema para no inventar estructuras ni romper datos.

La conexión y las pruebas se hicieron contra bases aisladas. **No se debe ejecutar la migración baseline sobre la base de Heroku sin backup, comparación de schema y aprobación.**

## 6.1 Resolución de B20/B21

- **B20 resuelto para código:** migración crea solo `shared` y `bot2`; 6 tablas sociales en `shared`, 12 exclusivas en `bot2`; ninguna escribe en `bot1`. Queries calificadas y test de aislamiento.
- **B21 resuelto para estructura:** comparación aislada contra `westbot_schema.sql` sin diferencias de columnas, tipos, nulabilidad, defaults, claves, únicos, secuencias, nombres/columnas de índices.
- El dump es schema-only: no contiene filas; no se pudo probar preservación de datos.
- Migración aplicada en `rustbot_staging_test`; tests ejecutados contra ella.
- Próximo: validar contra backup real si se migrarán datos y ejecutar smoke test en Discord.

## 6.2 Resultado de la auditoría final

- Informe completo: `docs/migration/MIGRATION_FINAL_AUDIT.md`.
- 165 unidades auditadas: 163 implementadas/integradas, 7 probadas con lógica real de stores, 2 pendientes y 24 bloqueadas para validación real.
- 104/104 nodos de comando integrados; 0 comandos probados funcionalmente en Discord.
- **BLOQUEADO para producción** por ausencia de schema/backup con datos, smoke test de Discord, OAuth real y auditoría de dependencias; B20/B21 quedaron resueltos para estructura aislada.
- Sin `cargo audit` ejecutado; dependencias duplicadas conocidas y MSRV corregido a 1.89.
- Correcciones menores aplicadas: redacción total de token/config/tokens Spotify, autorización de botones de canal y help, `ping` sin alias, `GUILD_MODERATION` vía evento central, ban log configurable, paginación de ayuda, inventario Python completo de memes/ahorcado/palabra, y tests aislados que no usan `DATABASE_URL`.

## 6.3 Preparación de staging

- `docs/deployment/STAGING_SETUP.md` contiene app/token/DB nuevos, buildpack, Config Vars, migración manual, escalado worker, logs, apagado y rollback.
- `cargo build --release --locked` verificado; binario `target/release/rustbot` verificado con `migrate` en `rustbot_release_test`.
- `.env.example` documenta variables sin secretos.
- Procfile: `worker: ./target/release/rustbot`; sin web dyno ni fase release.
- No se ejecutó push, Heroku, migración real ni cambio de Config Vars.

## 6.4 Pre-staging final

- `cargo fmt`, `check`, `clippy` y 49 tests verdes contra `rustbot_staging_test`.
- `cargo deny check` verde con `deny.toml`; `cargo audit` deja 1 advisory en `libsqlite3-sys` de la dependencia opcional `sqlx-sqlite` no enlazada (B22).
- Migración manual/no automática, registro guild-only con global desactivado, Procfile/binario release coincidentes y sin escrituras a `bot1`/`public`.
- Fixture sintético: `tests/fixtures/staging_seed.sql`.
- Pendiente de ejecución real: smoke Discord, OAuth/GIF/imágenes, backup con datos, API key Python y diferencias funcionales documentadas.

## 7. Próxima tarea

1. Decidir el schema destino (`public` provisional o `shared`/`bot2`) y reconciliar la baseline con el dump real.
2. Comparar la migración baseline con un dump real restaurado en entorno aislado.
3. Ejecutar smoke tests en guild/token aislados.
4. Probar OAuth Spotify, imágenes y permisos reales.
5. Desplegar staging solo siguiendo `docs/deployment/STAGING_SETUP.md`, con app/token/DB nuevos.
6. No ejecutar migraciones sobre producción.
