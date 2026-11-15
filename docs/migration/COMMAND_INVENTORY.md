# Inventario funcional de comandos — Bot1 (WestBot)

**Fase:** 7.1 — Auditoría funcional y rediseño de comandos.  
**Fecha:** 2026-11-08  
**Alcance:** Bot1 (WestBot Python) en `/home/aron/Documents/westbot`. Excluye Cheese Studio, Bot2 Python y funcionalidades no cargadas por `config/bot1_config.py.COGS_TO_LOAD`.  
**Restricciones:** análisis estático. Sin modificaciones de código, sin conexión a PostgreSQL, sin ejecución de SQL, sin lectura de datos reales.

## 1. Resumen ejecutivo

Bot1 expone aproximadamente **90 comandos** (incluyendo subcomandos de `spotify` y `staff`) distribuidos en **11 cogs**:

| Cog | Comandos principales | Naturaleza |
|---|---|---|
| `ayuda.py` | `help`, `privacidad` | Ayuda y cumplimiento |
| `basicos.py` | `ping`, `avatar`, `banner`, `userinfo`, `serverinfo`, `afk`, `botinfo` | Utilidades generales |
| `channel_config.py` | `channel_config` | Configuración por canal |
| `diversion.py` | `dado`, `8ball`, `moneda`, `elegir`, `porcentaje`, `ship`, `tictactoe`, `rps`, `adivina`, `ahorcado`, `palabra`, `verdad_reto`, `meme` | Juegos y entretenimiento |
| `interacciones.py` | `bloquear`, `desbloquear`, `bloqueados`, `hug`, `kiss`, `pat`, `slap`, `poke`, `cuddle`, `highfive`, `tickle`, `bite`, `punch`, `lick`, `dance`, `handhold`, `wink`, `smug`, `laugh`, `smile`, `happy`, `cry`, `blush`, `wave`, `celebrate`, `thumbsup`, `confused`, `stare`, `carino`, `angrystare` | Interacciones sociales con GIFs |
| `casamiento.py` | `casamiento`, `pareja`, `divorcio`, `recuperar`, `test_*` | Sistema de parejas y matrimonios |
| `social.py` | `ig`, `perfil`, `frase` | Perfil de pareja e Instagram |
| `moderacion.py` | `clear`, `timeout`, `untimeout`, `adwarn` | Moderación básica |
| `staff.py` | `staff metrics`, `staff leaderboard`, `staff pending`, `staff reports`, `staff summary`, `staff clear_stats`, `staff config_*` | Métricas y reportes de staff |
| `spotify.py` | `spotify` (grupo con 15+ subcomandos), `sp` | Control de Spotify |
| `eventos.py` | — (listeners y tareas) | Eventos globales |

La persistencia se realiza principalmente en PostgreSQL a través de stores centralizados y operaciones inline en los cogs.

## 2. Alcance y exclusiones deliberadas

### 2.1 Incluido en este inventario
- Cogs listados en `config/bot1_config.py.COGS_TO_LOAD`.
- Comandos híbridos (`commands.hybrid_command`) con soporte explícito o implícito de prefijo `w.` y slash `/`.
- Listeners de eventos Discord (`@commands.Cog.listener`).
- Tareas programadas (`@tasks.loop`).
- Stores importados por los cogs de Bot1.

### 2.2 Excluido
- **Cheese Studio / Bot2 Python**: cogs en `cogs_bot2/`, stores `ticket_store.py`, `suggestion_store.py`, `modlog_store.py`, `preban_system.py`.
- **Código muerto no cargado**: `utils/modlog_store.py`, `utils/suggestion_store.py`, `utils/ticket_store.py`, `utils/preban_system.py` no son importados por Bot1.
- **Comandos de test**: `test_*` de `casamiento.py` se documentan por seguridad, pero se marcan como no migrables sin aprobación.
- **Tablas huérfanas**: `bet_*` y `football_*` (sin referencias en código actual).

## 3. Inventario por dominio

### 3.1 Ayuda (`cogs/ayuda.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `help` | `ayuda` | — | — | 3/60s usuario | Lee `staff_config` para detectar staff | Menú select interactivo. Conteos de categorías hardcodeados. |
| `privacidad` | — | — | — | 3/60s usuario | — | Enlace a política de privacidad desde env. |

### 3.2 Básicos (`cogs/basicos.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `ping` | — | — | — | 1/5s usuario | — | Latencia del Gateway. |
| `avatar` | `av` | `usuario: Member?` | — | 2/10s usuario | — | Soporta reply. Toggle servidor/global. |
| `banner` | — | `usuario: Member?` | — | 2/15s usuario | — | `fetch_user` + `fetch_member`. Toggle servidor/global. |
| `userinfo` | — | `usuario: Member?` | — | 3/20s usuario | — | Información de miembro del servidor. |
| `serverinfo` | — | — | — | 1/30s usuario | — | Requiere `ctx.guild`. |
| `afk` | `away` | `motivo: str?` (default `AFK`) | — | 2/30s usuario | — | Estado AFK en memoria por instancia. Listener `on_message`. |
| `botinfo` | — | — | — | 2/30s usuario | — | Usa `psutil.Process()` (síncrono/bloqueante). |

**Listener:** `on_message` para entrada/salida de AFK y notificación por menciones. Requiere `MESSAGE_CONTENT`.

### 3.3 Configuración por canal (`cogs/channel_config.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `channel_config` | — | `canal: TextChannel?` | `manage_channels` | — | `bot1.channel_configs`, `bot1.command_usage` | View interactivo con botones y modales. |

**Funciones internas:**
- Habilitar/deshabilitar comandos de interacción/diversión por canal.
- Límites de uso por tipo (`interaction`, `fun`) con ventana de tiempo.
- Lista de comandos deshabilitados por canal.
- Registro de uso en `command_usage`.

**Observaciones:**
- Crea tablas con `CREATE TABLE IF NOT EXISTS`.
- Almacena JSON en columnas `TEXT`.
- `command_usage` crece sin limpieza automática.

### 3.4 Diversión (`cogs/diversion.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `dado` | `roll`, `dice`, `tirar` | `lados: int?` (6) | — | 3/10s usuario | — | Rango 2-100. |
| `8ball` | `bola8`, `magic8` | `pregunta: str` | — | 3/10s usuario | — | Filtra `@everyone`, `@here`, enlaces. Límite 300 chars. |
| `moneda` | `coin`, `flip`, `cara_cruz` | — | — | 5/10s usuario | — | Cara o cruz. |
| `elegir` | `choose`, `pick`, `escoge` | `opcion1-5: str?` | — | 2/10s usuario | — | 2-5 opciones. Límite 100 chars/opción. |
| `porcentaje` | `percent`, `porciento` | `cosa: str` | — | 3/15s usuario | — | Filtra menciones/enlaces. Límite 200 chars. |
| `ship` | `amor`, `love`, `compatibilidad` | `persona1,2: Member?` | — | 2/30s usuario | — | Imagen PIL con fondo y avatares. Porcentaje aleatorio. |
| `tictactoe` | `3enraya`, `ttt` | `oponente: Member` | — | **Sin cooldown** | — | Juego interactivo 300s. |
| `rps` | `ppt`, `piedrapapeltijera` | `eleccion: str` | — | **Sin cooldown** | — | Piedra/papel/tijera en español/inglés. |
| `adivina` | `guess`, `numero` | — | — | **Sin cooldown** | — | Adivinar número 1-100. `wait_for` 60s, 7 intentos. |
| `ahorcado` | `hangman` | — | — | 1/30s usuario | — | `wait_for` 60s. Borra mensajes del usuario. |
| `palabra` | `word`, `adivinapalabra` | — | — | 1/45s usuario | — | `wait_for` 60s. Borra mensajes del usuario. |
| `verdad_reto` | `tor`, `truthordare`, `verdadeto` | `usuario: Member?` | — | 2/60s usuario | — | Preguntas/retos hardcodeados. |
| `meme` | `mem` | — | — | **Sin cooldown** | — | 36 URLs de Discord CDN hardcodeadas. |

**Observaciones:**
- Varios juegos no tienen cooldown (`tictactoe`, `rps`, `adivina`, `meme`).
- `ship` descarga fondo y avatares de forma sincrónica dentro de un hilo.
- `ahorcado` y `palabra` requieren `MANAGE_MESSAGES` para borrar mensajes.
- `check_channel_permission` aplica solo a algunos comandos.

### 3.5 Interacciones sociales (`cogs/interacciones.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `bloquear` | `block` | `usuario: Member` | — | **Sin cooldown** | `shared.interaction_blocks` | Requiere mención/reply. |
| `desbloquear` | `unblock` | `usuario: Member` | — | **Sin cooldown** | `shared.interaction_blocks` | — |
| `bloqueados` | `blocklist`, `lista_bloqueos` | — | — | **Sin cooldown** | `shared.interaction_blocks` | Paginación 10 elementos. |
| `hug` | `abrazo`, `abrazar` | `usuario: Member` | — | 1/15s usuario | `shared.hug_stats` | View con botones Aceptar/Rechazar. |
| `kiss` | `beso`, `besar` | `usuario: Member` | — | 1/8s usuario | `shared.kiss_stats`, `shared.marriage_state` | Actualiza racha y desbloqueo de matrimonio. |
| `pat` | `acariciar` | `usuario: Member` | — | 1/15s usuario | — | Soporta reply. |
| `slap` | `cachetada` | `usuario: Member` | — | 1/15s usuario | — | Soporta reply. |
| `poke` | `picar` | `usuario: Member` | — | 1/15s usuario | — | Soporta reply. |
| `cuddle` | `acurrucar`, `mimar` | `usuario: Member` | — | 1/15s usuario | — | — |
| `highfive` | `choca`, `five` | `usuario: Member` | — | 1/15s usuario | — | — |
| `tickle` | `cosquillas` | `usuario: Member` | — | 1/15s usuario | — | — |
| `bite` | `morder` | `usuario: Member` | — | 1/10s usuario | — | — |
| `punch` | `golpear`, `puñetazo`, `pegar` | `usuario: Member` | — | 1/10s usuario | — | — |
| `lick` | `lamer` | `usuario: Member` | — | 1/10s usuario | — | — |
| `handhold` | `coger_mano`, `agarrar_mano` | `usuario: Member` | — | 1/10s usuario | — | — |
| `stare` | `mirada`, `observar` | `usuario: Member` | — | 1/10s usuario | — | — |
| `carino` | `afecto` | `usuario: Member` | — | 1/10s usuario | — | — |
| `angrystare` | `furiosa`, `enojada` | `usuario: Member` | — | 1/10s usuario | — | — |
| `dance` | `bailar` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `wink` | `guiñar` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `smug` | `presumir` | `usuario: Member?` | — | 1/10s usuario | — | Soporta reply. |
| `laugh` | `reir`, `risada` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `smile` | `sonreir`, `sonrisa` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `happy` | `feliz`, `alegre` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `cry` | `llorar`, `triste` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `blush` | `rubor`, `vergüenza` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `wave` | `saludar`, `adios` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `celebrate` | `festejar`, `fiesta` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `thumbsup` | `bien`, `ok`, `aprobado` | `usuario: Member?` | — | 1/10s usuario | — | — |
| `confused` | `confundido`, `dudoso` | `usuario: Member?` | — | 1/10s usuario | — | — |

**APIs externas:** OtakuGIFs, Nekos.best, Waifu.pics, Tenor (fallback).

**Observaciones:**
- `HugView` y `KissView` usan `timeout=None` (vistas persistentes).
- `check_user_interaction_block` retorna `True` cuando no hay guild (lógica invertida).
- Comandos sin cooldown: `bloquear`, `desbloquear`, `bloqueados`.

### 3.6 Pareja / Casamiento (`cogs/casamiento.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `casamiento` | `marry`, `casarse` | `usuario: Member?` | — | 1/10s usuario | `shared.marriage_state`, `shared.kiss_stats` | Requiere racha 15 días para desbloquear. |
| `pareja` | `relacion`, `relationship`, `couple` | `usuario: Member?` | — | 1/8s usuario | `shared.marriage_state`, `shared.kiss_stats`, `shared.hug_stats` | Resumen de pareja. |
| `divorcio` | `divorce`, `separar` | `usuario: Member?` | — | 1/60s usuario | `shared.marriage_state` | Disuelve casamiento. |
| `recuperar` | `recover`, `restaurar` | `usuario: Member?` | — | 1/3600s usuario | `shared.kiss_stats`, `shared.kiss_recoveries` | Máximo 3 recuperaciones mensuales. |
| `test_setstreak` | — (hidden) | `u1, u2: User`, `dias: int` | Owner hardcodeado | — | `shared.kiss_stats` | No usa `@commands.is_owner()`. |
| `test_setkisses` | — (hidden) | `u1, u2: User`, `total: int` | Owner hardcodeado | — | `shared.kiss_stats` | — |
| `test_forceunlock` | — (hidden) | `u1, u2: User` | Owner hardcodeado | — | `shared.marriage_state` | — |
| `test_forcemarry` | — (hidden) | `u1, u2: User` | Owner hardcodeado | — | `shared.marriage_state` | — |
| `test_forcedivorce` | — (hidden) | `u1, u2: User` | Owner hardcodeado | — | `shared.marriage_state` | — |
| `test_resetrecovery` | — (hidden) | `u1, u2: User` | Owner hardcodeado | — | `shared.kiss_recoveries` | — |

**Observaciones:**
- Los comandos `test_*` están ocultos pero no restringidos de forma robusta.
- `OWNER_ID` hardcodeado en el cog.
- Lógica de pareja duplicada parcialmente con `interacciones.py` y `social.py`.

### 3.7 Social (`cogs/social.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `ig` | `instagram`, `insta` | `usuario: str` | — | 3/15s usuario | — | Solo genera URL; no consulta API. |
| `perfil` | `profile` | `usuario: Member?` | — | 1/10s usuario | `shared.marriage_state`, `shared.kiss_stats`, `shared.hug_stats` | Genera imagen PIL de perfil de pareja. |
| `frase` | `lovephrase` | `texto: str` | — | 1/300s usuario | `shared.marriage_state` | Establece frase de amor. Límite 200 chars. |

**Tarea programada:** `kiss_reminder_loop` — diaria a 01:00 UTC. Envía recordatorios a parejas casadas que no se besaron ese día.

### 3.8 Moderación (`cogs/moderacion.py`)

| Comando | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `clear` | `purge`, `borrar`, `limpiar` | `cantidad: int` | `manage_messages` | 3/60s usuario | — | 1-100 mensajes. |
| `timeout` | `mute`, `silenciar` | `miembro: Member`, `minutos: int`, `razón: str?` | `moderate_members` | 2/30s usuario | — | 1-40320 min. Valida jerarquía. |
| `untimeout` | `unmute`, `desilenciar` | `miembro: Member` | `moderate_members` | 3/30s usuario | — | — |
| `adwarn` | — | `usuario: Member`, `razón: str?` | Staff (`is_staff`) | **Sin cooldown** | — | Envía advertencia a canal hardcodeado. |

**Listener:** `on_member_ban` — envía embed de baneo a canal hardcodeado.

**Observaciones:**
- Canales hardcodeados: logs de baneo y reglas (IDs literales en el código original).
- `timeout` valida rango y jerarquía dos veces.
- `adwarn` no tiene cooldown.

### 3.9 Staff (`cogs/staff.py`)

| Comando / Grupo | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `staff metrics` | — | `usuario: Member`, `dias: int?` (30) | Staff / manager | 5/10s usuario | `bot1.staff_metrics`, `bot1.dyno_commands` | Métricas individuales. |
| `staff leaderboard` | — | `metrica: str`, `dias: int?` (30) | `manage_guild` | 5/10s guild | `bot1.staff_metrics` | Ranking por columna dinámica. |
| `staff pending` | — | — | Staff | 5/10s usuario | `bot1.dyno_commands` | Comandos Dyno sin reportar. |
| `staff reports` | — | `usuario: Member?`, `dias: int?` | Staff / manager | 5/10s usuario | `bot1.staff_reports`, `bot1.dyno_commands` | Historial paginado. |
| `staff summary` | — | `dias: int?` (7) | `manage_guild` | 1/30s guild | `bot1.staff_metrics` | Resumen general. |
| `staff clear_stats` | — | `usuario: Member` | `administrator` | 1/30s guild | `bot1.staff_metrics`, `bot1.dyno_commands`, `bot1.staff_reports`, `bot1.report_logs` | Requiere confirmación. |
| `staff config_roles` | — | `accion: str`, `rol: Role` | `administrator` | — | `bot1.staff_config` | Gestión de roles staff. |
| `staff config_channel` | — | `canal: TextChannel` | `administrator` | — | `bot1.staff_config` | Canal de reportes. |
| `staff config_coordinadores` | — | `accion: str`, `rol: Role` | `administrator` | 5/10s usuario | `bot1.staff_config` | Roles coordinadores. |
| `staff config_logs` | — | `canal: TextChannel` | `administrator` | 5/10s usuario | `bot1.staff_config` | Canal de logs. |
| `staff config_moderation` | — | `canal: TextChannel` | `administrator` | 5/10s usuario | `bot1.staff_config` | Canal de moderación Dyno. |
| `staff config_tickets` | — | `accion: str`, `categoria: CategoryChannel` | `administrator` | — | `bot1.staff_config` | Categorías de tickets. |

**Listener:** `on_message` — detecta comandos Dyno (`?warn`, `?ban`, etc.) en canal de moderación y mensajes en canales de tickets.

**Tarea programada:** `cleanup_old_data` — cada 24h, actualmente `pass`.

**Observaciones:**
- `staff report` aparece en la ayuda pero **no está implementado**.
- `on_message` parsea mensajes con prefijo `?` configurable.
- Usa `search_guild_member` (REST) para evitar `GUILD_MEMBERS`.
- F-strings para nombres de columna en SQL (whitelist interna).

### 3.10 Spotify (`cogs/spotify.py`)

| Comando / Grupo | Aliases | Args | Permisos | Cooldown | Datos | Observaciones |
|---|---|---|---|---|---|---|
| `spotify` | `s` | — | — | — | `bot1.spotify_*` | Grupo principal. |
| `spotify whitelist` | — | — | Owner | — | `bot1.spotify_whitelist` | Subgrupo de whitelist. |
| `spotify whitelist add/remove/list` | — | `user: User` | Owner | — | `bot1.spotify_whitelist` | Gestión de whitelist. |
| `spotify conectar` | `con`, `login` | — | Whitelist | — | `bot1.spotify_oauth_state` | Inicia OAuth. Usa modal. |
| `spotify completar` | `finish` | `code: str`, `state: str` | Whitelist | — | `bot1.spotify_tokens`, `bot1.spotify_oauth_state` | Completa OAuth. |
| `spotify status` | `estado` | — | — | — | `bot1.spotify_tokens` | Estado de conexión. |
| `spotify desconectar` | `off`, `logout` | — | — | — | `bot1.spotify_tokens` | Cierra sesión. |
| `spotify play` | `p` | `query: str?` | — | — | `bot1.spotify_tokens` | Reproduce. |
| `spotify pause` | `pa`, `stop` | — | — | — | `bot1.spotify_tokens` | Pausa. |
| `spotify resume` | `r` | — | — | — | `bot1.spotify_tokens` | Reanuda. |
| `spotify siguiente` | `n`, `next`, `skip` | — | — | — | `bot1.spotify_tokens` | Siguiente. |
| `spotify prev` | `b`, `back` | — | — | — | `bot1.spotify_tokens` | Anterior. |
| `spotify volume` | `v`, `vol` | `percent: int` | — | — | `bot1.spotify_tokens` | Volumen 0-100. |
| `spotify search` | `sr` | `query: str` | — | — | `bot1.spotify_tokens` | Buscar canciones. |
| `spotify queue` | `q` | `query: str` | — | — | `bot1.spotify_tokens` | Agregar a cola. |
| `spotify playlist` | `pl` | `playlist: str` | — | — | `bot1.spotify_tokens` | Reproduce playlist. |
| `spotify shuffle` | `sh` | `state: str` | — | — | `bot1.spotify_tokens` | Modo aleatorio. |
| `spotify repeat` | `rep` | `mode: str` | — | — | `bot1.spotify_tokens` | Modo repetición. |
| `sp` | — | `query: str` | — | — | `bot1.spotify_tokens` | Atajo a `spotify play`. |

**Servidor web:** inicia `aiohttp.web` en `cog_load` si `SPOTIFY_ENABLE_WEB=1`. Endpoints `/callback` y `/health`.

**Observaciones:**
- Tokens en texto plano en PostgreSQL.
- Servidor web en `0.0.0.0:PORT`.
- Caché de búsquedas en memoria sin límite de tamaño.
- `OWNER_ID` hardcodeado.

## 4. Listeners, eventos y tareas programadas

### 4.1 Listeners

| Cog | Listener | Intents requeridos | Función |
|---|---|---|---|
| `basicos` | `on_message` (AFK) | `MESSAGE_CONTENT`, `GUILD_MESSAGES` | Gestiona AFK y notifica menciones. |
| `eventos` | `on_ready` | — | Log de inicio y presencia. |
| `eventos` | `on_command_error` | — | Handler global de errores. |
| `eventos` | `on_guild_join` / `on_guild_remove` | `GUILDS` | Actualiza presencia. |
| `eventos` | `on_member_join` / `on_member_remove` | `GUILD_MEMBERS` | Bienvenida/despedida a canales fijos. |
| `eventos` | `on_message` (reportes) | `MESSAGE_CONTENT`, `GUILD_MESSAGES` | Procesa replies con imagen en canal de reportes. |
| `moderacion` | `on_member_ban` | `GUILD_MEMBERS` | Log de baneos. |
| `staff` | `on_message` (Dyno + tickets) | `MESSAGE_CONTENT`, `GUILD_MESSAGES` | Tracking de actividad de staff. |

### 4.2 Tareas programadas

| Cog | Tarea | Frecuencia | Función | Riesgo |
|---|---|---|---|---|
| `social` | `kiss_reminder_loop` | Diaria 01:00 UTC | Recordatorio de beso a parejas. | Itera todas las parejas; estado en memoria. |
| `eventos` | `check_ignored_reminders` | Cada 30 min | Marca recordatorios ignorados >2h. | Estado en memoria; se pierde al reiniciar. |
| `staff` | `cleanup_old_data` | Cada 24h | Placeholder (`pass`). | No limpia nada. |

## 5. Dependencias de datos

### 5.1 Schema `shared` (lectura/escritura)

| Tabla | Cogs | Funcionalidad |
|---|---|---|
| `marriage_state` | `casamiento`, `interacciones`, `social` | Estado de desbloqueo/casamiento/divorcio. |
| `marriage_recoveries` | `casamiento` | Recuperaciones de matrimonio (definida, uso limitado). |
| `kiss_stats` | `casamiento`, `interacciones`, `social` | Contador y racha de besos. |
| `kiss_recoveries` | `casamiento`, `interacciones` | Recuperaciones mensuales de racha. |
| `hug_stats` | `casamiento`, `interacciones`, `social` | Contador de abrazos. |
| `interaction_blocks` | `interacciones`, `casamiento` | Bloqueos de interacciones por servidor. |

### 5.2 Schema `bot1` (exclusivo de WestBot)

| Tabla | Cogs | Funcionalidad |
|---|---|---|
| `channel_configs` | `channel_config` | Configuración por canal. |
| `command_usage` | `channel_config` | Auditoría de uso para límites. |
| `staff_metrics` | `staff`, `ayuda` | Métricas diarias de staff. |
| `dyno_commands` | `staff`, `eventos` | Tracking de comandos Dyno. |
| `tickets` | `staff`, `eventos` | Tracking de canales de ticket. |
| `staff_reports` | `staff` | Reportes completados. |
| `report_logs` | `staff` | Logs de acciones sobre reportes. |
| `ticket_activity_logs` | `staff` | Logs de actividad de tickets. |
| `staff_config` | `staff`, `eventos`, `moderacion`, `ayuda` | Configuración global del sistema staff. |
| `spotify_tokens` | `spotify` | Credenciales OAuth. |
| `spotify_oauth_state` | `spotify` | Nonces OAuth temporales. |
| `spotify_whitelist` | `spotify` | Whitelist beta. |

## 6. Intents de Discord utilizados por Bot1

| Intent | Tipo | Justificación en Bot1 |
|---|---|---|
| `GUILDS` | Estándar | `on_guild_join`, `on_guild_remove`, info de servidor, slash context. |
| `GUILD_MESSAGES` | Estándar | Listeners `on_message` (AFK, reportes, Dyno). |
| `MESSAGE_CONTENT` | Privilegiado | Prefijo `w.`, AFK, parsing de comandos Dyno, reportes con imágenes. |
| `GUILD_MEMBERS` | Privilegiado | `on_member_ban`, `on_member_join`, `on_member_remove`. |
| `DM_MESSAGES` | Estándar | Configurado; comandos por DM. |
| `REACTIONS` | Estándar | Configurado; no se observa uso directo. |

**No solicitado:** `GUILD_PRESENCES`.

## 7. Riesgos y observaciones críticas

### 7.1 Seguridad
- IDs de canal hardcodeados en `moderacion.py`.
- Owner ID hardcodeado en `spotify.py` y `casamiento.py`.
- Tokens Spotify en texto plano.
- Servidor web en `0.0.0.0`.
- Descarga de adjuntos sin validación de tamaño/tipo.
- Comandos `test_*` no restringidos con `@commands.is_owner()`.

### 7.2 Rendimiento y fiabilidad
- `psutil.Process()` síncrono en `botinfo`.
- Vistas interactivas con `timeout=None`.
- Caché de Spotify sin límite.
- `command_usage` sin limpieza.
- Estado AFK y recordatorios en memoria (se pierden al reiniciar).

### 7.3 Calidad de código
- Duplicación de lógica de pareja entre `interacciones`, `casamiento` y `social`.
- Duplicación de resolución de reply en múltiples cogs.
- `timeout` valida rango y jerarquía dos veces.
- `staff report` documentado pero no implementado.
- JSON almacenado en `TEXT`.
- `CREATE TABLE IF NOT EXISTS` disperso en lugar de migraciones versionadas.

### 7.4 Discord compliance
- Varios comandos sin cooldown (`tictactoe`, `rps`, `adivina`, `meme`, `bloquear`, `desbloquear`, `bloqueados`, `adwarn`).
- `MESSAGE_CONTENT` se justifica por prefijo y listeners, pero su uso debe minimizarse.
- `GUILD_MEMBERS` se justifica por ban logs y bienvenida/despedida.

## 8. Recomendaciones previas a la migración

1. **No migrar código muerto** (`modlog_store.py`, `suggestion_store.py`, `ticket_store.py`, `preban_system.py`, comandos `test_*`).
2. **Unificar dominio de pareja** en un único módulo Rust para eliminar duplicación.
3. **Externalizar configuración** (canales, owner IDs, roles) a variables de entorno o config por guild.
4. **Cifrar tokens OAuth** en reposo.
5. **Añadir cooldowns** a comandos que actualmente no los tienen.
6. **Persistir estado** que hoy vive solo en memoria (AFK, recordatorios, envío de recordatorios de beso).
7. **Reemplazar `CREATE TABLE IF NOT EXISTS`** por migraciones SQLx versionadas.

## 9. Referencias

- `config/bot1_config.py`
- `cogs/*.py` (Bot1)
- `utils/*_store.py`
- `docs/database/DATA_ISOLATION_AUDIT.md`
- `docs/database/SQLX_MIGRATION_DESIGN.md`
- `docs/architecture/INTENTS_AUDIT.md`
