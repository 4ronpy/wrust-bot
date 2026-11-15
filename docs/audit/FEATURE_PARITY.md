# Matriz de paridad

Todos los identificadores son únicos y comienzan en `NOT_STARTED` por requisito de la Fase 1. `NOT_STARTED` no significa que la función no exista en Python; significa que aún no ha sido migrada/verificada en Rust.

| ID | Funcionalidad a conservar | Superficie | Estado |
|---|---|---|---|
| F-001 | Arranque paralelo de dos bots y aislamiento de fallos | Ambos | NOT_STARTED |
| F-002 | Prefijos `w.`/`!`, aliases y menciones | Ambos | NOT_STARTED |
| F-003 | Registro de híbridos/slash y grupos | Ambos | NOT_STARTED |
| F-004 | Help interactivo con select menu | B1/B2 | NOT_STARTED |
| F-005 | Ping, info y botinfo | B1/B2 | NOT_STARTED |
| F-006 | Avatar, banner, userinfo y serverinfo | B1/B2 | NOT_STARTED |
| F-007 | AFK y listener de mensajes | B1/B2 | NOT_STARTED |
| F-008 | Juegos aleatorios: dado, 8ball, moneda, elegir, porcentaje | B1/B2 | NOT_STARTED |
| F-009 | Ship con imagen de compatibilidad | B1/B2 | NOT_STARTED |
| F-010 | Tic-tac-toe con botones | B1/B2 | NOT_STARTED |
| F-011 | RPS, adivina, ahorcado y palabra | B1/B2 | NOT_STARTED |
| F-012 | Verdad o reto y memes estáticos | B1/B2 | NOT_STARTED |
| F-013 | Bloqueo/desbloqueo/lista de interacciones | B1/B2 | NOT_STARTED; fuente inválida |
| F-014 | Acciones sociales hug/kiss/pat/slap/poke/cuddle | B1/B2 | NOT_STARTED; fuente inválida |
| F-015 | Acciones sociales highfive/tickle/bite/punch/lick/dance/handhold | B1/B2 | NOT_STARTED; fuente inválida |
| F-016 | Acciones sociales wink/smug/laugh/smile/happy/cry/blush/wave | B1/B2 | NOT_STARTED; fuente inválida |
| F-017 | Acciones sociales celebrate/thumbsup/confused/stare/carino/angrystare | B1/B2 | NOT_STARTED; fuente inválida |
| F-018 | Fallback GIF OtakuGIFs → Nekos.best → waifu.pics → Tenor | B1/B2 | NOT_STARTED |
| F-019 | Matrimonio, pareja, divorcio y recuperación | B1/B2 | NOT_STARTED |
| F-020 | Tests ocultos de relación | B1/B2 | NOT_STARTED |
| F-021 | Moderación Bot 1: clear, timeout, untimeout, adwarn | B1 | NOT_STARTED |
| F-022 | Moderación Bot 2: warn/warnings/delwarn/clearwarns | B2 | NOT_STARTED |
| F-023 | Moderación Bot 2: ban/pre-ban/unban/kick/timeout | B2 | NOT_STARTED |
| F-024 | Moderación Bot 2: lock/unlock/slowmode/lockdown | B2 | NOT_STARTED |
| F-025 | Casos, modlogs, modstats y notas | B2 | NOT_STARTED |
| F-026 | Configuración modrole/channel/toggle/infractions | B2 | NOT_STARTED |
| F-027 | Expiración automática de pre-bans | B2 | NOT_STARTED |
| F-028 | Panel y configuración de canales B1 | B1 | NOT_STARTED |
| F-029 | Grupo staff y métricas/leaderboard/pending | B1 | NOT_STARTED |
| F-030 | Configuración staff, reportes, summary y clear_stats | B1 | NOT_STARTED |
| F-031 | Tracking Dyno, recordatorios y logs staff | B1 | NOT_STARTED |
| F-032 | Spotify OAuth connect/complete/status/disconnect | B1 | NOT_STARTED |
| F-033 | Spotify play/pause/resume/next/prev/volume | B1 | NOT_STARTED |
| F-034 | Spotify search/queue/playlist/shuffle/repeat y `sp` | B1 | NOT_STARTED |
| F-035 | Spotify whitelist y caché/auto-delete | B1 | NOT_STARTED |
| F-036 | Bienvenida configurable y evento member join | B2 | NOT_STARTED |
| F-037 | Generación de imagen de bienvenida con Pillow | B2/legado | NOT_STARTED |
| F-038 | Paneles persistentes de tickets y cinco tipos | B2 | NOT_STARTED |
| F-039 | Configuración de categorías, roles y canal de logs de tickets | B2 | NOT_STARTED |
| F-040 | Añadir/remover miembros y ayuda de tickets | B2 | NOT_STARTED |
| F-041 | Sugerencias automáticas en canal | B2 | NOT_STARTED |
| F-042 | Votos like/dislike y revisión mediante modal | B2 | NOT_STARTED |
| F-043 | Configurar/ver/quitar canal de sugerencias | B2 | NOT_STARTED |
| F-044 | Intents, permisos, checks y cooldowns | Ambos | NOT_STARTED |
| F-045 | Embeds, ephemeral, defer, followup y archivos | Ambos | NOT_STARTED |
| F-046 | PostgreSQL y todas las tablas/store de dominio | Ambos | NOT_STARTED |
| F-047 | Tareas programadas y cancelación limpia | Ambos | NOT_STARTED |
| F-048 | Manejo de errores y mensajes de permisos | Ambos | NOT_STARTED |
| F-049 | Configuración por entorno sin exponer secretos | Ambos | NOT_STARTED |
| F-050 | Política de privacidad y comando `privacidad` | B1 | NOT_STARTED |

## Criterio de aceptación de paridad

Cada fila debe tener: prueba de slash, prueba de prefijo cuando aplique, aliases, argumentos opcionales, permisos, cooldown, respuesta/embeds, error y persistencia documentados. Las filas F-013–F-017 no podrán marcarse como equivalentes hasta reparar o reemplazar el módulo Python inválido y decidir el contrato real.
