# Matriz de paridad WestBot Rust

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

Solo incluye WestBot. Actualizado en Fase 4: `PARTIAL` = implementado en Rust, pendiente de smoke test en guild/token aislados; `READY` = repositorio con pruebas de integración PostgreSQL ejecutadas.

| ID | Funcionalidad | Fuente/área | Estado |
|---|---|---|---|
| WB-001 | Cliente único, token WestBot y arranque ordenado | `bot1_main.py` | PARTIAL |
| WB-002 | Prefijo `w.`, capitalización y mención | `bot1_main.py` | PARTIAL |
| WB-003 | Registro de comandos Slash/híbridos, grupos y aliases | `cogs/*` | PARTIAL |
| WB-004 | Help con select menu y paginación | `cogs/ayuda.py` | PARTIAL |
| WB-005 | Privacidad y enlace de política | `cogs/ayuda.py`, config | PARTIAL |
| WB-006 | Ping/avatar/banner/userinfo/serverinfo/botinfo | `cogs/basicos.py` | PARTIAL |
| WB-007 | AFK y limpieza/respuesta de mensajes | `cogs/basicos.py` | PARTIAL |
| WB-008 | Juegos dado/8ball/moneda/elegir/porcentaje | `cogs/diversion.py` | PARTIAL |
| WB-009 | Ship e imagen de compatibilidad | `cogs/diversion.py` | PARTIAL |
| WB-010 | Tic-tac-toe con botones | `cogs/diversion.py` | PARTIAL |
| WB-011 | RPS/adivina/ahorcado/palabra | `cogs/diversion.py` | PARTIAL |
| WB-012 | Verdad o reto y meme | `cogs/diversion.py` | PARTIAL |
| WB-013 | Configuración de canal, límites y comandos deshabilitados | `cogs/channel_config.py` | PARTIAL |
| WB-014 | Bloquear/desbloquear/listar interacciones | `cogs/interacciones.py` | PARTIAL |
| WB-015 | Acciones GIF hug/kiss/pat/slap/poke/cuddle/highfive/tickle | `cogs/interacciones.py` | PARTIAL |
| WB-016 | Acciones GIF bite/punch/lick/dance/handhold/wink/smug | `cogs/interacciones.py` | PARTIAL |
| WB-017 | Acciones GIF laugh/smile/happy/cry/blush/wave/celebrate | `cogs/interacciones.py` | PARTIAL |
| WB-018 | Acciones GIF thumbsup/confused/stare/carino/angrystare | `cogs/interacciones.py` | PARTIAL |
| WB-019 | Fallback OtakuGIFs/Nekos.best/waifu.pics/estático | `utils/nekosapi_handler.py` | PARTIAL |
| WB-020 | Casamiento, pareja, divorcio y frase | `cogs/casamiento.py`, social | PARTIAL |
| WB-021 | Besos, abrazos, rachas y recuperación | stores de pareja | PARTIAL |
| WB-022 | Tests ocultos de relación y autorización owner | `cogs/casamiento.py` | PARTIAL |
| WB-023 | Clear con permisos y cooldown | `cogs/moderacion.py` | PARTIAL |
| WB-024 | Timeout/untimeout con jerarquía y cooldown | `cogs/moderacion.py` | PARTIAL |
| WB-025 | Adwarn y log de baneo | `cogs/moderacion.py` | PARTIAL |
| WB-026 | Grupo staff: métricas, ranking y pendientes | `cogs/staff.py` | PARTIAL |
| WB-027 | Configuración staff, roles/canales/logs/tickets | `cogs/staff.py` | PARTIAL |
| WB-028 | Reportes, summary y limpieza de estadísticas | `cogs/staff.py` | PARTIAL |
| WB-029 | Tracking Dyno y detección de comandos/menciones | `cogs/staff.py` | PARTIAL |
| WB-030 | Recordatorios, seguimiento de replies e ignorados | `cogs/eventos.py` | PARTIAL |
| WB-031 | Bienvenida y despedida automáticas | `cogs/eventos.py` | PARTIAL |
| WB-032 | `on_member_ban` y presencia propia | `cogs/moderacion.py`, eventos | PARTIAL |
| WB-033 | Instagram como enlace, perfil e imagen | `cogs/social.py` | PARTIAL |
| WB-034 | Spotify OAuth, state, completar, status y desconectar | `cogs/spotify.py` | PARTIAL |
| WB-035 | Spotify reproducción, búsqueda, queue, playlist, shuffle/repeat | `cogs/spotify.py` | PARTIAL |
| WB-036 | Spotify whitelist, semáforo, cache y auto-delete | `cogs/spotify.py` | PARTIAL |
| WB-037 | Callback Spotify `/health` y redirect configurado | `cogs/spotify.py` | PARTIAL |
| WB-038 | PostgreSQL stores y pool por dominio | `utils/*_store.py`, `utils/db.py` | READY |
| WB-039 | Errores, cooldowns, permisos y respuestas embed | `utils/security.py`, eventos | PARTIAL |
| WB-040 | Intents mínimos y manejo 4013/4014 | arquitectura Discord | PARTIAL |
| WB-041 | Seguridad de secretos, OAuth, SSRF y descargas | diseño Rust | PARTIAL |
| WB-042 | Componentes temporales, expiración y comportamiento seguro tras reinicio (Python no registra views persistentes; estado en memoria se pierde) | ayuda/juegos/staff/Spotify | PARTIAL |

## Bloqueadores de paridad

- `cogs/interacciones.py` tuvo texto de privacidad concatenado al import en línea 17; el working tree actual parsea sin cambios funcionales nuevos en esta revisión. WB-014–WB-018 requieren validación runtime y de paridad, no solo parseo.
- El dump/catálogo disponible enumera 18 tablas candidatas; schema vivo no verificado. WB-038 requiere inventario SQL aprobado antes de migrar datos.
- El uso efectivo de reacciones no está confirmado; WB-040 no debe activar ese intent sin prueba.
- La presencia propia sí se actualiza, pero no requiere `GUILD_PRESENCES`.

## Nota de Fase 4

La implementación Rust cubre los 71 comandos individuales, 2 grupos raíz, 1 subgrupo Spotify y 30 subcomandos hoja en un único binario modular. Las pruebas de persistencia cubren relaciones, bloqueos, matrimonio, staff, Dyno, reportes y tickets. Las pruebas de Discord/Gateway, proveedores externos y OAuth real quedan pendientes de un entorno aislado con token, guild, dispositivo Spotify Premium y base restaurada.