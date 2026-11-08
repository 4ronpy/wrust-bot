# Relación entre WestBot y RustBot

## Proyectos independientes

- **WestBot:** bot de Discord implementado en Python. Repositorio: `/home/aron/Documents/westbot`.
- **RustBot:** segundo bot de Discord implementado progresivamente en Rust. Repositorio: `/home/aron/Documents/rustbot`.

Cada proyecto tiene su propio repositorio Git, historial, configuración, dependencias y ciclo de desarrollo. No hay dependencias de código entre ellos mediante rutas locales, symlinks ni submódulos.

## Base de datos compartida

Ambos bots utilizan la **misma instancia PostgreSQL**, pero mantienen separados sus datos mediante schemas:

- `shared`: tablas compartidas entre ambos bots.
  - `marriage_state`, `marriage_recoveries`
  - `kiss_stats`, `kiss_recoveries`
  - `hug_stats`, `interaction_blocks`
- `bot1`: tablas exclusivas de WestBot. RustBot **nunca** accede ni escribe aquí.
- `bot2`: tablas exclusivas de RustBot.

## Contratos de integración

### Tablas compartidas (`shared`)

- Ambos bots pueden leer y escribir en las tablas de `shared`.
- La clave de pareja (`pair_key`) se calcula como `{min(user_a, user_b)}_{max(user_a, user_b)}` en ambos bots.
- Las operaciones deben usar transacciones y lógica de negocio consistente para evitar inconsistencias en rachas, bloqueos y matrimonios.
- RustBot no debe asumir que es el único escritor en `shared`.

### Tablas exclusivas

- RustBot no accede al schema `bot1`.
- WestBot no accede al schema `bot2`.
- Cada bot gestiona sus propias migraciones y versionado de schema.

## Tokens y Gateway

- Cada bot utiliza su propio token de Discord.
- No deben conectarse simultáneamente con el mismo token.
- No comparten sesión de Gateway ni cache en memoria.

## Despliegue

- WestBot se despliega como proceso Python en su propio dyno:
  - `Procfile`: `worker: python main.py`
  - Entrypoint: `main.py` → `bot1_main.start_bot1()`
- RustBot se despliega como proceso Rust en su propio dyno:
  - `Procfile`: `worker: ./target/release/rustbot`
  - Binario: `rustbot` (definido en `Cargo.toml`)
- No comparten supervisor, Procfile ni buildpack.

## Límites de alcance

- RustBot no reimplementa WestBot.
- Cheese Studio y sus funcionalidades exclusivas no forman parte de RustBot salvo decisión explícita.
- Spotify es exclusivo de WestBot salvo decisión explícita.

## Referencias cruzadas permitidas

La única referencia cruzada permitida es la documentación de diseño de base de datos compartida:

- `docs/database/DATA_ISOLATION_AUDIT.md`
- `docs/database/SQLX_MIGRATION_DESIGN.md`
- `docs/database/westbot_schema.sql`

Estos documentos deben mantenerse alineados en ambos repositorios cuando cambie el schema compartido.
