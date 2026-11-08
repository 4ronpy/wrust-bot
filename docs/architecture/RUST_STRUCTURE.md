# Estructura Rust de RustBot

## Estado de la primera etapa

RustBot es un proyecto independiente que parte del scaffold Rust extraído de WestBot. Contiene `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `RustConfig`, `src/main.rs` y `scripts/build_rust.sh`. `src/main.rs` implementa únicamente `/ping` como comando guild de pruebas y crea un pool SQLx lazy sin ejecutar consultas ni migraciones.

A diferencia del scaffold anterior, RustBot no depende de un supervisor Python ni comparte repositorio con WestBot. El despliegue futuro usará únicamente el binario Rust.

La compilación en Heroku se realizará con el buildpack de terceros `emk/rust`. El buildpack lee `rust-toolchain.toml` (canal `stable`) y `RustConfig` (`RUST_CARGO_BUILD_FLAGS="--release --locked"`). El binario resultante queda en `target/release/rustbot`. No se ha configurado ni desplegado nada en Heroku.

```text
rustbot/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── RustConfig
├── .gitignore
├── scripts/
│   └── build_rust.sh
├── migrations/
│   └── ...
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── config.rs
│   ├── error.rs
│   ├── state.rs
│   ├── discord/
│   │   ├── mod.rs
│   │   ├── client.rs
│   │   ├── intents.rs
│   │   ├── commands.rs
│   │   ├── events.rs
│   │   ├── components.rs
│   │   ├── checks.rs
│   │   └── responses.rs
│   ├── domains/
│   │   ├── basic.rs
│   │   ├── help.rs
│   │   ├── fun.rs
│   │   ├── interactions.rs
│   │   ├── relationships.rs
│   │   ├── moderation.rs
│   │   ├── staff.rs
│   │   ├── reminders.rs
│   │   └── privacy.rs
│   ├── spotify/
│   │   ├── oauth.rs
│   │   ├── api.rs
│   │   └── commands.rs
│   ├── integrations/
│   │   ├── gifs.rs
│   │   ├── images.rs
│   │   └── http.rs
│   ├── persistence/
│   │   ├── mod.rs
│   │   ├── repositories.rs
│   │   └── models.rs
│   └── jobs.rs
└── tests/
    ├── domain/
    ├── contracts/
    └── parity/
```

Poise será el registro central: cada función se declara explícitamente como `slash_command`, `prefix_command` o ambas. Los subcomandos se registran desde su padre. No se usará carga dinámica tipo cog ni un macro que oculte el inventario.

## Dependencias seleccionadas

Versiones observadas en documentación oficial de docs.rs/crates.io el 2026-11-02: `serenity 0.12.5`, `poise 0.7.1`, `tokio 1.54.1`, `reqwest 0.13.5`, `serde 1.0.229`, `sqlx 0.9.0`, `axum 0.8.9`, `tracing 0.1.44`, `thiserror 2.0.21`, `anyhow 1.0.104`. Son referencias de diseño, no una autorización para instalar ni una fijación final.

Rust stable se adopta como canal; no se fija una versión de compilador hasta revisar MSRV de toda la combinación y generar el lockfile en implementación. Serenity 0.12.5 documenta Gateway/REST/cache y `GatewayIntents`; Poise 0.7.1 documenta funciones duales slash/prefix, aliases, grupos, checks y cooldowns.

Tokio es el runtime. Reqwest es cliente HTTP único. Serde/serde_json modelan respuestas externas. SQLx usa solo driver PostgreSQL, runtime Tokio, TLS rustls y migraciones. Axum es estrictamente callback Spotify. Tracing necesita `tracing-subscriber` como dependencia de aplicación. No se añade Pillow-equivalente hasta validar necesidad visual; la composición puede aislarse y evaluarse con `image` posteriormente.
