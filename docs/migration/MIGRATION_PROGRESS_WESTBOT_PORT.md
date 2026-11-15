# Seguimiento de progreso — Migración WestBot a Rust

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

**Fecha de actualización:** 2026-11-15 (Fase 5).  
**Estado general:** Fase 5 de integración aplicada sobre Fase 4: 71 comandos individuales, 2 grupos raíz, 1 subgrupo y 30 subcomandos hoja implementados con lógica, persistencia y respuestas. Queda pendiente el smoke test en Discord/guild aislado y la verificación de integraciones externas reales.  
**Próxima revisión:** ejecución en guild/token aislados y cierre de bloqueadores de `MIGRATION_BLOCKERS.md`.

---

## 1. Resumen ejecutivo

| Métrica | Total | Implementado | Pruebas |
|---|---|---|---|
| Comandos individuales raíz (65 públicos + 6 ocultos) | 71 | 71 | Árbol de 73 raíces |
| Grupos raíz | 2 | 2 | Árbol |
| Grupos anidados | 1 | 1 | Árbol |
| Subcomandos hoja | 30 | 30 | Árbol |
| Listeners | 10 | 10 | Parcial; sin Gateway real |
| Tareas programadas | 3 | 2 (JOB-001, JOB-002); JOB-003 sigue placeholder | Loops implementados |
| Clases `View`/componentes temporales | 9 + extras | Equivalentes temporales implementados | Sin guild real |
| Modals | 4 | 2 equivalentes (`channel_config` límites/comandos) | Sin guild real |
| Stores / repositorios | 8 | 8 | Integración PostgreSQL |
| Tablas candidatas WestBot | 18 | 18 en migración baseline | Integración PostgreSQL |
| Migraciones SQLx | 1 baseline | 1 | Aplicada en base aislada |
| Tests Rust | 48 | 48 | `cargo test` verde |

**Estado global:** `IN_PROGRESS` hasta completar smoke tests de Discord y bloqueadores críticos.

---

## 2. Funcionalidades implementadas

### Fundamentos
- Paquete único `rustbot` con módulos internos, sin microservicios.
- Configuración por variables de entorno `RUSTBOT_*`/`DISCORD_TOKEN`/`DATABASE_URL`, sin fallbacks de secretos.
- `BotError`, respuestas públicas seguras, tracing, cliente HTTP con timeout, validación anti-SSRF y redacción de tokens.
- Registro guild explícito si `RUSTBOT_DEV_GUILD_ID`; registro global solo por API explícita.
- Intents: `GUILDS`, `GUILD_MESSAGES`, `DIRECT_MESSAGES`, `GUILD_MEMBERS`, `MESSAGE_CONTENT`, `GUILD_MODERATION`.

### Base de datos
- `DbPool` async con timeouts.
- Migración baseline con las 18 tablas WestBot en `public`.
- Repositorios: canal/config, uso de comandos, staff config, Spotify state/tokens/whitelist, besos, abrazos, bloqueos, matrimonio, métricas staff, Dyno, reportes, tickets.
- Operaciones concurrentes protegidas con transacciones y advisory locks donde no hay constraint único.
- OAuth state consumido con `DELETE ... RETURNING`.
- Limpieza de estadísticas respeta el alcance Python: `staff_metrics`, `dyno_commands`, `staff_reports`, `report_logs`.

### Comandos
- **Básicos/ayuda:** `ping`, `avatar`, `banner`, `userinfo`, `serverinfo`, `botinfo`, `afk`, `help` (select de categorías), `privacidad`.
- **Interacciones:** `hug`, `kiss`, `pat`, `slap`, `poke`, `cuddle`, `highfive`, `tickle`, `bite`, `punch`, `lick`, `dance`, `handhold`, `wink`, `smug`, `laugh`, `smile`, `happy`, `cry`, `blush`, `wave`, `celebrate`, `thumbsup`, `confused`, `stare`, `carino`, `angrystare`, `bloquear`, `desbloquear`, `bloqueados`.
- **Pareja/social:** `casamiento`, `pareja`, `divorcio`, `recuperar`, `perfil`, `frase`, `ig`, seis `test_*` owner-only.
- **Diversión:** `dado`, `8ball`, `moneda`, `elegir`, `porcentaje`, `ship`, `tictactoe`, `rps`, `adivina`, `ahorcado`, `palabra`, `verdad_reto`, `meme`.
- **Moderación:** `clear`, `timeout`, `untimeout`, `adwarn`, log de ban.
- **Staff:** `staff` + `metrics`, `leaderboard`, `pending`, `reports`, `summary`, `clear_stats`, `config_roles`, `config_channel`, `config_coordinadores`, `config_logs`, `config_moderation`, `config_tickets`.
- **Spotify:** grupo `spotify`/`s` + `conectar`, `completar`, `status`, `desconectar`, `play`, `pause`, `resume`, `siguiente`, `prev`, `volume`, `search`, `queue`, `playlist`, `shuffle`, `repeat`, subgrupo `whitelist add/remove/list`, y `sp`.

### Integraciones y eventos
- GIFs con fallback OtakuGIFs → Nekos.best → waifu.pics → Tenor estático.
- Generación de imágenes `ship` y `perfil` con `image`/`imageproc`/`ab_glyph`.
- Spotify OAuth: state de 180 s, intercambio de código, refresh, semáforo por petición y callback Axum `/callback` + `/health`.
- AFK en memoria; bienvenida/despedida; log de baneos; Dyno/tickets; reportes con adjunto; recordatorio de besos; recordatorios ignorados >2 h.
- Componentes: select de ayuda, botones hug/kiss, configuración de canal (habilitar/deshabilitar/límites/comandos), confirmación de `clear_stats`, tic-tac-toe.

---

## 2.1 Integración Fase 5

- Árbol verificado: 73 raíces, 104 nodos totales, 16 subcomandos Spotify (incluido `whitelist`) y 12 de Staff.
- Migraciones ya no se ejecutan al arrancar: `rustbot migrate` o `RUSTBOT_RUN_MIGRATIONS=1`/`RUSTBOT_RUN_MIGRATIONS=true` de forma explícita.
- Registro global solo con `RUSTBOT_REGISTER_GLOBAL_COMMANDS=true`; guild con `RUSTBOT_DEV_GUILD_ID`.
- Callback Spotify desactivado por defecto; se habilita con `RUSTBOT_SPOTIFY_ENABLE_WEB=true` o `SPOTIFY_ENABLE_WEB=1` y respeta el path de `SPOTIFY_REDIRECT_URI`.
- Config compatible con `.env` (`dotenvy`) y fallbacks `DISCORD_TOKEN`, `DATABASE_URL`, `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET`, `SPOTIFY_REDIRECT_URI`, `TENOR_API_KEY`, `PRIVACY_POLICY_URL`.
- SQLx ya no usa macros dependientes de schema en tiempo de compilación; `cargo check/test` funciona sin `DATABASE_URL` (las pruebas de integración se omiten).
- Bloqueo reevaluado al aceptar abrazos/besos; recordatorio diario de besos corregido para no saltarse el mismo día.
- Placeholders de `domain/services` y job Spotify no usado eliminados para evitar módulos vacíos.

## 3. Funcionalidades probadas

### Ejecutadas
```bash
cargo fmt -- --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

### Cobertura de pruebas
- 16 unitarias en librería + 15 en binario: redacción, snowflake/pair key, validación URL/SSRF, componentes, GIF fallback, árbol de 73 raíces.
- 4 de integración base: canal, uso de comandos, staff config, OAuth state de un solo uso.
- 5 de relaciones: rachas, mismo día, gap, recuperación, abrazos, bloqueos direccionales, matrimonio/divorcio, frase.
- 3 de staff: métricas y ranking, Dyno → reporte, tickets primer respondedor/participante.
- PostgreSQL 18.6 aislado en `/tmp/opencode/westbot_pgdata`, puerto 15482.

### No ejecutadas
- Gateway real con token/guild de pruebas.
- OAuth real de Spotify y control de reproducción (requiere credenciales y Premium).
- Proveedores GIF reales y descarga de avatares reales.
- Jerarquía de roles/permisos real.
- Registro Slash global y snapshot remoto.

---

## 4. Funcionalidades pendientes / bloqueadores

1. Confirmar/rotar la API key literal de Python antes de cualquier publicación.
2. Obtener schema vivo y backup restaurado para validar la migración baseline.
3. Verificar en guild aislado el árbol Slash y el registro del bot Python.
4. Smoke test de comandos, componentes, modales y permisos en Discord real aislado.
5. Probar OAuth Spotify con `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET` y `SPOTIFY_REDIRECT_URI`.
6. Probar imágenes con avatares reales y verificar fuentes/assets.
7. Definir política de retención antes de implementar `cleanup_old_data` (JOB-003).
8. Verificar `staff` con roles/coordinadores/tickets reales.
9. Implementar y probar el flujo completo de modal de reporte si se exige paridad exacta con `QuickReportModal`.
10. Revisar que la paginación de `bloqueados` y `staff reports` (hoy primera página) se complete con botones si se exige paridad visual exacta.

---

## 5. Archivos modificados / añadidos

- `Cargo.toml`, `Cargo.lock`, `migrations/20261115000000_westbot_baseline.sql`
- `src/main.rs`, `src/lib.rs`, `src/app.rs`, `src/error.rs`
- `src/shared/{config,http,redact,serde_comma_u64,snowflake,validation,progress,mod}.rs`
- `src/discord/{mod,mod_file,events,registration,responses,components}.rs`
- `src/discord/commands/{mod,basic,help,channel_config,fun,interactions,relationships,social,moderation,staff,spotify}.rs`
- `src/persistence/{mod,pool,repositories,relationships,staff}.rs`
- `src/integrations/{mod,gifs,images,spotify}.rs`
- `src/http/{mod,spotify_callback}.rs`
- `src/jobs/{mod,reminders}.rs`
- `tests/{persistence_tests,relationship_tests,staff_tests}.rs`
- `docs/migration/{MIGRATION_PROGRESS,COMMANDS_PARITY,WESTBOT_PARITY}.md`

---

## 6. Errores conocidos

- La migración baseline usa `CREATE TABLE IF NOT EXISTS`; no sustituye el preflight contra el schema vivo. Debe ejecutarse explícitamente.
- El esquema no tiene constraint único `staff_metrics(user_id,date)`; se usa advisory lock para evitar duplicados sin alterar schema.
- `staff_reports` se muestra paginado solo en primera página (sin botones).
- El flujo de reporte por adjunto crea el reporte directamente con la información del mensaje; no abre el modal de información adicional.
- Los comandos `test_*` requieren `RUSTBOT_OWNER_IDS`; si está vacío quedan inaccesibles.
- La generación de imágenes depende de fuentes del sistema (`DejaVuSans`); si no existen, se omite el texto.
- El callback Spotify escucha en `0.0.0.0:PORT` y debe exponerse con HTTPS en producción.
- `cargo test` de integración omite pruebas si no hay `RUSTBOT_TEST_DATABASE_URL`; nunca usa `DATABASE_URL`.
- Los cooldowns de Poise se configuran como intervalo por usuario en segundos; no reproducen exactamente el bucket `N usos / ventana` de Python.
- `adwarn` valida staff y reglas básicas, pero la jerarquía completa de roles queda pendiente de smoke test.

---

## 7. Contratos disponibles para los siguientes módulos

- **Persistencia:** `DbPool`, migraciones, repositorios de relaciones/staff/Spotify y helpers de fecha Bogotá.
- **Discord:** `Data` con pool, HTTP, GIFs, Spotify, AFK y recordatorios pendientes; `Context`; intents; registro guild/global; respuestas estándar.
- **Servicios compartidos:** configuración, errores, validación, redacción, progreso, snowflake/pair key.
- **Integraciones:** `GifService::get`, `generate_ship`, `generate_profile`, `SpotifyClient`/`access_token`/`save_tokens`.
- **Eventos:** AFK, bienvenida/despedida, ban, Dyno/tickets, reportes con adjunto, recordatorios.

---

## 8. Próximo lote

1. Ejecutar smoke tests en guild/token aislados.
2. Completar paginación de bloqueos/reportes y modal de reporte si se exige paridad exacta.
3. Validar OAuth/Spotify y generación de imágenes con recursos reales.
4. Verificar permisos/jerarquía y logs en Discord.
5. Cerrar bloqueadores críticos y actualizar matriz a `READY` cuando existan pruebas runtime.

---

## 9. Historial de cambios

| Fecha | Cambio | Autor |
|---|---|---|
| 2026-11-14 | Revisión independiente: conteos corregidos, 18 tablas, toolchain, arquitectura no aprobada para corte | Fase 2 |
| 2026-11-15 | Fase 0/1: paquete Rust, CI, config, errores, SQLx, migración, handler Discord, tests | Fase 3 |
| 2026-11-15 | Fase 4: 71 comandos + grupos/subcomandos, servicios de persistencia, integraciones GIF/imagen/Spotify, eventos, 48 tests | Fase 4 |