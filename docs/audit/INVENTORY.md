# Inventario técnico — auditoría Fase 1

Fecha de inspección: 2026-11-02. Este documento describe el código encontrado; no implica que el bot esté ejecutándose correctamente.

## Resumen de superficies

El repositorio contiene dos bots independientes cargados por `bot.py`:

| Superficie | Prefijo | Extensiones configuradas | Entradas de comando declaradas |
|---|---:|---|---:|
| Bot 1 / WestBot | `w.` y mención | `cogs/` | 104 decoradores de comando/grupo |
| Bot 2 / Cheese Studio | `!` y mención | `cogs_bot2/` | 109 decoradores de comando/grupo |

Las cifras anteriores cuentan declaraciones fuente, incluidos grupos y comandos ocultos; no equivalen necesariamente a comandos registrados en Discord. Todos los `hybrid_command` ofrecen una forma slash y una forma por prefijo si la extensión carga y los intents/configuración lo permiten. Los comandos puros de aplicación de Spotify/Tickets solo ofrecen slash.

## Bot 1 — comandos declarados

Todos los siguientes son híbridos salvo los subcomandos indicados como grupo. Los aliases están entre paréntesis.

| Cog | Comandos y aliases | Parámetros / permisos / notas |
|---|---|---|
| `ayuda` | `help` (`ayuda`); `privacidad` | Help interactivo con select menu; cooldown de usuario 3/60 s. Política de privacidad. |
| `basicos` | `ping`; `avatar` (`av`); `banner`; `userinfo`; `serverinfo`; `afk` (`away`); `botinfo` | Consultas de latencia, perfiles, servidor y bot. `afk` acepta motivo opcional y tiene cooldown 2/30 s; listener de mensajes para AFK. |
| `channel_config` | `channel_config` | Panel de configuración por canal para comandos de interacción/diversión; botones y modales; persiste límites y comandos deshabilitados. |
| `diversion` | `dado` (`roll`, `dice`, `tirar`); `8ball` (`bola8`, `magic8`); `moneda` (`coin`, `flip`, `cara_cruz`); `elegir` (`choose`, `pick`, `escoge`); `porcentaje` (`percent`, `porciento`); `ship` (`amor`, `love`, `compatibilidad`); `tictactoe` (`3enraya`, `ttt`); `rps` (`ppt`, `piedrapapeltijera`); `adivina` (`guess`, `numero`); `ahorcado` (`hangman`); `palabra` (`word`, `adivinapalabra`); `verdad_reto` (`tor`, `truthordare`, `verdadeto`); `meme` (`mem`) | Juegos, aleatoriedad, generación de imágenes de compatibilidad, juego con botones y colección de imágenes. Varios cooldowns por usuario. `tictactoe` usa View/Button. |
| `interacciones` | `bloquear` (`block`); `desbloquear` (`unblock`); `bloqueados` (`blocklist`, `lista_bloqueos`); `hug` (`abrazo`, `abrazar`); `kiss` (`beso`, `besar`); `pat` (`acariciar`); `slap` (`cachetada`); `poke` (`picar`); `cuddle` (`acurrucar`, `mimar`); `highfive` (`choca`, `five`); `tickle` (`cosquillas`); `bite` (`morder`); `punch` (`golpear`, `puñetazo`, `pegar`); `lick` (`lamer`); `dance` (`bailar`); `handhold` (`coger_mano`, `agarrar_mano`); `wink` (`guiñar`); `smug` (`presumir`); `laugh` (`reir`, `risada`); `smile` (`sonreir`, `sonrisa`); `happy` (`feliz`, `alegre`); `cry` (`llorar`, `triste`); `blush` (`rubor`, `vergüenza`); `wave` (`saludar`, `adios`); `celebrate` (`festejar`, `fiesta`); `thumbsup` (`bien`, `ok`, `aprobado`); `confused` (`confundido`, `dudoso`); `stare` (`mirada`, `observar`); `carino` (`afecto`); `angrystare` (`furiosa`, `enojada`) | Bloqueos por usuario y 27 acciones sociales con GIF. La fuente no compila actualmente: carácter Unicode inválido en línea 17. Estas entradas son declaradas en el archivo, pero no verificadas en runtime. Cooldowns 1/8–15 s según acción. |
| `casamiento` | `casamiento` (`marry`, `casarse`); `pareja` (`relacion`, `relationship`, `couple`); `divorcio` (`divorce`, `separar`); `recuperar` (`recover`, `restaurar`); `test_setstreak`; `test_setkisses`; `test_forceunlock`; `test_forcemarry`; `test_forcedivorce`; `test_resetrecovery` | Matrimonio, perfil de pareja, divorcio y recuperación de racha. Los seis `test_*` están ocultos y requieren verificación adicional de control de owner. Persistencia PostgreSQL. |
| `moderacion` | `clear` (`purge`, `borrar`, `limpiar`); `timeout` (`mute`, `silenciar`); `untimeout` (`unmute`, `desilenciar`); `adwarn` | Manage messages, moderate members y permisos equivalentes del bot donde aplica. Cooldowns en los tres primeros. `on_member_ban` publica log. |
| `staff` | Grupo `staff`; `metrics`; `leaderboard`; `pending`; `config_roles`; `config_channel`; `config_coordinadores`; `config_logs`; `config_moderation`; `config_tickets`; `reports`; `summary`; `clear_stats` | Administración de métricas, roles, canales, Dyno, tickets y reportes. Grupo con permisos de administrador por defecto; varios checks/cooldowns. Listener de mensajes para tracking y tareas diarias. |
| `spotify` | Grupo `spotify` (`s`), grupo `whitelist`, `whitelist add/remove/list`, `sp`, `spotify conectar` (`con`, `login`), `completar` (`finish`), `status` (`estado`), `desconectar` (`off`, `logout`), `play` (`p`), `pause` (`pa`, `stop`), `resume` (`r`), `siguiente` (`n`, `next`, `skip`), `prev` (`b`, `back`), `volume` (`v`, `vol`), `search` (`sr`), `queue` (`q`), `playlist` (`pl`), `shuffle` (`sh`), `repeat` (`rep`) | OAuth y control de reproducción. `whitelist` y conexión se fuerzan a slash en varios caminos; whitelist restringida al owner. `sp` es híbrido. Servidor web callback opcional. |
| `social` | `ig` (`instagram`, `insta`); `perfil` (`profile`); `frase` (`lovephrase`) | Perfil Instagram, perfil de pareja e imagen compuesta con Pillow; frase de relación. Cooldowns 3/15, 1/10 y 1/300 s. Tarea diaria para rachas. |

## Bot 2 — comandos declarados

| Cog | Comandos y sistemas |
|---|---|
| `ayuda` | `help` (`ayuda`, `comandos`, `h`), menú select interactivo. |
| `basicos` | `info` (`about`), `ping`, `afk` (`away`); listener de mensajes. |
| `bienvenida` | Evento `on_member_join`; `setwelcome`, `setbackground`, `setchannel`, `togglewelcome`, `welcomeconfig`, `testwelcome`, todos administrativos. Genera imagen de bienvenida con avatar, fondo y texto. |
| `diversion` | Mismos 13 juegos de Bot 1: `dado`, `8ball`, `moneda`, `elegir`, `porcentaje`, `ship`, `tictactoe`, `rps`, `adivina`, `ahorcado`, `palabra`, `verdad_reto`, `meme`. |
| `interacciones` | Mismo conjunto de 30 declaraciones de Bot 1 y el sistema de bloqueo; no verificable por el error de sintaxis del archivo compartido. |
| `casamiento` | Mismos 10 comandos de pareja, incluidos tests ocultos. |
| `moderacion` | `modhelp`; grupo `modconfig` (`modrole`, `channel`, `toggle`, `infractions`); `warn`, `warnings`, `clearwarns`, `delwarn` (`unwarn`), `case`, `clear`, `timeout` (`mute`), `lock` (`bloquear`), `unlock` (`desbloquear`), `slowmode` (`cooldown`, `slow`), `untimeout`, `kick`, `ban`, `unban`, `modstats`, `modlogs`, `caselist`, `note`, `lockdown`, `lockdown_off`. Tarea de expiración de pre-bans cada 5 minutos. |
| `tickets` | `sendtickets`, `setlogchannel`, `tickethelp`, slash `setcategory`, `ticketmods`, `checkpanelconfig`, `addmember`, `removemember`. Panel persistente con cinco botones, canales privados, cierres y modales. |
| `sugerencias` | Grupo `sugerencia` (`suggest`, `sug`): `enviar` (marcado obsoleto), `canal` (`channel`, `set`), `ver` (`view`, `info`), `quitar` (`remove`, `delete`). Listener que transforma mensajes en embeds votables; botones y modal de revisión. |
| `utilidades` | `serverinfo` (`sinfo`), `userinfo` (`uinfo`), `avatar` (`pfp`, `av`), `banner` (`userbanner`). Avatar/banner tienen botones para alternar servidor/global. |
| `social` | Igual que Bot 1. |

## Eventos, tareas y componentes

- `bot.py`: crea dos tareas asyncio y las espera con `gather(return_exceptions=True)`.
- Ambos bots: `setup_hook`, `on_ready`; Bot 2 además `on_command_error`.
- Bot 1: listeners de join/remove de guild, join/remove de miembro, mensajes, errores, baneo y ready; tracking de Dyno/staff y recordatorios ignorados.
- Bot 2: join de miembro, mensajes de AFK/moderación/sugerencias, expiración de pre-ban y callbacks de interacción.
- Componentes Discord: Views, Buttons, Select menus y Modals en ayuda, juegos, configuración de canales, moderación avanzada, tickets, sugerencias, Spotify y utilidades.
- Cooldowns: implementados con `commands.cooldown`, principalmente por usuario; algunos grupos por guild.

## Módulos principales y estado observado

| Módulo | Responsabilidad | Estado de auditoría |
|---|---|---|
| `bot.py`, `bot1_main.py`, `bot2_main.py` | Arranque multi-bot y carga de cogs | Implementado en fuente; no ejecutado |
| `config/*.py` | Entorno, prefijos, intents, cogs | Implementado; contiene fallback de clave sensible hardcodeada que debe eliminarse en diseño |
| `utils/db.py` | Pool PostgreSQL compartido | Implementado; falla deliberadamente si falta `DATABASE_URL` |
| `utils/*_store.py` | Persistencia de pareja, GIF interactions, Spotify, tickets, sugerencias, moderación y staff | Implementado en fuente; esquemas no migrados formalmente |
| `utils/nekosapi_handler.py` | Fallback multi-API de GIF | Implementado con caché de categorías en memoria |
| `message_builder.py` | Imagen de bienvenida | Implementado, pero parece código legado paralelo a `cogs_bot2/bienvenida.py` |
| `data/*.db` | Artefactos SQLite existentes | No se inspeccionaron internamente por ser binarios |
| `cogs/interacciones.py` | Interacciones Bot 1 | Incompleto/bloqueante: error de parseo |

## Hallazgos de duplicación y abandono

- `cogs/` y `cogs_bot2/` duplican social, diversión, interacciones y casamiento con diferencias potenciales; deben tratarse como dos superficies de comportamiento, no fusionarse sin pruebas.
- `MODERATION_SYSTEM.md` y `IMPLEMENTACION_MODERACION.md` mencionan módulos no presentes (`moderation_advanced.py`, `channel_lockdown.py`, `time_parser.py`, `moderation_utils.py`) y comandos no visibles en el cog cargado (`softban`, subcomandos `case info/list/reason`, `note add/list`). Son documentación histórica, no evidencia de implementación actual.
- `message (1).txt` es un bot legado independiente de bienvenida con JSON local y prefijo `!`; no se carga desde `bot.py`.
