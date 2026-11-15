# Matriz de paridad de comandos y superficies — WestBot

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

**Alcance:** WestBot (Bot 1, prefijo `w.`, carpeta `cogs/`). Cheese Studio (Bot 2) queda fuera.

**Fecha de auditoría:** 2026-11-14.  
**Actualización Fase 7 (auditoría final):** 2026-11-15. La matriz usa los estados `PENDIENTE`, `IMPLEMENTADA`, `INTEGRADA`, `PROBADA` y `BLOQUEADA`. `INTEGRADA` no equivale a paridad runtime verificada; ver sección 12.

**Autoridad funcional:** declaraciones y rutas fuente del working tree (`cogs/`, `utils/`, configuración de Bot 1). Los conteos describen callbacks declarados, no registro remoto ni operación runtime. No se encontró sincronización Slash (`tree.sync()`) en `bot1_main.py`; el registro real debe verificarse en entorno aislado.

**Convenciones de estado — auditoría final Fase 7:**

- `PENDIENTE`: funcionalidad no implementada, incompleta o reemplazada por una versión que no conserva el comportamiento.
- `IMPLEMENTADA`: existe lógica Rust, pero no está conectada al árbol/eventos o no tiene persistencia/integración completa.
- `INTEGRADA`: está conectada al cliente, registro, eventos o persistencia; no existe evidencia funcional runtime suficiente para considerarla probada.
- `PROBADA`: existe evidencia verificable de ejecución (prueba unitaria/integración/runtime aislado) que valida la lógica, no solo el registro.
- `BLOQUEADA`: la validación o el uso depende de un bloqueador externo o de una decisión pendiente.

La auditoría final no considera `INTEGRADA` como equivalente a `PROBADA`. Las pruebas de árbol validan registro y callbacks, no el comportamiento completo en Discord.

---

## 1. Resumen numérico

| Superficie | Cantidad |
|---|---|
| Comandos individuales raíz (65 públicos + 6 ocultos) | 71 |
| Grupos raíz | 2 (`spotify`, `staff`) |
| Entradas de nivel superior potenciales | 73 (71 comandos individuales + 2 grupos raíz) |
| Grupo anidado | 1 (`spotify whitelist`) |
| Subcomandos hoja | 30 (15 Spotify + 3 whitelist + 12 staff) |
| **Total nodos/callbacks declarados** | **104** |
| Listeners (`@commands.Cog.listener`) | 10 |
| Loops (`@tasks.loop`; 2 operativos, 1 placeholder) | 3 |
| Clases `View` | 9 |
| Vistas temporales inline adicionales | 3 + 1 botón dinámico en flujo de reporte |
| Views persistentes/reanudables tras reinicio verificadas | 0 |
| Clases `Modal` | 4 |
| Stores / repositorios | 8 |
| Tablas candidatas WestBot en dump referenciadas por código | 18 |

**Jerarquía exacta:** 71 comandos individuales + 2 grupos raíz + 1 grupo anidado + 30 comandos hoja = 104 definiciones/callbacks. `/spotify whitelist` no es una raíz de aplicación. Las 71 raíces individuales incluyen seis comandos de prueba `hidden=True`; esa bandera no se considera una política de exclusión del registro Slash.

---

## 2. Comandos raíz / híbridos

| ID | Comando | Aliases | Cog | Tipo | Permisos | Cooldown | Persistencia | Componentes | Estado |
|---|---|---|---|---|---|---|---|---|---|
| CP-001 | `help` | `ayuda` | `ayuda` | híbrido | — | 3/60 usuario | — | HelpView, Select, botones | INTEGRADA |
| CP-002 | `privacidad` | — | `ayuda` | híbrido | — | 3/60 usuario | `PRIVACY_POLICY_URL` | — | INTEGRADA |
| CP-003 | `ping` | — | `basicos` | híbrido | — | 1/5 usuario | — | — | INTEGRADA |
| CP-004 | `avatar` | `av` | `basicos` | híbrido | — | 2/10 usuario | — | AvatarToggleView | INTEGRADA |
| CP-005 | `banner` | — | `basicos` | híbrido | — | 2/15 usuario | — | Botones toggle | INTEGRADA |
| CP-006 | `userinfo` | — | `basicos` | híbrido | — | 3/20 usuario | — | — | INTEGRADA |
| CP-007 | `serverinfo` | — | `basicos` | híbrido | — | 1/30 usuario | — | — | INTEGRADA |
| CP-008 | `botinfo` | — | `basicos` | híbrido | — | 2/30 usuario | — | — | INTEGRADA |
| CP-009 | `afk` | `away` | `basicos` | híbrido | — | 2/30 usuario | memoria (`afk_status`) | listener `on_message` | INTEGRADA |
| CP-010 | `channel_config` | — | `channel_config` | híbrido | `manage_channels` | — | `channel_configs`, `command_usage` | ChannelConfigView, LimitsModal, SpecificCommandsModal | INTEGRADA |
| CP-011 | `dado` | `roll`, `dice`, `tirar` | `diversion` | híbrido | — | 3/10 usuario | — | — | INTEGRADA |
| CP-012 | `8ball` | `bola8`, `magic8` | `diversion` | híbrido | — | 3/10 usuario | — | — | INTEGRADA |
| CP-013 | `moneda` | `coin`, `flip`, `cara_cruz` | `diversion` | híbrido | — | 5/10 usuario | — | — | INTEGRADA |
| CP-014 | `elegir` | `choose`, `pick`, `escoge` | `diversion` | híbrido | — | 2/10 usuario | — | — | INTEGRADA |
| CP-015 | `porcentaje` | `percent`, `porciento` | `diversion` | híbrido | — | 3/15 usuario | — | — | INTEGRADA |
| CP-016 | `ship` | `amor`, `love`, `compatibilidad` | `diversion` | híbrido | — | 2/30 usuario | — | Imagen generada (Pillow) | INTEGRADA |
| CP-017 | `tictactoe` | `3enraya`, `ttt` | `diversion` | híbrido | — | — | — | View con 9 botones | INTEGRADA |
| CP-018 | `rps` | `ppt`, `piedrapapeltijera` | `diversion` | híbrido | — | — | — | — | INTEGRADA |
| CP-019 | `adivina` | `guess`, `numero` | `diversion` | híbrido | — | — | — | — | INTEGRADA |
| CP-020 | `ahorcado` | `hangman` | `diversion` | híbrido | — | 1/30 usuario | — | — | INTEGRADA |
| CP-021 | `palabra` | `word`, `adivinapalabra` | `diversion` | híbrido | — | 1/45 usuario | — | — | INTEGRADA |
| CP-022 | `verdad_reto` | `tor`, `truthordare`, `verdadeto` | `diversion` | híbrido | — | 2/60 usuario | — | — | INTEGRADA |
| CP-023 | `meme` | `mem` | `diversion` | híbrido | — | — | — | Embed con imagen estática | INTEGRADA |
| CP-024 | `bloquear` | `block` | `interacciones` | híbrido | — | — | `interaction_blocks` | — | INTEGRADA |
| CP-025 | `desbloquear` | `unblock` | `interacciones` | híbrido | — | — | `interaction_blocks` | — | INTEGRADA |
| CP-026 | `bloqueados` | `blocklist`, `lista_bloqueos` | `interacciones` | híbrido | — | — | `interaction_blocks` | BlocklistView | INTEGRADA |
| CP-027 | `hug` | `abrazo`, `abrazar` | `interacciones` | híbrido | — | 1/15 usuario | `hug_stats` | HugView | INTEGRADA |
| CP-028 | `kiss` | `beso`, `besar` | `interacciones` | híbrido | — | 1/8 usuario | `kiss_stats`, `kiss_recoveries`, `marriage_state` | KissView | INTEGRADA |
| CP-029 | `pat` | `acariciar` | `interacciones` | híbrido | — | 1/15 usuario | — | — | INTEGRADA |
| CP-030 | `slap` | `cachetada` | `interacciones` | híbrido | — | 1/15 usuario | — | — | INTEGRADA |
| CP-031 | `poke` | `picar` | `interacciones` | híbrido | — | 1/15 usuario | — | — | INTEGRADA |
| CP-032 | `cuddle` | `acurrucar`, `mimar` | `interacciones` | híbrido | — | 1/15 usuario | — | — | INTEGRADA |
| CP-033 | `highfive` | `choca`, `five` | `interacciones` | híbrido | — | 1/15 usuario | — | — | INTEGRADA |
| CP-034 | `tickle` | `cosquillas` | `interacciones` | híbrido | — | 1/15 usuario | — | — | INTEGRADA |
| CP-035 | `bite` | `morder` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-036 | `punch` | `golpear`, `puñetazo`, `pegar` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-037 | `lick` | `lamer` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-038 | `dance` | `bailar` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-039 | `handhold` | `coger_mano`, `agarrar_mano` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-040 | `wink` | `guiñar` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-041 | `smug` | `presumir` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-042 | `laugh` | `reir`, `risada` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-043 | `smile` | `sonreir`, `sonrisa` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-044 | `happy` | `feliz`, `alegre` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-045 | `cry` | `llorar`, `triste` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-046 | `blush` | `rubor`, `vergüenza` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-047 | `wave` | `saludar`, `adios` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-048 | `celebrate` | `festejar`, `fiesta` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-049 | `thumbsup` | `bien`, `ok`, `aprobado` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-050 | `confused` | `confundido`, `dudoso` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-051 | `stare` | `mirada`, `observar` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-052 | `carino` | `afecto` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-053 | `angrystare` | `furiosa`, `enojada` | `interacciones` | híbrido | — | 1/10 usuario | — | — | INTEGRADA |
| CP-054 | `casamiento` | `marry`, `casarse` | `casamiento` | híbrido | — | 1/10 usuario | `marriage_state`, `kiss_stats` | — | INTEGRADA |
| CP-055 | `pareja` | `relacion`, `relationship`, `couple` | `casamiento` | híbrido | — | 1/8 usuario | `marriage_state`, `kiss_stats`, `hug_stats` | — | INTEGRADA |
| CP-056 | `divorcio` | `divorce`, `separar` | `casamiento` | híbrido | — | 1/60 usuario | `marriage_state` | — | INTEGRADA |
| CP-057 | `recuperar` | `recover`, `restaurar` | `casamiento` | híbrido | — | 1/3600 usuario | `kiss_stats`, `kiss_recoveries` | — | INTEGRADA |
| CP-058 | `clear` | `purge`, `borrar`, `limpiar` | `moderacion` | híbrido | `manage_messages` (bot y usuario) | 3/60 usuario | — | — | INTEGRADA |
| CP-059 | `timeout` | `mute`, `silenciar` | `moderacion` | híbrido | `moderate_members` (bot y usuario) | 2/30 usuario | — | — | INTEGRADA |
| CP-060 | `untimeout` | `unmute`, `desilenciar` | `moderacion` | híbrido | `moderate_members` (bot y usuario) | 3/30 usuario | — | — | INTEGRADA |
| CP-061 | `adwarn` | — | `moderacion` | híbrido | staff (`is_staff`) | — | — | Embed advertencia | INTEGRADA |
| CP-062 | `ig` | `instagram`, `insta` | `social` | híbrido | — | 3/15 usuario | — | — | INTEGRADA |
| CP-063 | `perfil` | `profile` | `social` | híbrido | — | 1/10 usuario | `marriage_state`, `kiss_stats`, `hug_stats` | Imagen generada (Pillow) | INTEGRADA |
| CP-064 | `frase` | `lovephrase` | `social` | híbrido | — | 1/300 usuario | `marriage_state` | — | INTEGRADA |
| CP-065 | `sp` | — | `spotify` | híbrido | — | — | `spotify_tokens` | — | INTEGRADA |

### Comandos ocultos (solo owner / testing)

| ID | Comando | Cog | Aliases | Permisos | Estado |
|---|---|---|---|---|---|
| CP-066 | `test_setstreak` | `casamiento` | — | owner hardcoded (`OWNER_ID = 901132193185820682`) | INTEGRADA |
| CP-067 | `test_setkisses` | `casamiento` | — | owner hardcoded | INTEGRADA |
| CP-068 | `test_forceunlock` | `casamiento` | — | owner hardcoded | INTEGRADA |
| CP-069 | `test_forcemarry` | `casamiento` | — | owner hardcoded | INTEGRADA |
| CP-070 | `test_forcedivorce` | `casamiento` | — | owner hardcoded | INTEGRADA |
| CP-071 | `test_resetrecovery` | `casamiento` | — | owner hardcoded | INTEGRADA |

---

## 3. Grupos y subcomandos

### Grupo `spotify` (alias raíz `s`)

| ID | Subcomando | Aliases | Persistencia | Notas | Estado |
|---|---|---|---|---|---|
| CP-072 | `spotify conectar` | `con`, `login` | `spotify_oauth_state` | El handler rechaza prefijo; los aliases son solo de prefijo | INTEGRADA |
| CP-073 | `spotify completar` | `finish` | `spotify_tokens` | El handler rechaza prefijo; consume state con SELECT+DELETE no atómico | INTEGRADA |
| CP-074 | `spotify status` | `estado` | `spotify_tokens` | — | INTEGRADA |
| CP-075 | `spotify desconectar` | `off`, `logout` | `spotify_tokens` | — | INTEGRADA |
| CP-076 | `spotify play` | `p` | `spotify_tokens` | — | INTEGRADA |
| CP-077 | `spotify pause` | `pa`, `stop` | `spotify_tokens` | — | INTEGRADA |
| CP-078 | `spotify resume` | `r` | `spotify_tokens` | — | INTEGRADA |
| CP-079 | `spotify siguiente` | `n`, `next`, `skip` | `spotify_tokens` | — | INTEGRADA |
| CP-080 | `spotify prev` | `b`, `back` | `spotify_tokens` | — | INTEGRADA |
| CP-081 | `spotify volume` | `v`, `vol` | `spotify_tokens` | — | INTEGRADA |
| CP-082 | `spotify search` | `sr` | `spotify_tokens` | — | INTEGRADA |
| CP-083 | `spotify queue` | `q` | `spotify_tokens` | — | INTEGRADA |
| CP-084 | `spotify playlist` | `pl` | `spotify_tokens` | — | INTEGRADA |
| CP-085 | `spotify shuffle` | `sh` | `spotify_tokens` | — | INTEGRADA |
| CP-086 | `spotify repeat` | `rep` | `spotify_tokens` | — | INTEGRADA |

### Subgrupo `spotify whitelist` (hijo de `/spotify`)

| ID | Subcomando | Permisos | Persistencia | Estado |
|---|---|---|---|---|
| CP-087 | `spotify whitelist add` | owner hardcoded | `spotify_whitelist` | INTEGRADA |
| CP-088 | `spotify whitelist remove` | owner hardcoded | `spotify_whitelist` | INTEGRADA |
| CP-089 | `spotify whitelist list` | owner hardcoded | `spotify_whitelist` | INTEGRADA |

### Grupo `staff`

| ID | Subcomando | Permisos | Persistencia | Componentes | Estado |
|---|---|---|---|---|---|
| CP-090 | `staff metrics` | staff / manage_guild para otros | `staff_metrics`, `dyno_commands` | — | INTEGRADA |
| CP-091 | `staff leaderboard` | `manage_guild` | `staff_metrics` | — | INTEGRADA |
| CP-092 | `staff pending` | staff | `dyno_commands` | — | INTEGRADA |
| CP-093 | `staff config_roles` | `administrator` | `staff_config` | — | INTEGRADA |
| CP-094 | `staff config_channel` | `administrator` | `staff_config` | — | INTEGRADA |
| CP-095 | `staff config_coordinadores` | `administrator` | `staff_config` | — | INTEGRADA |
| CP-096 | `staff config_logs` | `administrator` | `staff_config` | — | INTEGRADA |
| CP-097 | `staff config_moderation` | `administrator` | `staff_config` | — | INTEGRADA |
| CP-098 | `staff config_tickets` | `administrator` | `staff_config` | — | INTEGRADA |
| CP-099 | `staff reports` | staff / manage_guild para otros | `staff_reports`, `dyno_commands` | StaffReportsPaginationView | INTEGRADA |
| CP-100 | `staff summary` | `manage_guild` | `staff_metrics` | — | INTEGRADA |
| CP-101 | `staff clear_stats` | `administrator` | `staff_metrics`, `dyno_commands`, `staff_reports`, `report_logs` | ConfirmClearStatsView | INTEGRADA |

### Callbacks de grupos (también deben tener IDs de trazabilidad)

| ID | Nodo | Comportamiento por fuente | Estado |
|---|---|---|---|
| CP-102 | Grupo raíz `spotify` (alias `s` en prefijo) | `w.spotify` muestra indicaciones; `/spotify` como comando base no es invocable cuando contiene opciones Slash | INTEGRADA |
| CP-103 | Grupo anidado `spotify whitelist` | En prefijo muestra que debe usarse Slash; grupo Slash contiene `add/remove/list` | INTEGRADA |
| CP-104 | Grupo raíz `staff` | `w.staff` muestra menú; `/staff` sin subcomando no es invocable en el árbol Slash | INTEGRADA |

---

## 4. Listeners, tareas y eventos

| ID | Nombre | Cog | Intent requerido | Disparador | Estado |
|---|---|---|---|---|---|
| EV-001 | `on_ready` | `eventos` | — | Gateway Ready | INTEGRADA |
| EV-002 | `on_command_error` | `eventos` | — | Error de comando | INTEGRADA |
| EV-003 | `on_guild_join` | `eventos` | `GUILDS` | Bot añadido a servidor | INTEGRADA |
| EV-004 | `on_guild_remove` | `eventos` | `GUILDS` | Bot removido de servidor | INTEGRADA |
| EV-005 | `on_member_join` | `eventos` | `GUILD_MEMBERS` | Miembro nuevo | INTEGRADA |
| EV-006 | `on_member_remove` | `eventos` | `GUILD_MEMBERS` | Miembro sale | INTEGRADA |
| EV-007 | `on_message` (AFK) | `basicos` | `MESSAGE_CONTENT`, `GUILD_MESSAGES` | Mensaje en guild | INTEGRADA |
| EV-008 | `on_message` (recordatorios/reportes) | `eventos` | `MESSAGE_CONTENT`, `GUILD_MESSAGES` | Reply con imagen en canal de reportes | INTEGRADA |
| EV-009 | `on_message` (Dyno + tickets) | `staff` | `MESSAGE_CONTENT`, `GUILD_MESSAGES` | Mensaje en canal de moderación/tickets | INTEGRADA |
| EV-010 | `on_member_ban` | `moderacion` | `GUILD_MODERATION` | Usuario baneado | INTEGRADA |

### Tareas programadas

| ID | Nombre | Cog | Frecuencia | Propósito | Estado |
|---|---|---|---|---|---|
| JOB-001 | `check_ignored_reminders` | `eventos` | 30 min | Recordatorios de staff sin respuesta > 2h | INTEGRADA |
| JOB-002 | `kiss_reminder_loop` | `social` | 01:00 UTC diario | Recordar beso a parejas casadas | INTEGRADA |
| JOB-003 | `cleanup_old_data` | `staff` | 24 h | Placeholder sin implementación real; no hay conducta que replicar sin decisión de producto | PENDIENTE |

---

## 5. Views y Modals

| ID | Clase | Cog | Tipo | Uso | Estado |
|---|---|---|---|---|---|
| UI-001 | `HelpView` | `ayuda` | View | Select menu + paginación de ayuda | INTEGRADA |
| UI-002 | `AvatarToggleView` | `basicos` | View | Botones servidor/global para avatar | INTEGRADA |
| UI-003 | `ChannelConfigView` | `channel_config` | View | Habilitar/deshabilitar/límites/comandos | INTEGRADA |
| UI-004 | `LimitsModal` | `channel_config` | Modal | Configurar límites de uso | INTEGRADA |
| UI-005 | `SpecificCommandsModal` | `channel_config` | Modal | Deshabilitar comandos específicos | INTEGRADA |
| UI-006 | `HugView` | `interacciones` | View | Aceptar/rechazar abrazo | INTEGRADA |
| UI-007 | `KissView` | `interacciones` | View | Aceptar/rechazar beso | INTEGRADA |
| UI-008 | `BlocklistView` | `interacciones` | View | Paginación de bloqueos | INTEGRADA |
| UI-009 | `_SpotifyConnectView` | `spotify` | View | Botón link + modal OAuth | INTEGRADA |
| UI-010 | `_SpotifyConnectModal` | `spotify` | Modal | Pegar CODE/STATE | PENDIENTE |
| UI-011 | `ConfirmClearStatsView` | `staff` | View | Confirmar limpieza de estadísticas | INTEGRADA |
| UI-012 | `StaffReportsPaginationView` | `staff` | View | Paginación de reportes | INTEGRADA |
| UI-013 | `QuickReportModal` | `staff` | Modal | Completar reporte con info adicional | INTEGRADA |
| UI-014 | `HelpSelect` | `ayuda` | Select | Selector de categorías usado dentro de `HelpView` | INTEGRADA |
| UI-015 | `TicTacToeButton` | `diversion` | Botón dinámico | 9 botones temporales; callbacks mutan tablero en memoria | INTEGRADA |
| UI-016 | `CompleteReportButton` | `eventos` | Botón dinámico | View temporal con `timeout=None`, sin registro persistente del handler al arrancar | INTEGRADA |

Las 9 clases `View` no son persistentes: tienen timeout finito o estado solo en memoria; no se encontró `add_view` de WestBot. También se construyen tres vistas inline (banner, tic-tac-toe, completar reporte). `timeout=None` en el flujo de reporte por sí solo no permite reanudar callbacks tras reinicio.

---

## 6. Stores / repositorios

| ID | Store | Tablas gestionadas | Responsabilidad | Estado |
|---|---|---|---|---|
| STORE-001 | `ChannelConfig` (cog) | `channel_configs`, `command_usage` | Configuración por canal y conteo de uso | PROBADA |
| STORE-002 | `KissStore` | `kiss_stats`, `kiss_recoveries` | Rachas, totales y recuperaciones de besos | PROBADA |
| STORE-003 | `HugStore` | `hug_stats` | Contador de abrazos | PROBADA |
| STORE-004 | `MarriageStore` | `marriage_state`, `marriage_recoveries` | Estado de pareja/casamiento | PROBADA |
| STORE-005 | `InteractionBlockStore` | `interaction_blocks` | Bloqueos de interacciones + migración legacy JSON | PROBADA |
| STORE-006 | `SpotifyTokenStore` | `spotify_tokens`, `spotify_oauth_state`, `spotify_whitelist` | Tokens, state OAuth y whitelist | INTEGRADA |
| STORE-007 | `StaffMetricsDB` | `staff_metrics`, `dyno_commands`, `tickets`, `staff_reports`, `report_logs`, `ticket_activity_logs` | Métricas, tracking Dyno, reportes y tickets; se crea `report_logs` y se borra en clear, pero no se encontró una ruta de inserción | PROBADA |
| STORE-008 | `StaffConfig` | `staff_config` | Configuración JSON por clave (roles, canales, etc.) | PROBADA |

---

## 7. Integraciones externas

| ID | Integración | Endpoints / uso | Fallbacks | Estado |
|---|---|---|---|---|
| INT-001 | OtakuGIFs | `api.otakugifs.xyz/gif` | — | INTEGRADA |
| INT-002 | Nekos.best | `nekos.best/api/v2` | — | INTEGRADA |
| INT-003 | waifu.pics | `api.waifu.pics/sfw/{reaction}` | GIFs legados | INTEGRADA |
| INT-004 | Tenor (assets) | URLs estáticas | fallback final | INTEGRADA |
| INT-005 | Spotify OAuth + Web API | `accounts.spotify.com`, `api.spotify.com/v1` | — | INTEGRADA |
| INT-006 | Discord CDN | avatares, banners, adjuntos | — | INTEGRADA |

---

## 8. Intents requeridos (ver `docs/architecture/westbot-port/INTENTS_AUDIT.md`)

| Intent | Tipo | Justificación WestBot |
|---|---|---|
| `GUILDS` | Estándar | Cache, serverinfo, configuración, slash context |
| `GUILD_MESSAGES` | Estándar | Prefijo `w.`, AFK, tracking Dyno, reportes |
| `DIRECT_MESSAGES` | Estándar | Necesario si se conserva `w.` en DM; OAuth usa callback HTTP. No se confirmó paridad DM de comandos que usan `ctx.guild`. |
| `GUILD_MEMBERS` | Privilegiado | Activo: listeners cargados `on_member_join`/`on_member_remove` publican bienvenida/despedida. El comentario contrario en `bot1_config.py` es obsoleto. |
| `MESSAGE_CONTENT` | Privilegiado | Prefijo `w.`, AFK, tracking Dyno y lectura de attachments/replies de reportes |
| `GUILD_MODERATION` | Estándar | `on_member_ban` log |
| `GUILD_PRESENCES` | Privilegiado | **No solicitado** (solo presencia propia) |
| `GUILD_MESSAGE_REACTIONS` | Estándar | Python lo habilita, pero no hay listener confirmado; Rust no debe solicitarlo sin comportamiento que lo requiera. |

---

## 9. Dependencias compartidas y riesgos

1. **GIFs:** 27 acciones sociales dependen del mismo `get_anime_gif`; cambios en proveedores afectan a CP-027–CP-053.
2. **Pareja:** `casamiento`, `pareja`, `divorcio`, `recuperar`, `perfil`, `frase`, `kiss`, `hug` comparten `marriage_state`, `kiss_stats`, `kiss_recoveries`, `hug_stats`. Bot 2 Python importa los mismos stores y escribe/lee las seis tablas sociales junto con `interaction_blocks`; estas tablas deben permanecer en `public` y aceptar escritores concurrentes sin cambiar pair_key/schema.
3. **Staff:** `staff` (CP-090–CP-101), `adwarn` (CP-061), `moderacion` (CP-058–CP-060) y los listeners EV-008/EV-009 comparten `staff_config`, `staff_metrics`, `dyno_commands`, `staff_reports`.
4. **Configuración por canal:** `channel_config` (CP-010) y muchos comandos de diversión/interacciones consultan `channel_configs`/`command_usage`.
5. **Imagen:** `ship` (CP-016) y `perfil` (CP-063) generan imágenes con Pillow; requieren fuentes equivalentes en Rust.
6. **Spotify:** CP-065 y CP-072–CP-086 comparten OAuth, token store y semáforo.

---

## 10. Notas de auditoría

- El archivo `cogs/interacciones.py` fue verificado con `python -m py_compile` y parsea correctamente; ya no presenta el error de sintaxis histórico.
- La implementación Rust fue trasladada a `/home/aron/Documents/rustbot`; el repositorio Python ya no contiene `Cargo.toml`, `src/`, `tests/` ni `migrations/` de Rust.
- El dump y catálogo de código listan 18 tablas candidatas WestBot. La relación de tablas restantes con Cheese Studio/legacy debe considerarse una clasificación documentada, no inferida solo por nombres.
- Los comandos ocultos CP-066–CP-071 usan un `OWNER_ID` hardcodeado; esto es un riesgo de seguridad a corregir en Rust mediante variable de entorno.
- Discord no dispone de aliases Slash. Los aliases Python son triggers de prefijo; no se promete que aparezcan como nombres Slash. En Poise `aliases` aplica solo a prefijo.
- No se inspeccionaron aquí todas las firmas, defaults, opciones Slash, errores y respuestas de cada comando; completar esa información desde decoradores/callbacks antes de marcar cualquier fila como paridad.
- La ayuda estática menciona `/staff report`, que no aparece como comando registrado; el flujo de reporte actual usa listener reply/attachment y `QuickReportModal`.
- `staff clear_stats` borra `staff_metrics`, `dyno_commands`, `staff_reports` y `report_logs`; no borra `tickets` ni `ticket_activity_logs` aunque el texto del comando diga que elimina todas las estadísticas.
- El comando de prueba `test_setkisses` llega a una inserción con `last_kiss_date=''` en una columna PostgreSQL `DATE`, valor incompatible con el tipo y potencialmente fallido.
- Ayuda/embeds contienen recuentos y sintaxis estática que no necesariamente siguen el árbol real; por ejemplo, `config_roles`/`config_tickets` reciben una opción `accion`, no hijos Slash `add/remove/list`.
- Hay read-modify-write concurrente en rachas/recuperaciones, métricas y participantes de tickets. OAuth state se consume con SELECT y luego DELETE en dos sentencias. No declarar estas operaciones atómicas hasta implementar y probar su contrato Rust.
- El valor de API key literal detectado en configuración se documenta como incidente pendiente sin reproducir su contenido aquí.

---

## 11. Estado de implementación Fase 4

**Paquete:** `rustbot` (Rust stable). **Estado de compilación:** `cargo check`, `cargo clippy -D warnings` y `cargo test` verdes con PostgreSQL aislado.

| Lote | Implementado | Pruebas | Pendiente |
|---|---|---|---|
| Fundamentos | Paquete, config env, errores, tracing, HTTP, cooldowns Poise, intents y registro guild/global | Unitarias + árbol de 73 raíces | Publicación global explícita y smoke test Gateway |
| Básicos/ayuda | `ping`, `avatar`, `banner`, `userinfo`, `serverinfo`, `botinfo`, `afk`, `help`, `privacidad` | Unitarias + árbol | Embeds/componentes en guild aislado |
| Interacciones | 27 acciones GIF + `bloquear`, `desbloquear`, `bloqueados`; fallback OtakuGIFs/Nekos.best/waifu.pics/Tenor | Integración de bloqueos; prueba de fallback | Botones hug/kiss y paginación en guild aislado |
| Pareja | `casamiento`, `pareja`, `divorcio`, `recuperar`, 6 `test_*`, `perfil`, `frase`, `ig` | Integración de rachas, recuperación, matrimonio y bloqueos | Imagen de perfil y owner-only en guild aislado |
| Diversión | 13 comandos, ship con imagen, tic-tac-toe con botones, juegos por collector | Unitarias de módulos; árbol | Jugadas multiusuario y adjuntos en guild aislado |
| Moderación | `clear`, `timeout`, `untimeout`, `adwarn`, log de ban | Compilación + reglas de validación | Jerarquía real de roles en guild aislado |
| Staff | Grupo con 12 subcomandos, métricas, ranking, pendientes, reportes, resumen, limpieza y configuración; Dyno/tickets/reportes | Integración de métricas, Dyno, reportes y tickets | Flujo completo de adjunto/modal y logs en guild aislado |
| Spotify | OAuth con state atómico, callback Axum, status, desconexión, play/pause/resume/next/prev/volume/search/queue/playlist/shuffle/repeat, whitelist | Persistencia de state/tokens; compilación | OAuth real y control de reproducción requieren credenciales y dispositivo Premium |

**Dependencias externas no probadas en esta fase:** Discord real, Spotify Web API, proveedores GIF, generación de imágenes con avatares reales.

**Bloqueadores vigentes:** rotación/confirmación de la API key literal de Python, schema vivo/backup restaurado y verificación del registro Slash del bot Python. Ninguno impide compilar o probar el código Rust contra la base aislada.

---

## 12. Resultado de auditoría final — Fase 7

**Veredicto:** `BLOQUEADO` para producción y `PARCIAL` en cobertura funcional.

| Categoría | Total | PROBADA | INTEGRADA | IMPLEMENTADA | PENDIENTE | BLOQUEADA |
|---|---:|---:|---:|---:|---:|---:|
| Nodos de comando | 104 | 0 | 104 | 0 | 0 | 0 |
| Listeners/eventos | 10 | 0 | 10 | 0 | 0 | 0 |
| Jobs | 3 | 0 | 2 | 0 | 1 | 0 |
| Componentes/UI | 16 | 0 | 15 | 0 | 1 | 0 |
| Stores/repositorios | 8 | 7 | 1 | 0 | 0 | 0 |
| Tablas PostgreSQL | 18 | 0 | 18 | 0 | 0 | 0 |
| Integraciones externas | 6 | 0 | 6 | 0 | 0 | 0 |

**Lectura correcta:** los 104 nodos están *integrados* en el árbol y sus callbacks existen; no están *probados* funcionalmente en Discord. Las únicas pruebas con lógica real y PostgreSQL son los stores/repositorios y la migración en base aislada.

**Pendientes funcionales concretos:** `SpotifyConnectModal` (se usa enlace + `/spotify completar`) y `cleanup_old_data` (placeholder de producto). Los toggles, paginaciones y modal de reporte fueron integrados.

**Bloqueadores de validación:** ausencia de schema vivo/backup con datos, ausencia de guild/token de smoke test, OAuth Spotify real no probado, `SpotifyConnectModal` pendiente y advisory de `libsqlite3-sys` en dependencia opcional no enlazada. B20/B21 resueltos para estructura aislada; 49 tests verdes.