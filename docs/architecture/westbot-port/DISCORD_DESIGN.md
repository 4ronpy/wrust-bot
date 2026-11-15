# Diseño Discord de WestBot

## Cliente e intents solicitados

Un `serenity::Client` con token WestBot y `GatewayIntents` explícitos. Base recomendada:

```text
GUILDS | GUILD_MESSAGES | DIRECT_MESSAGES | GUILD_MESSAGE_REACTIONS
| GUILD_MEMBERS | MESSAGE_CONTENT | GUILD_MODERATION
```

La implementación final debe retirar `GUILD_MESSAGE_REACTIONS` si las pruebas confirman que no existe listener de reacciones; los botones no son reaction events. `GUILD_PRESENCES` queda fuera.

## Registro de comandos

- Slash global para producción; comandos de guild para desarrollo y validación inmediata.
- Prefijo `w.` con Poise mientras se conserve el contrato y `MESSAGE_CONTENT` esté autorizado.
- Aliases explícitos solo para prefijo; Discord Slash no tiene alias. No presentar alias Python como equivalencias Slash.
- Registro por HTTP separado de Gateway: guild sync durante pruebas; sync global explícito de release, nunca automático en cada arranque/reconnect.
- Snapshot del árbol completo de comandos antes de publicar y diff revisado antes de reemplazar/eliminar comandos remotos. `hide_in_help` no excluye por sí mismo del registro Slash.
- `help`, `privacidad`, grupos Spotify y aliases deben comprobarse contra límites actuales de Discord (100 comandos globales CHAT_INPUT; máximo 25 opciones por comando).
- Añadir comandos de contexto de mensaje/usuario solo como superficies nuevas justificadas, no como sustitución silenciosa.

Discord registra comandos por HTTP y requiere scope `applications.commands`; el Gateway intent no registra ni autoriza comandos. El entrypoint Python actual no contiene `tree.sync()`, por lo que sus declaraciones no demuestran registro remoto.

Poise 0.7.1 verifica la pareja Serenity 0.12.5 (manifest upstream consultado el 2026-11-14). Discord permite hasta 100 comandos globales `CHAT_INPUT`, 25 opciones por comando y un nivel de subgrupo anidado; `/spotify whitelist add` cabe en esa estructura. Hay 2 grupos raíz (`spotify`, `staff`), no 3.

## Eventos WestBot

| Evento | Intent | Uso |
|---|---|---|
| Ready/GuildCreate/GuildUpdate/roles/canales | `GUILDS` | cache mínima, ready, presencia propia y permisos |
| MessageCreate/Update/Delete guild | `GUILD_MESSAGES` + contenido si se lee | prefijo, AFK, Dyno, staff, recordatorios |
| Mensajes DM | `DIRECT_MESSAGES` | compatibilidad de comandos DM/OAuth si aplica |
| MemberAdd/Remove/Update | `GUILD_MEMBERS` | bienvenida y despedida de `cogs/eventos.py`; consultas/cambios si se conservan |
| BanAdd/BanRemove | `GUILD_MODERATION` | log `on_member_ban`; no `GUILD_MEMBERS` |
| Reaction events | `GUILD_MESSAGE_REACTIONS` | no se observó listener confirmado; revisar antes de activar |
| PresenceUpdate | `GUILD_PRESENCES` | ninguna función verificada; no solicitar |

## Permisos frente a intents

Los intents determinan qué eventos/datos Gateway entrega Discord. Los permisos determinan qué acciones puede ejecutar el bot en un guild/canal. Moderar exige `MANAGE_MESSAGES`, `MODERATE_MEMBERS`, `BAN_MEMBERS`, etc.; esos permisos no habilitan `GUILD_MEMBERS` ni `MESSAGE_CONTENT`. Ambos controles deben configurarse por separado y probarse con jerarquía de roles.

## Componentes persistentes

Cada botón/select/modal tendrá `custom_id` versionado, parser central y autorización del usuario/guild. Al iniciar, el bot registrará handlers persistentes antes de aceptar interacciones. Los estados durables irán a PostgreSQL; no depender de memoria de una instancia. Timeout y mensajes expirados deben producir respuestas seguras.

## Mención y contenido

La excepción oficial de mención permite recibir contenido del mensaje que menciona al bot sin `MESSAGE_CONTENT`, pero no hace funcionar el prefijo general `w.` ni el tracking de mensajes arbitrarios. No se tratará como bypass. DM y mensajes enviados por el bot tienen excepciones de contenido; se validará si Poise procesa prefijo DM sin intent antes de reducirlo.
