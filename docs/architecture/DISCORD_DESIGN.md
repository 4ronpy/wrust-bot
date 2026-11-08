# Diseño Discord de RustBot

## Cliente e intents solicitados

Un `serenity::Client` con token RustBot y `GatewayIntents` explícitos. La base mínima es:

```text
GUILDS
```

Los intents adicionales se solicitarán únicamente cuando un módulo concreto lo justifique:

- `GUILD_MESSAGES` y `MESSAGE_CONTENT` si se implementa prefijo o listeners de mensajes.
- `DIRECT_MESSAGES` si se implementan flujos DM.
- `GUILD_MEMBERS` si se implementa bienvenida/despedida.
- `GUILD_MODERATION` si se implementan logs de ban.
- `GUILD_MESSAGE_REACTIONS` solo si existe listener de reacción confirmado.

`GUILD_PRESENCES` queda fuera.

## Registro de comandos

- Slash global para producción; comandos de guild para desarrollo y validación inmediata.
- RustBot no hereda el prefijo `w.` de WestBot.
- Aliases explícitos y snapshot automatizado del árbol de comandos.
- Añadir comandos de contexto de mensaje/usuario solo como superficies nuevas justificadas.

Discord registra comandos por HTTP y requiere scope `applications.commands`; el Gateway intent no registra ni autoriza comandos.

## Eventos RustBot

| Evento | Intent | Uso condicional |
|---|---|---|
| Ready/GuildCreate/GuildUpdate/roles/canales | `GUILDS` | cache mínima, ready y permisos |
| MessageCreate/Update/Delete guild | `GUILD_MESSAGES` + `MESSAGE_CONTENT` | solo si se implementa prefijo o listeners |
| Mensajes DM | `DIRECT_MESSAGES` | solo si se implementan flujos DM |
| MemberAdd/Remove/Update | `GUILD_MEMBERS` | solo si se implementa bienvenida/despedida |
| BanAdd/BanRemove | `GUILD_MODERATION` | solo si se implementan logs de ban |
| Reaction events | `GUILD_MESSAGE_REACTIONS` | solo si existe listener confirmado |
| PresenceUpdate | `GUILD_PRESENCES` | no solicitar |

## Permisos frente a intents

Los intents determinan qué eventos/datos Gateway entrega Discord. Los permisos determinan qué acciones puede ejecutar el bot en un guild/canal. Moderar exige `MANAGE_MESSAGES`, `MODERATE_MEMBERS`, `BAN_MEMBERS`, etc.; esos permisos no habilitan `GUILD_MEMBERS` ni `MESSAGE_CONTENT`. Ambos controles deben configurarse por separado y probarse con jerarquía de roles.

## Componentes persistentes

Cada botón/select/modal tendrá `custom_id` versionado, parser central y autorización del usuario/guild. Al iniciar, el bot registrará handlers persistentes antes de aceptar interacciones. Los estados durables irán a PostgreSQL; no depender de memoria de una instancia. Timeout y mensajes expirados deben producir respuestas seguras.

## Mención y contenido

La excepción oficial de mención permite recibir contenido del mensaje que menciona al bot sin `MESSAGE_CONTENT`, pero no habilita un prefijo general ni el tracking de mensajes arbitrarios. No se tratará como bypass.
