# Auditoría final — WestBot Python → Rust

**Fecha:** 2026-11-15.  
**Repositorio Rust auditado:** `/home/aron/Documents/rustbot` (rama `main`, HEAD `1031904`, antes de los cambios de esta auditoría).  
**Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura; no modificado).  
**Alcance:** 71 comandos individuales, 2 grupos raíz, 1 subgrupo, 30 subcomandos hoja, listeners, jobs, componentes, persistencia, integraciones, seguridad y preparación para producción.

## A. Resumen ejecutivo

**Veredicto: `BLOQUEADO`.**

El código compila, pasa Clippy y las pruebas disponibles. La implementación cubre el inventario de 104 nodos de comando y los stores principales tienen pruebas reales contra PostgreSQL aislado. Sin embargo, no puede declararse terminada ni desplegarse porque:

1. La separación de schemas `shared`/`bot2` ya está implementada y validada en PostgreSQL aislado; no se ha validado contra un backup real con datos.
2. La estructura de la migración coincide con el dump schema-only en columnas, tipos, defaults, claves e índices; el dump no contiene filas para probar preservación de datos.
3. No hay schema vivo ni backup con datos restaurado.
4. No existe smoke test en guild/token aislados ni verificación de los 104 comandos en Discord.
5. Spotify y los proveedores externos no se probaron con servicios reales.
6. Persisten diferencias funcionales locales (toogle de avatar/banner, paginación, modales de reporte, cooldown exacto).

La arquitectura modular está implementada y es coherente para continuar, pero la migración **no está lista para producción**.

## B. Estadísticas

Se auditaron **165 unidades**:

| Categoría | Total | Implementadas | Integradas | Probadas | Pendientes | Bloqueadas para producción |
|---|---:|---:|---:|---:|---:|---:|
| Nodos de comando | 104 | 104 | 104 | 0 | 0 | 0 |
| Listeners/eventos | 10 | 10 | 10 | 0 | 0 | 0 |
| Jobs | 3 | 2 | 2 | 0 | 1 | 0 |
| Componentes/UI | 16 | 15 | 15 | 0 | 1 | 0 |
| Stores/repositorios | 8 | 8 | 8 | 7 | 0 | 0 |
| Tablas PostgreSQL | 18 | 18 | 18 | 0 | 0 | 18 |
| Integraciones externas | 6 | 6 | 6 | 0 | 0 | 6 |
| **Total** | **165** | **163** | **163** | **7** | **2** | **24** |

**Interpretación:** “Integrada” significa conectada al registro, eventos o persistencia. No equivale a “probada”. “Bloqueadas para producción” es un subconjunto de las integradas que no puede validarse contra el entorno real; no se suma dos veces.

- **Comandos originales:** 104 nodos (71 individuales + 2 grupos raíz + 1 subgrupo + 30 hojas).
- **Comandos implementados e integrados:** 104.
- **Comandos funcionalmente probados en Discord:** **0**.
- **Callbacks existentes:** 104/104; el árbol recursivo verifica `prefix_action` o `slash_action` en cada nodo.
- **Stores con pruebas PostgreSQL reales:** 7/8 (`SpotifyTokenStore` solo parcial).
- **Jobs:** 2/3; `cleanup_old_data` sigue sin implementación real, igual que el placeholder Python.
- **UI:** 10/16 integradas; 6 pendientes.

## C. Sistemas funcionales

| Sistema | Estado | Evidencia / brecha |
|---|---|---|
| Básicos (`ping`, `avatar`, `banner`, `userinfo`, `serverinfo`, `botinfo`, `afk`) | INTEGRADO | Lógica y registro; sin smoke test. `avatar`/`banner` no conservan toggle servidor/global. |
| Ayuda (`help`, `privacidad`) | INTEGRADO | Select y paginación de interacciones; permisos por categoría; sin prueba Discord. |
| Interacciones (27 GIF + 3 bloqueos) | INTEGRADO | Fallback GIF, botones hug/kiss, bloqueos con tests de persistencia; sin prueba de proveedores reales. |
| Diversión (13 comandos) | INTEGRADO | Juegos por collector, tic-tac-toe con botones, `ship` con imagen; sin pruebas multiusuario. |
| Pareja (`casamiento`, `pareja`, `divorcio`, `recuperar`, `perfil`, `frase`, `ig`) | INTEGRADO | Rachas, recuperación, matrimonio y bloqueos probados; imagen de perfil no validada con avatares reales. |
| Moderación (`clear`, `timeout`, `untimeout`, `adwarn`, ban log) | INTEGRADO | Permisos Poise y jerarquía básica; sin guild real. `adwarn`/ban requieren `RUSTBOT_BAN_LOG_CHANNEL_ID`. |
| Staff (12 subcomandos + Dyno/tickets/reportes) | INTEGRADO | Tests de métricas, Dyno, reportes y tickets; paginación y modal rápido pendientes. |
| Spotify (grupo + `sp`) | INTEGRADO / BLOQUEADO externo | OAuth, callback y API implementados; no probados con credenciales/Premium reales. |
| Configuración por canal | INTEGRADO | Botones/modales y persistencia; autorización de botones corregida; sin guild real. |
| Recordatorios/jobs | PARCIAL | Recordatorio de besos y limpieza de ignorados implementados; `cleanup_old_data` pendiente por decisión de producto. |

## D. Persistencia y PostgreSQL

- Migración baseline aplicada correctamente en base aislada `rustbot_test`: **18 tablas WestBot + `_sqlx_migrations`**.
- Repositorios con consultas parametrizadas; operaciones concurrentes sensibles usan transacciones/advisory locks.
- OAuth state usa `DELETE ... RETURNING` y tiene prueba de consumo único.
- No se ejecutaron migraciones ni consultas sobre producción.
- **Resuelto B20:** solo se crean `bot2` y `shared`; las queries están calificadas y una prueba de integración verifica ausencia de tablas Rust en `public` y de schema `bot1`.
- **Resuelto B21:** la baseline coincide con el dump schema-only en columnas, tipos, defaults, claves y nombres/columnas de índices en la comparación aislada. El dump no contiene filas.
- Se validaron estructura, tipos, defaults, claves, secuencias e índices contra el dump schema-only en base aislada. No se validaron permisos ni datos reales.

## E. Discord e intents

- Intents implementados: `GUILDS`, `GUILD_MESSAGES`, `DIRECT_MESSAGES`, `GUILD_MEMBERS`, `MESSAGE_CONTENT`, `GUILD_MODERATION`.
- `GUILD_PRESENCES` no se solicita.
- `GUILD_MESSAGE_REACTIONS` no se solicita; Python lo habilitaba sin listener confirmado.
- `GUILD_MEMBERS` está justificado por listeners de entrada/salida; `MESSAGE_CONTENT` por prefijo `w.`, AFK, Dyno y reportes; `GUILD_MODERATION` por log de bans.
- Prefijo `w.` y variante `W.` configurados; mención como prefijo activada.
- Registro guild con `RUSTBOT_DEV_GUILD_ID`; sync global solo con `RUSTBOT_REGISTER_GLOBAL_COMMANDS=true`.
- Árbol validado por prueba: 73 raíces, 104 nodos, 16 subcomandos Spotify (incluido `whitelist`) y 12 de Staff.
- **No probado:** Gateway real, permisos efectivos, jerarquía de roles, componentes/modales en Discord, rate limits y eventos de ban.

## F. Seguridad

- Sin tokens, API keys ni contraseñas hardcodeadas en código Rust.
- `BotConfig` y `SpotifyToken` tienen `Debug` redactado; el token ya no se imprime parcialmente al arrancar.
- `.env` ignorado; configuración por variables de entorno.
- SQL parametrizado; no se detectaron interpolaciones de entrada en queries.
- Validación anti-SSRF y límite de descarga en HTTP; redirects limitados.
- **Riesgo externo pendiente:** el repositorio Python contiene un fallback con apariencia de API key; no se reproduce ni se modificó. Debe confirmarse/rotarse (B13).
- `cargo audit`: 1 advisory (`libsqlite3-sys`) en dependencia opcional `sqlx-sqlite` no enlazada; ver B22. `cargo audit --ignore RUSTSEC-2026-0459` pasa con excepción documentada. `cargo deny check` pasa con `deny.toml` y excepciones de mantenimiento (`paste`, `ttf-parser`).
- Dependencias: Serenity migrado a `native_tls_backend` para eliminar rustls 0.22; requiere OpenSSL en el buildpack. SQLx/Reqwest usan rustls 0.23. Persisten duplicados no críticos (`base64`, `thiserror`) y dos warnings de mantenimiento aceptados (`paste`, `ttf-parser`).
- MSRV corregido: `Cargo.toml` declara 1.89; todas las dependencias quedan en MSRV ≤1.89. El entorno usa Rust 1.96.0.

## G. Pruebas ejecutadas

```bash
cargo fmt -- --check
cargo check --locked
cargo clippy --all-targets --all-features -- -D warnings
RUSTBOT_TEST_DATABASE_URL=postgres://.../rustbot_test cargo test --all-targets --all-features
```

Resultados:

| Suite | Resultado |
|---|---|
| Librería | 19 passed |
| Binario | 17 passed |
| Integración PostgreSQL | 4 + 5 + 3 passed |
| **Total** | **49 passed, 0 failed** |

Sin `RUSTBOT_TEST_DATABASE_URL`, las 12 pruebas de integración se omiten y no se usa `DATABASE_URL`. Las pruebas cubren redacción, validación, árbol de comandos, stores, relaciones, matrimonio, bloqueos, staff, Dyno, reportes y tickets. **No cubren** comportamiento completo de comandos en Discord, OAuth real, GIFs reales, imágenes reales ni concurrencia multiproceso.

## H. Diferencias y pendientes exactos

1. `SpotifyConnectModal`: se sustituyó por enlace + `/spotify completar`; falta paridad visual exacta.
2. `cleanup_old_data`: placeholder; requiere decisión de retención.
3. Cooldowns Poise son intervalos por usuario, no buckets exactos `N usos/ventana`.
4. `adwarn` valida jerarquía básica; falta prueba real de permisos.
5. No hay pruebas de concurrencia con Bot 2 Python sobre las seis tablas compartidas.
6. No se validó el schema vivo ni la restauración de un backup con datos.
7. No se ejecutó análisis de vulnerabilidades de dependencias.
8. OAuth Spotify, GIFs e imágenes no se probaron con servicios reales.

## I. Preparación para producción

**No listo para producción.** Antes de pasar a staging se requiere:

- Validar la migración contra el schema vivo/backup con datos; B20/B21 están resueltos para estructura aislada.
- Restaurar un backup en entorno aislado y comparar tablas, tipos, índices, constraints y secuencias.
- Confirmar/rotar la API key literal del repositorio Python.
- Ejecutar smoke tests de los 104 nodos en guild/token aislados, incluyendo prefix y slash.
- Probar componentes, modales, permisos y jerarquía reales.
- Probar OAuth Spotify, GIFs e imágenes con recursos controlados.
- Ejecutar `cargo audit`/`cargo deny` y revisar duplicados de dependencias.
- Completar o aceptar formalmente las diferencias de UI y cooldowns.
- Mantener migraciones fuera del arranque y nunca ejecutarlas en producción sin aprobación.

## Referencias

- `docs/migration/MIGRATION_PROGRESS.md`
- `docs/migration/COMMANDS_PARITY.md`
- `docs/migration/MIGRATION_BLOCKERS.md` (B13, B20 resuelto, B21 resuelto)
- `docs/PROJECT_RELATIONSHIP.md`
- `migrations/20261115000000_westbot_baseline.sql`
- `src/discord/commands/`, `src/discord/events.rs`, `src/persistence/`, `src/integrations/`
- `tests/`


## J. Actualización Fase 8 — preparación de staging

- B20 y B21 resueltos para estructura aislada: migración solo `shared`/`bot2`, comparación estructural contra dump sin diferencias, 0 tablas Rust en `public`, 0 schema `bot1`.
- 49 tests verdes contra `rustbot_staging_test`.
- `cargo build --release --locked` correcto; binario `target/release/rustbot` verificado con `migrate` sobre `rustbot_release_test`.
- Procedimiento Heroku y variables en `docs/deployment/STAGING_SETUP.md`; no se ejecutó push, Heroku, migración real ni cambio de Config Vars.
- Siguen pendientes: datos reales/backup, smoke test Discord, OAuth/GIF/imágenes reales, auditoría de dependencias y diferencias funcionales restantes.
