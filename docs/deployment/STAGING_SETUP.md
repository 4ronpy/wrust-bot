# Staging setup — RustBot

**Objetivo:** desplegar RustBot en una aplicación Heroku nueva, con token de Discord y PostgreSQL independientes del bot Python.  
**Estado:** pre-staging completado. Procedimiento preparado y verificado localmente; no se ha creado ninguna app, dyno, base ni Config Var.

## 0. Resultado del último control previo (2026-11-15)

- `cargo fmt --check`, `cargo check --locked`, `cargo clippy -D warnings`: correctos.
- **49 tests verdes** contra `rustbot_staging_test`; 12 pruebas de integración reales activas.
- Migración manual probada con binario release en `rustbot_preflight_test`: 18 tablas en `bot2`/`shared`, 0 en `bot1`/`public`.
- Arranque con token inválido y sin `RUSTBOT_RUN_MIGRATIONS`: 0 tablas creadas y log `SQLx migrations not run`; confirma que no hay migración automática.
- B20/B21 resueltos para estructura aislada: comparación con dump schema-only sin diferencias de columnas, tipos, defaults, claves, secuencias o índices.
- `cargo audit`: **1 advisory** en `libsqlite3-sys` procedente del lock de la dependencia opcional `sqlx-sqlite`; `cargo tree` no encuentra ruta compilada, por lo que no está enlazado en el binario. No hay versión parcheada compatible con SQLx 0.9. `cargo audit --ignore RUSTSEC-2026-0459` pasa; ver bloqueador residual.
- `cargo deny check`: **OK** con `deny.toml`; permite licencias permisivas y documenta las excepciones de mantenimiento `paste`/`ttf-parser`.
- Registro de comandos: guild-only cuando `RUSTBOT_REGISTER_GLOBAL_COMMANDS=false`; global solo si es `true`.
- Migraciones: solo `rustbot migrate` o `RUSTBOT_RUN_MIGRATIONS=1`; el worker no migra por defecto.
- Sin referencias SQL a `bot1` ni a tablas Rust en `public`; fixtures en `tests/fixtures/staging_seed.sql`.
- `Procfile` y binario release coinciden: `./target/release/rustbot`; SHA-256 del binario verificado: `d83c335b54b89f12d7ed56b74044a2fa7c5a4623ca9f90f49cb3db0d2fc0cb45`.
- Fixture sintético probado en `rustbot_staging_test`; solo inserta en `bot2`/`shared`.

## 1. Aislamiento

| Recurso | Producción Python | Staging Rust |
|---|---|---|
| App Heroku | existente, no tocar | **nueva app exclusiva** |
| Token Discord | token original | **bot de pruebas nuevo** |
| PostgreSQL | base original | **nueva base/addon de staging** |
| Dynos | proceso Python | **1 worker Rust** |
| Guild | servidor existente | **servidor privado de pruebas** |
| Schema | `public`/objetos existentes | `bot2` + `shared`; nunca `bot1` |

No reutilizar `DISCORD_TOKEN_BOT1`, la base de WestBot ni sus Config Vars. RustBot no debe apuntar a la base de producción Python.

## 2. Prerrequisitos

- Rust/Cargo local y CI con `cargo fmt --check`, `cargo check --locked`, `cargo clippy -D warnings`, tests.
- Aplicación Discord de pruebas propia y token independiente.
- Guild privado de pruebas.
- App Heroku nueva (región/plan según autorización; no crear recursos de pago sin aprobación).
- Addon PostgreSQL nuevo para staging.
- Buildpack Rust: `https://github.com/emk/heroku-buildpack-rust.git`.
- `Procfile` con `worker: ./target/release/rustbot`.
- `RustConfig` con `RUST_CARGO_BUILD_FLAGS="--release --locked"`.

## 3. Discord de pruebas

1. Crear una aplicación nueva en Discord Developer Portal.
2. Crear un bot y guardar el token solo en Heroku Config Vars/local `.env`.
3. Activar en Portal:
   - `SERVER MEMBERS INTENT` (`GUILD_MEMBERS`).
   - `MESSAGE CONTENT INTENT` (`MESSAGE_CONTENT`).
4. No activar `PRESENCE INTENT`.
5. Invitar el bot al guild privado con permisos de lectura, envío, gestión de mensajes, moderación de miembros, ban y embed links; validar permisos reales por canal.
6. Registrar el ID del guild de pruebas en `RUSTBOT_DEV_GUILD_ID`.
7. No usar el mismo token en dos procesos simultáneamente.

## 4. Variables de entorno

Crear en la app Heroku nueva. No copiar valores reales a documentación.

| Variable | Requerida | Uso |
|---|---:|---|
| `RUSTBOT_DISCORD_TOKEN` | Sí* | Token del bot de pruebas. También se acepta `DISCORD_TOKEN` en una app nueva. |
| `DATABASE_URL` | Sí | Addon PostgreSQL de staging; Heroku la inyecta. También se acepta `RUSTBOT_DATABASE_URL`. |
| `RUSTBOT_DEV_GUILD_ID` | Sí | Guild privado donde se registran comandos de prueba. |
| `RUSTBOT_OWNER_IDS` | Recomendada | IDs owner separados por comas; necesaria para `test_*` y whitelist Spotify. |
| `RUSTBOT_BAN_LOG_CHANNEL_ID` | Recomendada | Canal de logs de bans y `adwarn`. |
| `RUSTBOT_LOG_FILTER` | No | Por defecto `rustbot=info`. |
| `RUSTBOT_RUN_MIGRATIONS` | No | Debe quedar `false`; migrar manualmente. |
| `RUSTBOT_REGISTER_GLOBAL_COMMANDS` | No | `false` en staging; usar guild commands. |
| `RUSTBOT_SPOTIFY_ENABLE_WEB` | No | `false` inicialmente. Activar solo con web dyno/URL pública aprobada. |
| `RUSTBOT_SPOTIFY_CLIENT_ID` | No | Credencial Spotify de pruebas. |
| `RUSTBOT_SPOTIFY_CLIENT_SECRET` | No | Secreto Spotify de pruebas; nunca en logs. |
| `RUSTBOT_SPOTIFY_REDIRECT_URI` | No | URL HTTPS de callback de staging. |
| `RUSTBOT_TENOR_API_KEY` | No | Solo si se usa Tenor explícitamente. |
| `RUSTBOT_PRIVACY_POLICY_URL` | No | URL de la política. |

\* El código acepta `DISCORD_TOKEN` como fallback estándar; en una app nueva es seguro, pero `RUSTBOT_DISCORD_TOKEN` evita compartir nombres con el bot Python.

Para PostgreSQL, si el proveedor exige TLS y la URL no lo incluye, añadir `?sslmode=require`. No usar `RUSTBOT_TEST_DATABASE_URL` en Heroku; es solo para tests locales.

Ejemplos de configuración (sustituir placeholders manualmente; nunca pegar tokens en el repositorio):

```bash
heroku config:set RUSTBOT_DISCORD_TOKEN='<TOKEN_DE_PRUEBAS>' --app NOMBRE_APP_RUSTBOT
heroku config:set RUSTBOT_DEV_GUILD_ID='<GUILD_ID>' --app NOMBRE_APP_RUSTBOT
heroku config:set RUSTBOT_OWNER_IDS='<ID1>,<ID2>' --app NOMBRE_APP_RUSTBOT
heroku config:set RUSTBOT_BAN_LOG_CHANNEL_ID='<CHANNEL_ID>' --app NOMBRE_APP_RUSTBOT
heroku config:set RUSTBOT_RUN_MIGRATIONS='false' --app NOMBRE_APP_RUSTBOT
heroku config:set RUSTBOT_REGISTER_GLOBAL_COMMANDS='false' --app NOMBRE_APP_RUSTBOT
heroku config:set RUSTBOT_SPOTIFY_ENABLE_WEB='false' --app NOMBRE_APP_RUSTBOT
```

No ejecutar estos comandos sin autorización; la app debe ser nueva y el addon PostgreSQL propio.

## 5. Compilación y comprobaciones locales

```bash
cd /home/aron/Documents/rustbot
cargo fmt -- --check
cargo check --locked
cargo clippy --all-targets --all-features -- -D warnings
RUSTBOT_TEST_DATABASE_URL="postgres://USER@localhost:5432/rustbot_staging_test" cargo test --all-targets --all-features
cargo build --release --locked
```

El test DB debe ser loopback y contener `test` en el nombre. Nunca debe ser la base de Heroku.

Herramientas de seguridad:

```bash
cargo install cargo-audit --locked
cargo install cargo-deny --locked
cargo audit --ignore RUSTSEC-2026-0459
cargo deny check
```

`RUSTSEC-2026-0459` corresponde a `libsqlite3-sys` incluido en el lock por la dependencia opcional `sqlx-sqlite`, no compilada en este binario. No ocultar el advisory: la excepción debe revisarse al actualizar SQLx. `cargo deny check` usa `deny.toml` con excepciones documentadas para `paste` y `ttf-parser`.

## 6. Migración manual de PostgreSQL

**No crear una fase release ni ejecutar migraciones al arrancar.** Con el worker detenido y backup de staging confirmado:

```bash
# Opción A: desde una máquina autorizada apuntando SOLO a la base de staging.
DATABASE_URL="postgres://...staging..." cargo run --release -- migrate

# Opción B: en un one-off dyno de la app nueva.
heroku run --app NOMBRE_APP_RUSTBOT ./target/release/rustbot migrate
```

La migración crea `shared` y `bot2`; no crea ni escribe `bot1`. Antes de un cutover real, validar contra dump/backup restaurado. No ejecutar sobre la base Python.

Fixture sintético opcional para una base de staging aislada:

```bash
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f tests/fixtures/staging_seed.sql
```

No ejecutar el fixture sobre producción. Los IDs son ficticios.

## 7. Primer despliegue controlado

```bash
# Añadir el remoto de la app NUEVA; no reutilizar el remoto Python.
heroku git:remote --app NOMBRE_APP_RUSTBOT --remote rustbot-staging

# Revisar que el remoto y el diff son correctos antes de push.
git remote -v
git status --short
git diff --stat

git push rustbot-staging main
```

Configurar buildpack si no está ya:

```bash
heroku buildpacks:set https://github.com/emk/heroku-buildpack-rust.git --app NOMBRE_APP_RUSTBOT
heroku buildpacks --app NOMBRE_APP_RUSTBOT
```

Escalar exactamente un worker y ningún web dyno para esta etapa:

```bash
heroku ps:scale worker=1 web=0 --app NOMBRE_APP_RUSTBOT
```

No ejecutar `git push` ni comandos Heroku sin autorización explícita.

## 8. Comprobaciones

```bash
heroku releases --app NOMBRE_APP_RUSTBOT
heroku ps --app NOMBRE_APP_RUSTBOT
heroku logs --tail --app NOMBRE_APP_RUSTBOT
```

Verificar en el guild privado:

- Arranque sin errores de configuración/DB.
- Registro de guild commands.
- `/ping` y `w.ping`.
- Flujos sociales con dos cuentas.
- Moderación con jerarquía real.
- Componentes/modales.
- Jobs/logs sin secretos.

## 9. Apagado y rollback

```bash
# Apagado controlado.
heroku ps:scale worker=0 --app NOMBRE_APP_RUSTBOT

# Rollback de release.
heroku releases --app NOMBRE_APP_RUSTBOT
heroku releases:rollback vNUMERO --app NOMBRE_APP_RUSTBOT
```

Si se modificó el schema de staging, restaurar el backup previo o aplicar una migración de rollback revisada. No usar `DROP SCHEMA CASCADE` sobre datos reales.

## 10. Bloqueadores restantes antes de producción

- Smoke test real en guild/token aislados: **pendiente**.
- OAuth Spotify, GIFs e imágenes con servicios reales: **pendiente**.
- Backup/schema vivo con datos para validar preservación: **pendiente**.
- API key literal en configuración Python: **pendiente de confirmar/rotar**.
- `cargo audit` limpio: excepción documentada por dependencia opcional no enlazada.
- `SpotifyConnectModal`, cooldowns exactos y `cleanup_old_data`: diferencias funcionales documentadas.
- **TLS en Heroku:** Serenity usa ahora `native_tls_backend` (OpenSSL) para evitar el stack rustls 0.22 vulnerable. Verificar que el buildpack/stack incluya cabeceras y librerías OpenSSL; si el build falla, resolver el buildpack/stack antes de desplegar. SQLx/Reqwest mantienen rustls 0.23 para sus conexiones.

## 11. Criterios de salida de staging

- Migración aplicada y comparada contra dump/backup aislado.
- 49 tests locales verdes, incluidos integración con schema.
- Un worker estable y logs sin secretos.
- Guild commands visibles.
- Sin acceso a `bot1` ni a la base Python.
- OAuth/GIF/imágenes validados con credenciales de pruebas.
- Incidencias y diferencias documentadas antes de cualquier cutover.
