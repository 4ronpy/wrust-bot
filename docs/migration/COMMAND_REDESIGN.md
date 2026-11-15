# Rediseño de comandos para RustBot

**Fase:** 7.1 — Propuesta de rediseño funcional.  
**Fecha:** 2026-11-08  
**Base:** `docs/migration/COMMAND_INVENTORY.md`, `docs/database/DATA_ISOLATION_AUDIT.md`, `docs/architecture/INTENTS_AUDIT.md`.  
**Principio rector:** no se traduce Bot1 literalmente a Rust; se rediseña para cumplimiento, mantenibilidad y paridad del comportamiento confirmado.

## 1. Principios de rediseño

1. **Un comando, una implementación.** Tanto el prefijo `w.` como el slash `/` deben delegar en la misma función de negocio. No se duplica lógica por modalidad.
2. **Dominios explícitos.** Cada sistema (pareja, interacciones, staff, etc.) se modela como un dominio con servicios, repositorios y modelos propios.
3. **Configuración por guild.** Se eliminan IDs de canal, owner IDs y roles hardcodeados. Toda configuración sensible se externaliza a variables de entorno o tablas de configuración por servidor.
4. **Cooldowns y límites coherentes.** Todo comando público tiene cooldown o límite de uso. Los límites actuales se mantienen salvo que falten, en cuyo caso se proponen.
5. **Estado persistente.** Todo estado que afecta la experiencia del usuario (AFK, recordatorios, rachas) se persiste en PostgreSQL, no en memoria.
6. **Seguridad por defecto.** Tokens cifrados en reposo, validación de URLs, saneamiento de entrada, validación de jerarquía, permisos de Discord.
7. **Comandos ocultos/test restringidos.** Los comandos administrativos usan verificación robusta de propietario y no se exponen en ayuda.
8. **No migrar código muerto.** Se excluyen comandos no implementados (`staff report`), sistemas no cargados (`modlog`, `tickets` de Bot2, sugerencias) y funcionalidades de Cheese Studio.

## 2. Sistema híbrido prefijo / slash

### 2.1 Modelo de Poise

Poise permite declarar una función como `slash_command`, `prefix_command` o ambas (`command`). La implementación de RustBot sigue estas reglas:

- **Comandos nuevos**: se registran como dual (`command`) siempre que sea posible.
- **Comandos con argumentos complejos**: se favorece slash, manteniendo prefijo solo cuando la paridad lo exija.
- **Comandos de configuración administrativa**: slash-first; el prefijo se mantiene para compatibilidad con scripts/administradores.
- **Aliases de prefijo**: se registran explícitamente en el comando padre.
- **Subcomandos**: se definen desde el grupo padre (`spotify`, `staff`).

### 2.2 Comportamiento compartido

| Aspecto | Prefijo `w.` | Slash `/` |
|---|---|---|
| Parseo de args | Split por espacio + comillas | Esquema declarativo de Poise |
| Resolución de reply | Sí, compatible | N/A (usa mention explícita) |
| Cooldown | Mismo bucket | Mismo bucket |
| Permisos | Mismo check | Mismo check |
| Respuestas | Embed + componentes | Embed + componentes, puede ser ephemeral |

### 2.3 Migración de aliases

Los aliases se conservan salvo que generen colisiones con slash. Por ejemplo:

- `w.av` → alias de `avatar`.
- `w.s` → grupo `spotify`.
- `w.sp` → alias de `spotify play`.

## 3. Decisiones por dominio

### 3.1 Básicos

| Comando | Decisión de rediseño |
|---|---|
| `ping` | Mantener. Usar latencia del Gateway de Serenity. |
| `avatar` | Mantener. Simplificar lógica de reply en un helper compartido. Toggle servidor/global. |
| `banner` | Mantener. `fetch_user` + `fetch_member`. Toggle servidor/global. |
| `userinfo` | Mantener. Mostrar información de miembro del servidor. |
| `serverinfo` | Mantener. Requiere guild. |
| `afk` | **Mover estado a PostgreSQL.** El estado AFK no puede quedar en memoria por instancia. Se persiste con TTL o se limpia al enviar mensaje. |
| `botinfo` | Mantener. Reemplazar `psutil` por lectura no bloqueante de `/proc/self/statm` u otro mecanismo async-friendly. |

**Cambio clave:** `afk` pasa de `HashMap` en memoria a tabla `bot2.afk_status` (o similar) con expiración opcional.

### 3.2 Ayuda

| Comando | Decisión de rediseño |
|---|---|
| `help` | Reimplementar como select menu dinámico que lee el inventario real de comandos registrados, no conteos hardcodeados. |
| `privacidad` | Mantener. Enlace desde variable de entorno. |

**Cambio clave:** la ayuda no hardcodea categorías ni conteos. Se genera a partir de los metadatos de Poise.

### 3.3 Configuración por canal

| Comando | Decisión de rediseño |
|---|---|
| `channel_config` | Mantener. Reemplazar JSON en `TEXT` por columnas tipadas (`JSONB` o columnas normales). Límites como filas separadas. |

**Cambios clave:**
- Esquema normalizado: `bot2.channel_configs`, `bot2.command_usage`.
- `command_usage` tiene política de retención (TTL 30 días por defecto).
- Límites por tipo se evalúan en un middleware/check compartido.

### 3.4 Diversión

| Comando | Decisión de rediseño |
|---|---|
| `dado` | Mantener. Validar rango. |
| `8ball` | Mantener. Filtrar menciones y enlaces. |
| `moneda` | Mantener. |
| `elegir` | Mantener. Simplificar parseo de opciones. |
| `porcentaje` | Mantener. Filtrar menciones y enlaces. |
| `ship` | **Opcional / pospuesto.** Generación de imagen requiere crate `image`. Se mantiene paridad solo si se confirma uso real. |
| `tictactoe` | Mantener. **Añadir cooldown.** Estado de juego en memoria (por canal) aceptable con timeout. |
| `rps` | Mantener. **Añadir cooldown.** |
| `adivina` | Mantener. **Añadir cooldown.** |
| `ahorcado` | Mantener. Requiere permiso `MANAGE_MESSAGES`. **Añadir cooldown.** |
| `palabra` | Mantener. Requiere permiso `MANAGE_MESSAGES`. **Añadir cooldown.** |
| `verdad_reto` | Mantener. Preguntas/retos en asset o base de datos. |
| `meme` | Mantener. **Añadir cooldown.** URLs en asset configurable. |

**Cambio clave:** todos los juegos sin cooldown reciben uno coherente con su frecuencia de uso.

### 3.5 Interacciones sociales

| Comando | Decisión de rediseño |
|---|---|
| `bloquear` / `desbloquear` / `bloqueados` | **Añadir cooldowns.** Consolidar en dominio `relationships`. |
| `hug` | Mantener. Contador en `shared.hug_stats`. View con consentimiento y timeout finito. |
| `kiss` | Mantener. Rachas en `shared.kiss_stats`. Actualiza `shared.marriage_state`. View con timeout finito. |
| Resto de interacciones (`pat`, `slap`, `poke`, etc.) | Mantener. Unificar obtención de GIF en servicio compartido. |

**Cambios clave:**
- Todas las views interactivas tienen timeout finito (no `timeout=None`).
- Servicio único de GIFs con fallback ordenado (OtakuGIFs → Nekos.best → Waifu.pics → Tenor).
- `check_user_interaction_block` corrige lógica invertida.
- Cooldowns consistentes: interacciones con target obligatorio 10-15s; opcionales 10s.

### 3.6 Pareja / Relaciones

| Comando | Decisión de rediseño |
|---|---|
| `casamiento` | Mantener. Requiere desbloqueo por racha 15 días. |
| `pareja` | Mantener. Consolidar resumen de pareja. |
| `divorcio` | Mantener. |
| `recuperar` | Mantener. Límite 3 usos mensuales. |
| `test_*` | **No migrar** sin aprobación explícita. Si se necesitan, se implementan como comandos de administrador con verificación robusta. |

**Cambio clave:** unificar toda la lógica de pareja (`get_couple_profile`, `pair_key`, racha, desbloqueo) en un único servicio del dominio `relationships`. `interacciones.py` y `social.py` delegan en él.

### 3.7 Social (perfil de pareja)

| Comando | Decisión de rediseño |
|---|---|
| `ig` | Mantener. Sigue siendo generador de URL; no consulta API. |
| `perfil` | **Pospuesto.** Generación de imagen PIL. Se implementa solo si se confirma uso. |
| `frase` | Mantener. Límite 200 chars. |

### 3.8 Moderación

| Comando | Decisión de rediseño |
|---|---|
| `clear` | Mantener. Diferenciar comportamiento prefijo/slash para conteo de mensajes borrados. |
| `timeout` | Mantener. Eliminar validación duplicada. Usar duración con unidad (`1h`, `30m`) además de minutos. |
| `untimeout` | Mantener. |
| `adwarn` | **Rediseñar.** El canal de logs debe ser configurable por guild. Añadir cooldown. Considerar integración con sistema de casos futuro. |

**Cambios clave:**
- Canales y roles hardcodeados se externalizan a `bot2.guild_config`.
- `timeout` acepta duración con unidades legibles.
- `adwarn` requiere rol de staff configurable, no solo `moderate_members`.

### 3.9 Staff

| Comando / Grupo | Decisión de rediseño |
|---|---|
| `staff metrics` | Mantener. |
| `staff leaderboard` | Mantener. Reemplazar f-strings de columna por un builder seguro. |
| `staff pending` | Mantener. |
| `staff reports` | Mantener. Renombrar a `staff history` si se introduce `report` como acción. |
| `staff report` | **No migrar tal cual** porque no está implementado. Se diseña de cero si se requiere. |
| `staff summary` | Mantener. |
| `staff clear_stats` | Mantener. Confirmación con botón. |
| `staff config_*` | Consolidar en subcomandos de `staff config`. |

**Cambios clave:**
- Configuración por guild (`bot2.staff_config`) en lugar de global.
- Nombres de columnas validados contra whitelist; nunca interpolados directamente.
- `cleanup_old_data` se implementa realmente con retención configurable.
- El tracking de Dyno se mantiene como adapter/integración, no como lógica de negocio central.

### 3.10 Spotify

| Decisión | Justificación |
|---|---|
| **Fuera de alcance inicial** | Según `docs/PROJECT_RELATIONSHIP.md`, Spotify es exclusivo de WestBot salvo decisión explícita. |
| Si se aprueba más adelante | Se diseña como módulo separado con OAuth state seguro, tokens cifrados, servidor Axum para callback, y rate limiting. |

**En esta fase no se rediseña Spotify.** Se documenta la exclusividad y se reserva el módulo.

## 4. Cambios estructurales transversales

### 4.1 Unificación de helpers

- **Resolución de reply/mention:** un solo helper en `src/discord/helpers.rs`.
- **Embeds:** fábrica de embeds con colores y emojis desde configuración.
- **Cooldowns:** middleware de Poise con configuración por comando.
- **Permisos:** checks reutilizables (`is_staff`, `is_admin`, `has_hierarchy`).

### 4.2 Middleware de canal

Los comandos de diversión e interacciones pasan por un check común que:
1. Consulta `bot2.channel_configs`.
2. Verifica si el comando está deshabilitado.
3. Verifica límites de uso.
4. Registra uso en `bot2.command_usage`.

### 4.3 Manejo de errores

- Errores de dominio mapeados a respuestas de usuario.
- Errores de Discord (permisos, jerarquía) traducidos a embeds locales.
- Logs con tracing; nunca se exponen secretos ni stack traces al usuario.

### 4.4 Jobs supervisados

- `kiss_reminder_loop` pasa a ser un job supervisado con estado persistente (`bot2.kiss_reminder_state`).
- `check_ignored_reminders` se reemplaza por tabla de recordatorios pendientes con timestamps.
- `cleanup_old_data` implementa retención real.

## 5. Persistencia

### 5.1 Schema `shared` (compartido con Bot1 Python)

- `shared.marriage_state`
- `shared.marriage_recoveries`
- `shared.kiss_stats`
- `shared.kiss_recoveries`
- `shared.hug_stats`
- `shared.interaction_blocks`

Las operaciones sobre estas tablas deben ser transaccionales y mantener la misma semántica de negocio que Bot1 Python.

### 5.2 Schema `bot2` (exclusivo de RustBot)

Tablas nuevas o reemplazos:

| Tabla | Dominio | Propósito |
|---|---|---|
| `bot2.afk_status` | Básicos | Persistir estado AFK. |
| `bot2.channel_configs` | Configuración | Reemplazar JSON por esquema normalizado. |
| `bot2.command_usage` | Configuración | Auditoría de uso con TTL. |
| `bot2.guild_config` | Configuración | Canales, roles, owner IDs por guild. |
| `bot2.staff_config` | Staff | Configuración por guild (roles, canales, tickets). |
| `bot2.staff_metrics` | Staff | Métricas diarias. |
| `bot2.dyno_commands` | Staff | Tracking de comandos Dyno. |
| `bot2.tickets` | Staff | Tracking de tickets. |
| `bot2.staff_reports` | Staff | Reportes completados. |
| `bot2.report_logs` | Staff | Logs de acciones. |
| `bot2.ticket_activity_logs` | Staff | Logs de actividad. |
| `bot2.reminders` | Jobs | Recordatorios pendientes persistentes. |
| `bot2.kiss_reminder_state` | Jobs | Control de envío de recordatorios de beso. |

**Nota:** si WestBot Python sigue activo, RustBot no debe escribir en `bot1.*`. Las tablas exclusivas de RustBot se crean en `bot2`.

## 6. APIs externas e integraciones

| Integración | Uso | Decisión |
|---|---|---|
| OtakuGIFs | GIFs de interacciones | Mantener con fallback. |
| Nekos.best | GIFs de interacciones | Mantener con fallback. |
| Waifu.pics | GIFs de interacciones | Mantener con fallback. |
| Tenor | Fallback de GIFs | Requerir `TENOR_API_KEY` desde env; eliminar fallback hardcodeado. |
| Discord CDN | Avatares, banners, memes | Usar URLs oficiales. |
| Spotify | Control musical | Fuera de alcance inicial. |

## 7. Exclusiones deliberadas

| Funcionalidad | Motivo |
|---|---|
| Comandos `test_*` de `casamiento.py` | No son parte del comportamiento confirmado; requieren aprobación. |
| `staff report` | No está implementado en Bot1. |
| Sistema de tickets/sugerencias de Bot2 | Cheese Studio, fuera de alcance. |
| `modlog_store`, `preban_system`, `suggestion_store`, `ticket_store` | Código muerto no cargado por Bot1. |
| `ship` y `perfil` (generación de imagen) | Pospuesto hasta validar necesidad y crate `image`. |
| Spotify | Exclusivo de WestBot según `PROJECT_RELATIONSHIP.md`. |

## 8. Matriz de decisiones resumida

| Dominio | Comandos | Cambio principal | Prioridad |
|---|---|---|---|
| Básicos | 7 | AFK persistente | Alta |
| Ayuda | 2 | Ayuda dinámica | Media |
| Configuración | 1 | Esquema normalizado | Alta |
| Diversión | 13 | Cooldowns, helper compartido | Media |
| Interacciones | 30 | Servicio de GIFs unificado | Alta |
| Relaciones | 4 | Dominio unificado | Alta |
| Social | 3 | `perfil` pospuesto | Media |
| Moderación | 4 | Config por guild, sin duplicación | Alta |
| Staff | ~10 | Config por guild, SQL seguro | Media |
| Spotify | ~15 | **Fuera de alcance** | — |

## 9. Referencias

- `docs/migration/COMMAND_INVENTORY.md`
- `docs/database/DATA_ISOLATION_AUDIT.md`
- `docs/database/SQLX_MIGRATION_DESIGN.md`
- `docs/architecture/INTENTS_AUDIT.md`
- `docs/PROJECT_RELATIONSHIP.md`
