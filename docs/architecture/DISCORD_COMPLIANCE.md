# Cumplimiento de Discord — RustBot

**Fase:** 7.1 — Análisis de compliance para comandos y eventos.  
**Fecha:** 2026-11-08  
**Base:** `docs/architecture/INTENTS_AUDIT.md`, `docs/migration/COMMAND_INVENTORY.md`, `docs/migration/COMMAND_REDESIGN.md`.  
**Fuentes consultadas:** documentación oficial de Discord Gateway, Privileged Intents, Developer Policy y Terms of Service (vigente 2026-11-08).

## 1. Resumen ejecutivo

RustBot debe cumplir con:

1. **Gateway Intents:** solicitar solo los bits justificados por funcionalidades reales.
2. **Permisos de servidor:** distinguir entre Gateway Intents (qué eventos recibe el bot) y permisos de servidor (qué acciones puede ejecutar).
3. **Rate limits:** respetar límites de Discord y proveedores externos.
4. **Developer Policy y TOS:** no abusar de APIs, no automatizar acciones prohibidas, no almacenar datos innecesarios.
5. **Privacidad:** política publicada, datos mínimos, mecanismo de eliminación.

## 2. Gateway Intents

### 2.1 Decisión base

RustBot inicia con el mínimo necesario. Cada intent adicional requiere justificación de módulo y aprobación explícita. No se asume paridad con WestBot.

### 2.2 Matriz de intents para la migración inicial

| Intent | Estado inicial | Justificación | Si se elimina |
|---|---|---|---|
| `GUILDS` | **Solicitar** | Registro de slash commands, cache de guilds/canales/roles, info de servidor. | Los comandos slash no se registran; `serverinfo` falla. |
| `GUILD_MESSAGES` | **No solicitar inicialmente** | Solo necesario si se implementan listeners de mensajes. | Listeners no reciben eventos. |
| `MESSAGE_CONTENT` | **No solicitar inicialmente** | Solo necesario para prefijo y parsing de contenido. | Prefijo `w.` no funciona; AFK por mención puede mantenerse con mentions. |
| `GUILD_MEMBERS` | **No solicitar inicialmente** | Solo necesario para bienvenida/despedida y ban logs en tiempo real. | Se pierden eventos de miembros. |
| `GUILD_MODERATION` | **No solicitar inicialmente** | Solo necesario para logs de ban automáticos. | Se pierde evento `GUILD_BAN_ADD`. |
| `DIRECT_MESSAGES` | **No solicitar inicialmente** | No hay flujos DM confirmados. | No se reciben mensajes DM. |
| `GUILD_MESSAGE_REACTIONS` | **No solicitar** | No se usa. | Ninguna pérdida. |
| `GUILD_PRESENCES` | **No solicitar** | No se usa. | Ninguna pérdida. |

### 2.3 Escenarios que justifican intents adicionales

| Funcionalidad migrada | Intents necesarios | Aprobación requerida |
|---|---|---|
| Prefijo `w.` + AFK + parsing de mensajes | `GUILD_MESSAGES` + `MESSAGE_CONTENT` | Sí |
| Bienvenida/despedida en tiempo real | `GUILD_MEMBERS` | Sí |
| Logs de baneo en tiempo real | `GUILD_MEMBERS` o `GUILD_MODERATION` según API | Sí |
| Comandos por DM | `DIRECT_MESSAGES` | Sí |

### 2.4 Distinción `GUILD_MEMBERS` vs `GUILD_MODERATION`

- `GUILD_MEMBERS` (privilegiado): entrega `GUILD_MEMBER_ADD`, `GUILD_MEMBER_UPDATE`, `GUILD_MEMBER_REMOVE` y listas de miembros.
- `GUILD_MODERATION` (estándar): entrega `GUILD_BAN_ADD`, `GUILD_BAN_REMOVE` y eventos de audit log.
- Un permiso como `BAN_MEMBERS` permite ejecutar la acción, pero no concede el evento Gateway. Un intent no concede permiso de acción.

Para logs de baneo, `GUILD_MODERATION` es suficiente si solo se necesita el evento de ban. Si se necesita detectar joins/leaves, se requiere `GUILD_MEMBERS`.

## 3. Permisos de servidor

### 3.1 Permisos requeridos por comando

| Comando / Grupo | Permiso de servidor del bot | Permiso del usuario |
|---|---|---|
| `ping`, `avatar`, `userinfo`, `serverinfo`, `botinfo` | `SEND_MESSAGES`, `EMBED_LINKS` | — |
| `afk` | `SEND_MESSAGES`, `EMBED_LINKS`, `READ_MESSAGE_HISTORY` | — |
| `help`, `privacidad` | `SEND_MESSAGES`, `EMBED_LINKS` | — |
| `channel_config` | `SEND_MESSAGES`, `EMBED_LINKS` | `MANAGE_CHANNELS` |
| `clear` | `MANAGE_MESSAGES` | `MANAGE_MESSAGES` |
| `timeout` | `MODERATE_MEMBERS` | `MODERATE_MEMBERS` |
| `untimeout` | `MODERATE_MEMBERS` | `MODERATE_MEMBERS` |
| `adwarn` | `SEND_MESSAGES`, `MENTION_EVERYONE` (solo mención individual) | Rol de staff configurable |
| Interacciones (`hug`, `kiss`, etc.) | `SEND_MESSAGES`, `EMBED_LINKS` | — |
| `casamiento`, `pareja`, `divorcio`, `recuperar` | `SEND_MESSAGES`, `EMBED_LINKS` | — |
| `staff metrics`, `pending`, `reports` | `SEND_MESSAGES`, `EMBED_LINKS` | Rol de staff |
| `staff leaderboard`, `summary`, `clear_stats` | `SEND_MESSAGES`, `EMBED_LINKS` | `MANAGE_GUILD` / admin |
| `staff config_*` | `SEND_MESSAGES`, `EMBED_LINKS` | `ADMINISTRATOR` |

### 3.2 Jerarquía de roles

Los comandos de moderación deben verificar:

1. El usuario objetivo no es el dueño del servidor.
2. El autor tiene rol superior al objetivo (o es dueño).
3. El bot tiene rol superior al objetivo.
4. El autor no intenta actuar sobre sí mismo.

## 4. Rate limits

### 4.1 Discord REST

- Cooldowns de comandos mitigan llamadas a Discord.
- `ctx.defer()` para operaciones lentas.
- Uso de cache de Serenity para evitar `fetch_user`/`fetch_member` innecesarios.
- Batch de operaciones de moderación cuando sea posible.

### 4.2 APIs externas

| API | Estrategia |
|---|---|
| Tenor | Límite de requests, caché, fallback ordenado. |
| OtakuGIFs / Nekos.best / Waifu.pics | Timeout y reintentos, fallback. |
| Spotify | Semáforo de concurrencia, caché TTL, rate limit headers. |

### 4.3 Cooldowns de aplicación

- Todo comando público tiene cooldown configurable.
- Límites por canal (`bot2.channel_configs`) como defensa adicional.
- Bucket por usuario por defecto; bucket por guild para comandos administrativos.

## 5. Developer Policy y Terms of Service

### 5.1 Uso aceptable

- No automatizar acciones de moderación masiva sin intervención humana.
- No evadir rate limits ni restricciones de Discord.
- No usar el bot para spam, harassment o contenido NSFW no marcado.
- No registrar contenido de mensajes más allá de lo necesario.

### 5.2 Datos de usuario

- Solo almacenar IDs numéricos, contadores, configuración y estados de funciones habilitadas.
- No almacenar contenido de mensajes salvo para funciones explícitas (reportes con imágenes, si se migra).
- No compartir datos con terceros.
- Proporcionar comando/página de eliminación de datos.

### 5.3 Automatización

- `timeout`, `clear`, `adwarn` requieren intervención humana explícita.
- Jobs automáticos se limitan a recordatorios y limpieza; no ejecutan acciones de moderación.

## 6. Privacidad

### 6.1 Política de privacidad

- URL configurable desde `PRIVACY_POLICY_URL`.
- Comando `/privacidad` accesible para todos los usuarios.
- Incluir: datos recopilados, finalidad, retención, eliminación, contacto.

### 6.2 Datos mínimos

| Funcionalidad | Datos almacenados |
|---|---|
| AFK | `user_id`, `guild_id`, `reason`, `since`, `message_id` (con TTL). |
| Interacciones | `pair_key`, contadores, fechas. |
| Casamiento | `pair_key`, estado, fecha. |
| Configuración por canal | `channel_id`, límites, comandos deshabilitados. |
| Staff | `user_id`, métricas diarias, IDs de comandos. |
| Spotify (si aplica) | `user_id`, tokens cifrados, scopes, expiración. |

### 6.3 Eliminación de datos

- Comando de administrador para borrar datos de un usuario o guild.
- Procedimiento manual para solicitudes de eliminación.
- TTL automático para `command_usage` y logs antiguos.

## 7. Mensajes y contenido

### 7.1 Sanitización

- Razones de moderación: límite de longitud, sin `@everyone`/`@here`, sin enlaces.
- Frases de amor: límite de longitud.
- Preguntas de `8ball`: filtrado de menciones y enlaces.
- Opciones de `elegir`: límite por opción.

### 7.2 Embeds

- No incluir secretos, tokens ni datos privados en embeds.
- URLs de imágenes validadas antes de usar.
- Footer informativo sin información sensible.

## 8. Plan de revisión

### 8.1 Antes del primer despliegue

1. Revisar intents solicitados en Developer Portal y en código.
2. Verificar que coincidan exactamente.
3. Revisar permisos del enlace de invitación.
4. Publicar política de privacidad.
5. Auditar comandos administrativos.

### 8.2 Al añadir un nuevo intent

1. Documentar justificación.
2. Actualizar Developer Portal.
3. Actualizar `discord::intents.rs`.
4. Probar en servidor de desarrollo.
5. Si se superan 10.000 usuarios accesibles, preparar solicitud de revisión.

### 8.3 Periódico

1. Revisar logs de rate limits.
2. Auditar datos almacenados.
3. Verificar cumplimiento de política de privacidad.
4. Actualizar documentación si cambian requisitos de Discord.

## 9. Riesgos de compliance

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Solicitar intent no justificado | Rechazo de revisión o cierre `4014` | Solo intents aprobados. |
| Discrepancia entre Portal y código | Cierre `4014` o `4013` | Checklist de sincronización. |
| Exceso de datos personales | Violación de TOS/Developer Policy | Inventario de datos, TTL. |
| Cooldown insuficiente | Rate limit, abuso | Cooldowns en todos los comandos públicos. |
| Comandos administrativos sin checks | Abuso, acciones destructivas | Checks de permisos y jerarquía. |

## 10. Referencias

- `docs/architecture/INTENTS_AUDIT.md`
- `docs/migration/COMMAND_INVENTORY.md`
- `docs/migration/COMMAND_REDESIGN.md`
- Documentación oficial de Discord Gateway y Privileged Intents.
- Discord Developer Policy y Terms of Service.
