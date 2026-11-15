# Arquitectura de comandos de RustBot

**Fase:** 7.1 — Diseño de arquitectura para la migración de comandos.  
**Fecha:** 2026-11-08  
**Base:** `docs/architecture/RUST_STRUCTURE.md`, `docs/migration/COMMAND_REDESIGN.md`.  
**Objetivo:** definir la organización de módulos, capas y patrones que soporten comandos híbridos (prefijo/slash), persistencia en PostgreSQL y cumplimiento de Discord.

## 1. Visión general de capas

RustBot se organiza en cuatro capas principales:

```text
┌─────────────────────────────────────────────┐
│  Discord (Poise + Serenity)                 │
│  Comandos, eventos, componentes, checks      │
├─────────────────────────────────────────────┤
│  Dominio                                    │
│  Servicios, casos de uso, modelos            │
├─────────────────────────────────────────────┤
│  Integraciones                              │
│  GIFs, imágenes, APIs externas               │
├─────────────────────────────────────────────┤
│  Persistencia                               │
│  Repositorios, modelos de fila, SQLx         │
├─────────────────────────────────────────────┤
│  Jobs                                       │
│  Tareas programadas, cancelación, recuperación│
└─────────────────────────────────────────────┘
```

Reglas de dependencia:
- Discord depende de Dominio, Integraciones y Persistencia.
- Dominio depende de Persistencia e Integraciones.
- Integraciones no dependen de Dominio ni Discord.
- Persistencia no depende de Dominio ni Discord.
- Jobs dependen de Dominio y Persistencia.

## 2. Estructura de directorios

```text
src/
├── main.rs
├── app.rs                 # Ensamblaje del bot, estado global
├── config.rs              # Configuración desde env
├── error.rs               # Errores de aplicación
├── state.rs               # Estado compartido (Data de Poise)
├── discord/
│   ├── mod.rs
│   ├── client.rs          # Construcción del cliente Serenity
│   ├── intents.rs         # GatewayIntents justificados
│   ├── commands.rs        # Registro de comandos y grupos
│   ├── events.rs          # Listeners globales
│   ├── components.rs      # Views, botones, selects, modals
│   ├── checks.rs          # Checks de permisos y roles
│   └── responses.rs       # Fábrica de embeds y mensajes
├── domains/
│   ├── mod.rs
│   ├── basic.rs           # ping, avatar, banner, userinfo, serverinfo, afk, botinfo
│   ├── help.rs            # help, privacidad
│   ├── fun.rs             # dado, 8ball, moneda, elegir, porcentaje, juegos, meme
│   ├── interactions.rs    # hug, kiss, bloqueos, etc.
│   ├── relationships.rs   # casamiento, pareja, divorcio, recuperar, perfil, frase
│   ├── moderation.rs      # clear, timeout, untimeout, adwarn
│   ├── staff.rs           # métricas, reportes, config
│   ├── reminders.rs       # recordatorios y tareas
│   └── privacy.rs         # privacidad y datos
├── integrations/
│   ├── mod.rs
│   ├── gifs.rs            # Servicio de GIFs con fallback
│   ├── images.rs          # Generación/manipulación de imágenes (pospuesto)
│   └── http.rs            # Cliente HTTP compartido
├── persistence/
│   ├── mod.rs
│   ├── pool.rs            # Pool SQLx
│   ├── repositories.rs    # Repositorios por dominio
│   └── models.rs          # Modelos de fila
├── jobs.rs                # Jobs programados
└── spotify/               # Reservado; fuera de alcance inicial
    ├── mod.rs
    ├── oauth.rs
    ├── api.rs
    └── commands.rs
```

## 3. Capa Discord

### 3.1 Comandos

Cada comando se declara como función async con atributos de Poise:

```rust
#[poise::command(
    slash_command,
    prefix_command,
    aliases("av"),
    cooldown = "10",
    cooldown_bucket = "user",
)]
pub async fn avatar(
    ctx: Context<'_>,
    #[description = "Usuario a mostrar"]
    usuario: Option<serenity::Member>,
) -> Result<(), Error> {
    let target = resolve_member_or_reply(ctx, usuario).await?;
    let embed = domains::basic::avatar_embed(ctx, target).await?;
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}
```

**Reglas:**
- Un solo handler por comando.
- La lógica de negocio se delega a `domains::*`.
- Los embeds se construyen con `discord::responses`.
- Los errores se mapean a respuestas de usuario.

### 3.2 Grupos

Los comandos con subcomandos se organizan con `subcommands`:

```rust
#[poise::command(
    slash_command,
    prefix_command,
    aliases("s"),
    subcommands("play", "pause", "resume", ...),
)]
pub async fn spotify(_ctx: Context<'_>) -> Result<(), Error> { Ok(()) }
```

Para `staff`, los subcomandos de configuración pueden agruparse bajo `staff config`.

### 3.3 Eventos

Los listeners se registran en `discord::events.rs`:

| Evento | Módulo responsable | Persistencia |
|---|---|---|
| `ready` | `discord::events` | — |
| `guild_create` / `guild_delete` | `discord::events` | `bot2.guild_config` (lectura) |
| `message` | `domains::basic` (AFK), `domains::staff` (Dyno) | `bot2.afk_status`, `bot2.dyno_commands` |
| `member_banned` | `domains::moderation` | `bot2.guild_config` (canal de logs) |
| `member_join` / `member_remove` | **No implementar inicialmente** | — |

### 3.4 Componentes

Las views se definen en `discord::components.rs`:

- `AvatarToggleView`
- `HelpSelectView`
- `ChannelConfigView`
- `HugConsentView` / `KissConsentView`
- `ConfirmClearStatsView`
- Paginación genérica

**Reglas:**
- Timeout finito obligatorio.
- Verificación de autor (`interaction.user.id == ctx.author.id`).
- Estado inmutable; las actualizaciones pasan por repositorios.

### 3.5 Checks

Checks reutilizables en `discord::checks.rs`:

| Check | Uso |
|---|---|
| `is_admin` | Comandos que requieren `ADMINISTRATOR`. |
| `is_staff` | Comandos que requieren rol de staff configurado. |
| `has_hierarchy` | Valida que el autor tenga rol superior al target. |
| `in_guild` | Rechaza comandos en DM cuando no aplica. |
| `channel_allowed` | Verifica `bot2.channel_configs`. |

## 4. Capa Dominio

### 4.1 Modelos

Cada dominio define structs inmutables que representan entidades de negocio:

```rust
pub struct Couple {
    pub pair_key: String,
    pub user_a: i64,
    pub user_b: i64,
    pub married: bool,
    pub married_at: Option<DateTime<Utc>>,
    pub kiss_streak: i32,
    pub last_kiss_date: Option<NaiveDate>,
}
```

### 4.2 Servicios

Los servicios encapsulan casos de uso y coordinan repositorios:

```rust
pub struct RelationshipService {
    marriage_repo: Arc<dyn MarriageRepository>,
    kiss_repo: Arc<dyn KissRepository>,
    hug_repo: Arc<dyn HugRepository>,
}

impl RelationshipService {
    pub async fn kiss(&self, guild_id: i64, sender: i64, target: i64) -> Result<KissResult, DomainError>;
    pub async fn marry(&self, guild_id: i64, sender: i64, target: i64) -> Result<MarryResult, DomainError>;
}
```

**Reglas:**
- Un servicio por dominio.
- No dependen de Serenity/Poise.
- Reciben IDs numéricos, no objetos de Discord.
- Devuelven resultados de dominio que Discord formatea.

### 4.3 Errores de dominio

```rust
pub enum DomainError {
    NotFound(&'static str),
    AlreadyExists(&'static str),
    Blocked,
    InsufficientStreak,
    InvalidInput(&'static str),
    External(String),
}
```

## 5. Capa Persistencia

### 5.1 Repositorios

Cada repositorio define una trait y una implementación SQLx:

```rust
#[async_trait]
pub trait MarriageRepository: Send + Sync {
    async fn find_by_pair(&self, pair_key: &str) -> Result<Option<MarriageRow>, PersistenceError>;
    async fn create_or_update(&self, row: &MarriageRow) -> Result<(), PersistenceError>;
}
```

**Reglas:**
- Calificación explícita de schema: `shared.marriage_state`, `bot2.afk_status`.
- Uso de `query_as!` con modelos de fila.
- Transacciones para operaciones compuestas (beso + racha + desbloqueo).

### 5.2 Modelos de fila

Structs que reflejan columnas de PostgreSQL:

```rust
pub struct MarriageRow {
    pub pair_key: String,
    pub sender_id: i64,
    pub target_id: i64,
    pub married: bool,
    pub married_at: Option<chrono::DateTime<chrono::Utc>>,
    pub marriage_unlocked: bool,
}
```

### 5.3 Migraciones

- SQLx versionadas en `migrations/`.
- Schema `bot2` para tablas exclusivas de RustBot.
- Schema `shared` para tablas compartidas.
- No se modifica schema de Bot1 Python.

## 6. Capa Integraciones

### 6.1 Servicio de GIFs

```rust
pub struct GifService {
    http: reqwest::Client,
    tenor_key: String,
}

impl GifService {
    pub async fn random(&self, category: GifCategory) -> Result<Url, GifError> {
        // Intenta OtakuGIFs -> Nekos.best -> Waifu.pics -> Tenor
    }
}
```

**Reglas:**
- Cliente HTTP compartido.
- Timeout y reintentos configurables.
- Caché en memoria con límite de tamaño.
- Validación de URLs.

### 6.2 Imágenes

Módulo `images.rs` reservado. Se implementa solo si se aprueba `ship` y `perfil`.

### 6.3 HTTP

`reqwest::Client` compartido inyectado en estado global.

## 7. Jobs

### 7.1 Definición

```rust
pub struct JobContext {
    pub pool: PgPool,
    pub http: reqwest::Client,
    pub discord_http: Arc<Http>,
}

pub trait Job: Send + Sync {
    fn name(&self) -> &'static str;
    async fn run(&self, ctx: &JobContext) -> Result<(), JobError>;
}
```

### 7.2 Jobs iniciales

| Job | Frecuencia | Función |
|---|---|---|
| `KissReminderJob` | Diaria 01:00 UTC | Recordatorio de beso a parejas casadas. |
| `ReminderCleanupJob` | Cada 30 min | Marcar recordatorios de staff ignorados. |
| `DataRetentionJob` | Diaria | Limpiar `command_usage` y logs antiguos. |

### 7.3 Supervisión

- Cada job se ejecuta en su propia tarea Tokio.
- Cancelación graceful en shutdown.
- Persistencia del último éxito/fallo.
- Reintentos con backoff.

## 8. Flujo de un comando

Ejemplo: `/kiss @usuario` / `w.kiss @usuario`

```text
1. Poise parsea el comando y el argumento.
2. Check de cooldown.
3. Check de canal (`channel_allowed`).
4. Resolver target (mention o reply).
5. Verificar bloqueo en `shared.interaction_blocks`.
6. domains::relationships::RelationshipService::kiss(...)
   6.1. Leer/escribir `shared.kiss_stats` (racha).
   6.2. Actualizar `shared.marriage_state` si corresponde.
   6.3. Obtener GIF desde integrations::gifs.
7. Construir embed y view.
8. Enviar respuesta.
```

## 9. Configuración

### 9.1 Variables de entorno

```text
DISCORD_TOKEN=<secret>
DATABASE_URL=postgres://.../db?sslmode=require
TENOR_API_KEY=<secret>
SPOTIFY_CLIENT_ID=<reservado>
SPOTIFY_CLIENT_SECRET=<reservado>
RUST_LOG=info
```

### 9.2 Configuración por guild

Tabla `bot2.guild_config`:

```sql
CREATE TABLE bot2.guild_config (
    guild_id BIGINT PRIMARY KEY,
    log_channel_id BIGINT,
    rules_channel_id BIGINT,
    welcome_channel_id BIGINT,
    goodbye_channel_id BIGINT,
    staff_role_ids BIGINT[] DEFAULT '{}',
    coordinator_role_ids BIGINT[] DEFAULT '{}',
    dyno_prefix TEXT DEFAULT '?',
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
```

## 10. Seguridad

- Tokens y credenciales solo en variables de entorno.
- Validación de URLs antes de descargar.
- Límite de tamaño en descargas.
- Sanitización de razones y frases.
- Jerarquía de roles verificada antes de acciones de moderación.
- Comandos administrativos restringidos por ID de propietario configurable.
- SQL parametrizado; nunca interpolación de nombres de tabla/columna desde entrada de usuario.

## 11. Testing

| Nivel | Enfoque |
|---|---|
| Unitario | Servicios de dominio con repositorios mock. |
| Integración | Repositorios contra PostgreSQL de prueba (testcontainers o base local). |
| Paridad | Comparar respuestas de Bot1 Python y RustBot para comandos críticos. |
| Discord | Comandos slash y prefijo con cuenta de prueba. |

## 12. Referencias

- `docs/architecture/RUST_STRUCTURE.md`
- `docs/migration/COMMAND_REDESIGN.md`
- `docs/migration/COMMAND_INVENTORY.md`
- `docs/architecture/INTENTS_AUDIT.md`
