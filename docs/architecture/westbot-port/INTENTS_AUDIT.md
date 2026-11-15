# Auditoría de intents de WestBot

Consulta oficial realizada/revalidada el **2026-11-14**. Fuentes:

- [Gateway Events](https://docs.discord.com/developers/events/gateway-events)
- [You Might Not Need a Privileged Intent](https://docs.discord.com/developers/gateway/you-might-not-need-a-privileged-intent)
- [Getting Started with Privileged Intent Review](https://docs.discord.com/developers/gateway/getting-started-with-privileged-intent-review)
- [Slash Commands](https://docs.discord.com/developers/docs/interactions/slash-commands)
- [Changes to Privileged Intent Access](https://support-dev.discord.com/hc/en-us/articles/40281523410967-Changes-to-Privileged-Intent-Access-for-Discord-Apps)

## Matriz

| Intent | Tipo | Eventos/datos | Dependencias WestBot | Alternativa oficial | Eliminarlo | Recomendación |
|---|---|---|---|---|---|---|
| `GUILDS` | Estándar | Guild/channel/role/thread events | setup, server info, permisos, canales y slash context | REST puntual no sustituye Gateway base | comandos y cache de guild se degradan | **Solicitar** |
| `GUILD_MESSAGES` | Estándar | Message create/update/delete en guild | `w.` prefix, AFK, staff, Dyno, recordatorios | Slash/components para invocación explícita | listeners y prefijo no reciben eventos | **Solicitar** mientras exista prefix/listeners |
| `DIRECT_MESSAGES` | Estándar | Mensajes DM | Compatibilidad potencial de comandos/Spotify y flujos DM | Interactions/HTTP callback para flujos concretos | no se reciben mensajes DM | **Solicitar** si se conserva DM; confirmar alcance |
| `GUILD_MESSAGE_REACTIONS` | Estándar | add/remove reactions | No se encontró listener de reacción confirmado; botones no lo requieren | Buttons/selects | ninguna pérdida verificada | **No solicitar inicialmente** |
| `GUILD_MEMBERS` | Privilegiado | `GUILD_MEMBER_ADD/UPDATE/REMOVE`, listas | `cogs/eventos.py:on_member_join` y `on_member_remove` envían bienvenida/despedida | Get Guild Member, Search Guild Members, interaction member; no sustituyen join/leave realtime | se pierde bienvenida/despedida automática y eventos member | **Solicitar** si esa función es requisito; si se elimina, quitarlo |
| `MESSAGE_CONTENT` | Privilegiado | campos `content`, embeds, attachments, components, poll | `w.` general, menciones/argumentos prefix, AFK `on_message`, staff/Dyno y reportes/attachments | Slash, context menu de mensaje, components/modals; mención/DM/bot messages son excepciones oficiales | prefix general y lectura de staff/Dyno dejan de funcionar; campos vacíos | **Solicitar temporalmente** por paridad, con minimización y plan slash |
| `GUILD_PRESENCES` | Privilegiado | PresenceUpdate | Ninguna lectura de presencia de terceros | user/profile y approximate counts para otros casos | ninguna pérdida verificada | **No solicitar** |
| `GUILD_MODERATION` | Estándar | `GUILD_BAN_ADD/REMOVE`, audit log create | `cogs/moderacion.py:on_member_ban` | REST puede consultar/actuar, pero no reemplaza evento realtime | logs automáticos de baneo pierden tiempo real | **Solicitar** |

## MESSAGE_CONTENT por función

- **Prefijo `w.`:** dependencia directa para mensajes normales de guild; mención únicamente no cubre el contrato de prefijo.
- **Menciones:** Discord entrega contenido de mensajes que mencionan la app como excepción, pero no debe confundirse con acceso general.
- **AFK:** `cogs/basicos.py` tiene listener `on_message`; si inspecciona contenido/respuestas, requiere contenido salvo que se rediseñe a interacción.
- **Dyno/staff:** `cogs/staff.py:on_message` y `cogs/eventos.py:on_message` inspeccionan contenido/attachments para tracking y reportes; no hay sustituto automático equivalente salvo comandos/eventos explícitos.
- **Alternativa:** migrar invocaciones a Slash; usar Message Context Command para actuar sobre un mensaje concreto; usar modal para texto aportado voluntariamente. Esto reduce intent pero no conserva el listener general de Dyno ni el prefijo.

## GUILD_MEMBERS y GUILD_MODERATION

Son distintos. `GUILD_MEMBERS` controla miembros y joins/leaves/updates. `GUILD_MODERATION` es el intent estándar actual para `GUILD_BAN_ADD` y `GUILD_BAN_REMOVE`. Un permiso `BAN_MEMBERS` permite ejecutar una acción, pero no concede el evento Gateway; un intent tampoco concede permiso de acción.

## Acceso, revisión y errores

1. En Developer Portal → aplicación → Bot → Privileged Gateway Intents, activar solo Members/Message Content que se necesiten.
2. En el Identify del Gateway, solicitar los mismos bits en código.
3. Aplicaciones con menos de 10.000 usuarios accesibles pueden activar el toggle; al alcanzar 10.000 usuarios únicos con acceso, Discord exige revisión. Ya no se usa el umbral antiguo de 100 servidores.
4. Hay 90 días desde la notificación para solicitar acceso; durante revisión la app continúa funcionando. El acceso concedido por revisión requiere reaplicación anual.
5. Portal y código deben coincidir: discrepancia o intento sin autorización produce cierre `4014`; intents inválidos producen `4013`.
6. Tras cambios, reiniciar el Gateway, revisar logs, probar las funciones afectadas y validar con una segunda cuenta.

## Decisión

Se elige la alternativa **B** para la primera versión de paridad: Slash + `w.` + `MESSAGE_CONTENT`, y `GUILD_MEMBERS` para bienvenida/despedida. Se excluye `GUILD_PRESENCES`; se excluyen reacciones hasta evidencia de listener. En una futura versión A, el prefijo y tracking general pueden deprecarse mediante Slash/context menus/modals, permitiendo retirar `MESSAGE_CONTENT`; eso sería una pérdida de comportamiento y no se hará implícitamente.

## Corrección de código/comentarios

`config/bot1_config.py` habilita `members=True`, y `cogs/eventos.py` tiene listeners cargados que publican bienvenida/despedida. El comentario en `bot1_config.py` que indica que esos listeners no están en uso contradice el código ejecutable y no debe usarse como criterio para retirar `GUILD_MEMBERS`.

La configuración Python habilita `reactions=True`, pero no se encontró listener de reacciones en `cogs/`; por tanto, esta habilitación no se traslada a Rust sin evidencia funcional.

`DIRECT_MESSAGES` solo se conserva si se confirma que el prefijo `w.` en DMs forma parte del contrato. OAuth Spotify usa callback HTTP, y comandos que asumen `ctx.guild` no tienen garantía de funcionar en DM. Definir contextos Slash individualmente a partir de la firma/uso real.
