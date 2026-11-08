# Auditoría de intents de RustBot

Consulta oficial realizada el **2026-11-08**. Fuentes:

- [Gateway](https://docs.discord.com/developers/events/gateway)
- [You Might Not Need a Privileged Intent](https://docs.discord.com/developers/gateway/you-might-not-need-a-privileged-intent)
- [Getting Started with Privileged Intent Review](https://docs.discord.com/developers/gateway/getting-started-with-privileged-intent-review)
- [Slash Commands](https://docs.discord.com/developers/docs/interactions/slash-commands)
- [Changes to Privileged Intent Access](https://support-dev.discord.com/hc/en-us/articles/40281523410967-Changes-to-Privileged-Intent-Access-for-Discord-Apps)

RustBot no hereda automáticamente los intents de WestBot. Cada intent se solicita solo si un módulo concreto lo requiere.

## Matriz

| Intent | Tipo | Eventos/datos | Dependencias RustBot | Alternativa oficial | Eliminarlo | Recomendación |
|---|---|---|---|---|---|---|---|
| `GUILDS` | Estándar | Guild/channel/role/thread events | setup, server info, permisos, canales y slash context | REST puntual no sustituye Gateway base | comandos y cache de guild se degradan | **Solicitar** |
| `GUILD_MESSAGES` | Estándar | Message create/update/delete en guild | solo si se implementa prefijo o listener de mensajes | Slash/components para invocación explícita | listeners no reciben eventos | **No solicitar inicialmente** |
| `DIRECT_MESSAGES` | Estándar | Mensajes DM | solo si se implementan flujos DM | Interactions/HTTP callback | no se reciben mensajes DM | **No solicitar inicialmente** |
| `GUILD_MESSAGE_REACTIONS` | Estándar | add/remove reactions | solo si existe listener confirmado | Buttons/selects | ninguna pérdida verificada | **No solicitar inicialmente** |
| `GUILD_MEMBERS` | Privilegiado | `GUILD_MEMBER_ADD/UPDATE/REMOVE`, listas | solo si se implementa bienvenida/despedida | Get Guild Member, Search Guild Members; no sustituyen join/leave realtime | se pierden eventos member | **No solicitar inicialmente** |
| `MESSAGE_CONTENT` | Privilegiado | campos `content`, embeds, attachments, components, poll | solo si se implementa prefijo o listener de contenido | Slash, context menu, components/modals | campos vacíos | **No solicitar inicialmente** |
| `GUILD_PRESENCES` | Privilegiado | PresenceUpdate | ninguna | user/profile y approximate counts | ninguna pérdida verificada | **No solicitar** |
| `GUILD_MODERATION` | Estándar | `GUILD_BAN_ADD/REMOVE`, audit log create | solo si se implementan logs de ban | REST puede consultar/actuar, pero no reemplaza evento realtime | logs automáticos pierden tiempo real | **No solicitar inicialmente** |

## GUILD_MEMBERS y GUILD_MODERATION

Son distintos. `GUILD_MEMBERS` controla miembros y joins/leaves/updates. `GUILD_MODERATION` es el intent estándar actual para `GUILD_BAN_ADD` y `GUILD_BAN_REMOVE`. Un permiso `BAN_MEMBERS` permite ejecutar una acción, pero no concede el evento Gateway; un intent tampoco concede permiso de acción.

## Acceso, revisión y errores

1. En Developer Portal → aplicación → Bot → Privileged Gateway Intents, activar solo los intents aprobados.
2. En el Identify del Gateway, solicitar los mismos bits en código.
3. Aplicaciones con menos de 10.000 usuarios accesibles pueden activar el toggle; al alcanzar 10.000 usuarios únicos con acceso, Discord exige revisión. Ya no se usa el umbral antiguo de 100 servidores.
4. Hay 90 días desde la notificación para solicitar acceso; durante revisión la app continúa funcionando. El acceso concedido por revisión requiere reaplicación anual.
5. Portal y código deben coincidir: discrepancia o intento sin autorización produce cierre `4014`; intents inválidos producen `4013`.
6. Tras cambios, reiniciar el Gateway, revisar logs, probar las funciones afectadas y validar con una segunda cuenta.

## Decisión

RustBot inicia con el mínimo de intents (`GUILDS`). Cada intent adicional requiere justificación de módulo y aprobación explícita. No se asume paridad con WestBot en intents.
