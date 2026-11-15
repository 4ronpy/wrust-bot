# Matriz de paridad WestBot ↔ RustBot

**Fase:** 7.1 — Estado inicial de paridad.  
**Fecha:** 2026-11-08  
**Actualizado por:** Fase 7.1 (auditoría y rediseño).  
**Próxima actualización:** al finalizar cada fase de implementación.

## 1. Convenciones

| Estado | Significado |
|---|---|
| `NOT_STARTED` | No se ha iniciado la migración. |
| `IN_PROGRESS` | En desarrollo. |
| `NEEDS_REVIEW` | Implementado; pendiente de revisión de paridad. |
| `PARITY_CONFIRMED` | Comportamiento verificado contra Bot1 Python. |
| `REDESIGNED` | Se rediseñó intencionalmente; paridad parcial o nueva semántica. |
| `EXCLUDED` | Fuera de alcance o no migrar. |

## 2. Estado por dominio

### 2.1 Ayuda

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `help` | `ayuda` | `NOT_STARTED` | — |
| `privacidad` | — | `NOT_STARTED` | — |

### 2.2 Básicos

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `ping` | — | `NOT_STARTED` | — |
| `avatar` | `av` | `NOT_STARTED` | — |
| `banner` | — | `NOT_STARTED` | — |
| `userinfo` | — | `NOT_STARTED` | — |
| `serverinfo` | — | `NOT_STARTED` | — |
| `afk` | `away` | `NOT_STARTED` | Requiere persistencia en PostgreSQL. |
| `botinfo` | — | `NOT_STARTED` | Reemplazar `psutil` síncrono. |

### 2.3 Configuración

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `channel_config` | — | `NOT_STARTED` | Requiere `bot2.channel_configs` y `bot2.command_usage`. |

### 2.4 Diversión

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `dado` | `roll`, `dice`, `tirar` | `NOT_STARTED` | — |
| `8ball` | `bola8`, `magic8` | `NOT_STARTED` | — |
| `moneda` | `coin`, `flip`, `cara_cruz` | `NOT_STARTED` | — |
| `elegir` | `choose`, `pick`, `escoge` | `NOT_STARTED` | — |
| `porcentaje` | `percent`, `porciento` | `NOT_STARTED` | — |
| `ship` | `amor`, `love`, `compatibilidad` | `NOT_STARTED` | Pospuesto; requiere generación de imagen. |
| `tictactoe` | `3enraya`, `ttt` | `NOT_STARTED` | Añadir cooldown. |
| `rps` | `ppt`, `piedrapapeltijera` | `NOT_STARTED` | Añadir cooldown. |
| `adivina` | `guess`, `numero` | `NOT_STARTED` | Añadir cooldown. |
| `ahorcado` | `hangman` | `NOT_STARTED` | Añadir cooldown. |
| `palabra` | `word`, `adivinapalabra` | `NOT_STARTED` | Añadir cooldown. |
| `verdad_reto` | `tor`, `truthordare`, `verdadeto` | `NOT_STARTED` | — |
| `meme` | `mem` | `NOT_STARTED` | Añadir cooldown. |

### 2.5 Interacciones

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `bloquear` | `block` | `NOT_STARTED` | Añadir cooldown. |
| `desbloquear` | `unblock` | `NOT_STARTED` | Añadir cooldown. |
| `bloqueados` | `blocklist`, `lista_bloqueos` | `NOT_STARTED` | Añadir cooldown. |
| `hug` | `abrazo`, `abrazar` | `NOT_STARTED` | — |
| `kiss` | `beso`, `besar` | `NOT_STARTED` | — |
| `pat` | `acariciar` | `NOT_STARTED` | — |
| `slap` | `cachetada` | `NOT_STARTED` | — |
| `poke` | `picar` | `NOT_STARTED` | — |
| `cuddle` | `acurrucar`, `mimar` | `NOT_STARTED` | — |
| `highfive` | `choca`, `five` | `NOT_STARTED` | — |
| `tickle` | `cosquillas` | `NOT_STARTED` | — |
| `bite` | `morder` | `NOT_STARTED` | — |
| `punch` | `golpear`, `puñetazo`, `pegar` | `NOT_STARTED` | — |
| `lick` | `lamer` | `NOT_STARTED` | — |
| `dance` | `bailar` | `NOT_STARTED` | — |
| `handhold` | `coger_mano`, `agarrar_mano` | `NOT_STARTED` | — |
| `wink` | `guiñar` | `NOT_STARTED` | — |
| `smug` | `presumir` | `NOT_STARTED` | — |
| `laugh` | `reir`, `risada` | `NOT_STARTED` | — |
| `smile` | `sonreir`, `sonrisa` | `NOT_STARTED` | — |
| `happy` | `feliz`, `alegre` | `NOT_STARTED` | — |
| `cry` | `llorar`, `triste` | `NOT_STARTED` | — |
| `blush` | `rubor`, `vergüenza` | `NOT_STARTED` | — |
| `wave` | `saludar`, `adios` | `NOT_STARTED` | — |
| `celebrate` | `festejar`, `fiesta` | `NOT_STARTED` | — |
| `thumbsup` | `bien`, `ok`, `aprobado` | `NOT_STARTED` | — |
| `confused` | `confundido`, `dudoso` | `NOT_STARTED` | — |
| `stare` | `mirada`, `observar` | `NOT_STARTED` | — |
| `carino` | `afecto` | `NOT_STARTED` | — |
| `angrystare` | `furiosa`, `enojada` | `NOT_STARTED` | — |

### 2.6 Relaciones / Pareja

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `casamiento` | `marry`, `casarse` | `NOT_STARTED` | — |
| `pareja` | `relacion`, `relationship`, `couple` | `NOT_STARTED` | — |
| `divorcio` | `divorce`, `separar` | `NOT_STARTED` | — |
| `recuperar` | `recover`, `restaurar` | `NOT_STARTED` | — |
| `test_setstreak` | — | `EXCLUDED` | Comando de test; requiere aprobación. |
| `test_setkisses` | — | `EXCLUDED` | Comando de test; requiere aprobación. |
| `test_forceunlock` | — | `EXCLUDED` | Comando de test; requiere aprobación. |
| `test_forcemarry` | — | `EXCLUDED` | Comando de test; requiere aprobación. |
| `test_forcedivorce` | — | `EXCLUDED` | Comando de test; requiere aprobación. |
| `test_resetrecovery` | — | `EXCLUDED` | Comando de test; requiere aprobación. |

### 2.7 Social

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `ig` | `instagram`, `insta` | `NOT_STARTED` | — |
| `perfil` | `profile` | `NOT_STARTED` | Pospuesto; requiere generación de imagen. |
| `frase` | `lovephrase` | `NOT_STARTED` | — |

### 2.8 Moderación

| Comando | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `clear` | `purge`, `borrar`, `limpiar` | `NOT_STARTED` | — |
| `timeout` | `mute`, `silenciar` | `NOT_STARTED` | Aceptar unidades de tiempo. |
| `untimeout` | `unmute`, `desilenciar` | `NOT_STARTED` | — |
| `adwarn` | — | `NOT_STARTED` | Canal configurable por guild; añadir cooldown. |

### 2.9 Staff

| Comando / Grupo | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `staff metrics` | — | `NOT_STARTED` | — |
| `staff leaderboard` | — | `NOT_STARTED` | — |
| `staff pending` | — | `NOT_STARTED` | — |
| `staff reports` | — | `NOT_STARTED` | — |
| `staff report` | — | `EXCLUDED` | No implementado en Bot1. |
| `staff summary` | — | `NOT_STARTED` | — |
| `staff clear_stats` | — | `NOT_STARTED` | — |
| `staff config_roles` | — | `NOT_STARTED` | — |
| `staff config_channel` | — | `NOT_STARTED` | — |
| `staff config_coordinadores` | — | `NOT_STARTED` | — |
| `staff config_logs` | — | `NOT_STARTED` | — |
| `staff config_moderation` | — | `NOT_STARTED` | — |
| `staff config_tickets` | — | `NOT_STARTED` | — |

### 2.10 Spotify

| Comando / Grupo | Alias(es) | Estado | Evidencia / Notas |
|---|---|---|---|
| `spotify` y subcomandos | `s` | `EXCLUDED` | Fuera de alcance inicial según `docs/PROJECT_RELATIONSHIP.md`. |
| `sp` | — | `EXCLUDED` | Atajo a `spotify play`; fuera de alcance. |

## 3. Estado de listeners y jobs

| Listener / Job | Bot1 | RustBot | Estado | Notas |
|---|---|---|---|---|
| `on_ready` | Sí | Pendiente | `NOT_STARTED` | — |
| `on_command_error` | Sí | Pendiente | `NOT_STARTED` | — |
| `on_guild_join` / `on_guild_remove` | Sí | Pendiente | `NOT_STARTED` | — |
| `on_message` (AFK) | Sí | Pendiente | `NOT_STARTED` | Requiere `MESSAGE_CONTENT` si se mantiene prefijo. |
| `on_message` (Dyno tracking) | Sí | Pendiente | `NOT_STARTED` | Requiere `MESSAGE_CONTENT`. |
| `on_message` (reportes con imagen) | Sí | Pendiente | `NOT_STARTED` | Requiere `MESSAGE_CONTENT`. |
| `on_member_join` / `on_member_remove` | Sí | Pendiente | `NOT_STARTED` | Requiere `GUILD_MEMBERS`. Bot2 Python la gestiona realmente. |
| `on_member_ban` | Sí | Pendiente | `NOT_STARTED` | Requiere `GUILD_MEMBERS` o `GUILD_MODERATION`. |
| `kiss_reminder_loop` | Sí | Pendiente | `NOT_STARTED` | Persistir estado. |
| `check_ignored_reminders` | Sí | Pendiente | `NOT_STARTED` | Reemplazar por tabla persistente. |
| `cleanup_old_data` | Sí (placeholder) | Pendiente | `NOT_STARTED` | Implementar retención real. |

## 4. Métricas de resumen

| Categoría | Cantidad |
|---|---|
| Comandos totales documentados | ~90 |
| `NOT_STARTED` | ~75 |
| `EXCLUDED` | ~15 |
| `PARITY_CONFIRMED` | 0 |
| `REDESIGNED` | 0 |

## 5. Referencias

- `docs/migration/COMMAND_INVENTORY.md`
- `docs/migration/COMMAND_REDESIGN.md`
- `docs/migration/COMMAND_MIGRATION_PLAN.md`
- `docs/architecture/COMMAND_ARCHITECTURE.md`
- `docs/architecture/DISCORD_COMPLIANCE.md`
- `docs/PROJECT_RELATIONSHIP.md`
