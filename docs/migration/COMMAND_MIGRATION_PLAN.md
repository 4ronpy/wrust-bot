# Plan de migración de comandos — RustBot

**Fase:** 7.1 — Planificación de la migración progresiva.  
**Fecha:** 2026-11-08  
**Base:** `docs/migration/COMMAND_INVENTORY.md`, `docs/migration/COMMAND_REDESIGN.md`, `docs/architecture/COMMAND_ARCHITECTURE.md`, `docs/architecture/DISCORD_COMPLIANCE.md`.  
**Restricción:** este documento es planificación. No se ejecutan migraciones ni se modifica código de producción sin aprobación.

## 1. Objetivo y criterios de éxito

### 1.1 Objetivo

Migrar progresivamente las funcionalidades de Bot1 (WestBot Python) a RustBot manteniendo la paridad del comportamiento confirmado, eliminando deuda técnica y cumpliendo con las políticas de Discord.

### 1.2 Criterios de éxito generales

- Cada comando migrado funciona tanto con prefijo `w.` como con slash `/`.
- Las tablas compartidas (`shared.*`) mantienen consistencia con Bot1 Python.
- Las tablas exclusivas de RustBot (`bot2.*`) están aisladas.
- Todos los comandos públicos tienen cooldown.
- No hay IDs de canal, owner IDs ni credenciales hardcodeadas.
- Los tests unitarios, de integración y de paridad pasan.
- `docs/migration/WESTBOT_PARITY.md` se actualiza con evidencia por comando.

## 2. Priorización

### 2.1 Clasificación por dominio

| Prioridad | Dominio | Motivo |
|---|---|---|
| **P0 — Crítico** | Infraestructura | Pool SQLx, migraciones, logging, manejo de errores, estado global. |
| **P0 — Crítico** | Discord core | Cliente Serenity, intents, registro de comandos, embeds, checks. |
| **P1 — Alta** | Básicos + Ayuda | Comandos simples, validan el pipeline completo. |
| **P1 — Alta** | Interacciones + Relaciones | Funcionalidad central de WestBot; comparten datos con Bot1 Python. |
| **P2 — Media** | Diversión + Social | Juegos y comandos secundarios; algunos dependen de generación de imágenes. |
| **P2 — Media** | Configuración por canal | Habilita control de uso en canales. |
| **P2 — Media** | Moderación | Comandos de moderación básica. |
| **P3 — Baja** | Staff | Sistema complejo con dependencias de configuración y tracking de Dyno. |
| **P4 — Reservado** | Spotify | Fuera de alcance inicial según `docs/PROJECT_RELATIONSHIP.md`. |
| **P4 — No migrar** | Código muerto / test | Comandos no confirmados, `test_*`, sistemas de Bot2/Cheese Studio. |

### 2.2 Orden recomendado de implementación

1. Infraestructura y capa Discord.
2. Comandos básicos (`ping`, `help`, `privacidad`).
3. Configuración por guild/canal.
4. Interacciones sociales sin estado (`pat`, `slap`, etc.).
5. Interacciones con estado (`hug`, `kiss`, bloqueos).
6. Sistema de pareja (`casamiento`, `pareja`, `divorcio`, `recuperar`).
7. Comandos de diversión sin imágenes (`dado`, `8ball`, `moneda`, etc.).
8. Moderación básica (`clear`, `timeout`, `untimeout`, `adwarn`).
9. Sistema de staff.
10. Generación de imágenes (`ship`, `perfil`) si se aprueba.
11. Spotify solo si se aprueba explícitamente.

## 3. Fases

### Fase 0 — Fundamentos

**Duración estimada:** 1-2 semanas.

**Entregables:**
- Configuración de proyecto (`Cargo.toml`, `config.rs`).
- Pool SQLx con calificación de schema.
- Migraciones SQLx iniciales para `bot2`.
- Cliente Serenity con intents mínimos (`GUILDS`).
- Registro de comandos con Poise.
- Sistema de logging con Tracing.
- Manejo de errores (`error.rs`).
- Fábrica de embeds y respuestas.

**Criterios de aceptación:**
- `cargo test` pasa.
- El bot se conecta a Discord.
- `/ping` responde.

### Fase 1 — Básicos y ayuda

**Duración estimada:** 1 semana.

**Comandos:**
- `ping`
- `help`
- `privacidad`
- `botinfo`

**Nuevas tablas:**
- `bot2.afk_status` (preparada, no activa todavía).

**Criterios de aceptación:**
- `/help` y `w.help` muestran inventario real.
- `/ping` y `w.ping` funcionan.
- Cooldowns aplican en ambas modalidades.

### Fase 2 — Interacciones sin estado

**Duración estimada:** 1-2 semanas.

**Comandos:**
- `pat`, `slap`, `poke`, `cuddle`, `highfive`, `tickle`, `bite`, `punch`, `lick`, `handhold`, `stare`, `carino`, `angrystare`
- `dance`, `wink`, `smug`, `laugh`, `smile`, `happy`, `cry`, `blush`, `wave`, `celebrate`, `thumbsup`, `confused`

**Nuevos componentes:**
- Servicio de GIFs unificado.
- Helper de resolución de mention/reply.

**Criterios de aceptación:**
- Cada comando devuelve un GIF y un embed.
- Fallback de GIFs funciona.
- Cooldowns aplican.

### Fase 3 — Interacciones con estado y pareja

**Duración estimada:** 2-3 semanas.

**Comandos:**
- `hug`
- `kiss`
- `bloquear`, `desbloquear`, `bloqueados`
- `casamiento`, `pareja`, `divorcio`, `recuperar`
- `frase`
- `ig`

**Nuevas tablas/schema:**
- `shared.hug_stats`
- `shared.kiss_stats`
- `shared.kiss_recoveries`
- `shared.marriage_state`
- `shared.interaction_blocks`
- `bot2.guild_config`

**Nuevos servicios:**
- `RelationshipService`
- `InteractionBlockService`
- `KissStreakService`

**Criterios de aceptación:**
- `kiss` actualiza racha y desbloqueo de matrimonio.
- `casamiento` requiere racha 15 días.
- `bloquear` evita interacciones.
- Paridad verificada contra Bot1 Python en entorno aislado.

### Fase 4 — Diversión

**Duración estimada:** 1-2 semanas.

**Comandos:**
- `dado`, `8ball`, `moneda`, `elegir`, `porcentaje`
- `tictactoe`, `rps`, `adivina`, `ahorcado`, `palabra`, `verdad_reto`, `meme`

**Nuevos componentes:**
- Estado de juegos en memoria (por canal) con timeout.
- Preguntas/retos desde asset configurable.

**Criterios de aceptación:**
- Los juegos funcionan con prefijo y slash.
- Todos tienen cooldown.
- `ahorcado` y `palabra` requieren `MANAGE_MESSAGES`.

### Fase 5 — Configuración por canal y moderación

**Duración estimada:** 1-2 semanas.

**Comandos:**
- `channel_config`
- `clear`
- `timeout`, `untimeout`
- `adwarn`

**Nuevas tablas:**
- `bot2.channel_configs`
- `bot2.command_usage`

**Criterios de aceptación:**
- `channel_config` deshabilita comandos y aplica límites.
- `timeout` acepta unidades de tiempo.
- `adwarn` usa canal configurable por guild.

### Fase 6 — Staff

**Duración estimada:** 2-3 semanas.

**Comandos:**
- `staff metrics`, `staff leaderboard`, `staff pending`, `staff reports`, `staff summary`, `staff clear_stats`
- `staff config roles`, `staff config channel`, `staff config logs`, `staff config moderation`, `staff config tickets`, `staff config coordinators`

**Nuevas tablas:**
- `bot2.staff_config`
- `bot2.staff_metrics`
- `bot2.dyno_commands`
- `bot2.tickets`
- `bot2.staff_reports`
- `bot2.report_logs`
- `bot2.ticket_activity_logs`
- `bot2.reminders`

**Criterios de aceptación:**
- Tracking de comandos Dyno funciona.
- Métricas y leaderboard son correctos.
- Recordatorios persisten en PostgreSQL.

### Fase 7 — Jobs y persistencia de estado

**Duración estimada:** 1 semana.

**Jobs:**
- `KissReminderJob`
- `ReminderCleanupJob`
- `DataRetentionJob`

**Nuevas tablas:**
- `bot2.kiss_reminder_state`
- `bot2.reminders`

**Criterios de aceptación:**
- Los jobs se ejecutan según programación.
- Sobreviven a reinicios.
- Cancelación graceful funciona.

### Fase 8 — Generación de imágenes (condicional)

**Duración estimada:** 2-3 semanas.

**Comandos:**
- `ship`
- `perfil`

**Requisito:** aprobación para usar crate `image` y recursos de diseño.

### Fase 9 — Spotify (condicional)

**Duración estimada:** 3-4 semanas.

**Requisito:** aprobación explícita para salir del alcance reservado.

## 4. Dependencias entre módulos

```text
Infraestructura
    ├── Discord core
    │       ├── Básicos + Ayuda
    │       ├── Interacciones sin estado
    │       ├── Interacciones con estado ←──┐
    │       ├── Relaciones/Pareja ←─────────┤ (comparten shared.*)
    │       ├── Diversión
    │       ├── Configuración por canal ←───┐
    │       ├── Moderación                  │
    │       └── Staff ←─────────────────────┘
    ├── Persistencia (shared + bot2)
    ├── Integraciones (GIFs, HTTP)
    └── Jobs
```

**Dependencias críticas:**
- `interacciones` y `relaciones` comparten `shared.kiss_stats`, `shared.marriage_state` y `shared.hug_stats`.
- `staff` depende de `bot2.guild_config` y `bot2.staff_config`.
- `moderación` depende de `bot2.guild_config` para canales de logs.
- `channel_config` debe estar antes de habilitar límites en diversión/interacciones.

## 5. Criterios de aceptación por comando

Para cada comando migrado se debe verificar:

1. **Funcionalidad:** produce la misma respuesta principal que Bot1 Python.
2. **Aliases:** todos los aliases de prefijo funcionan.
3. **Argumentos:** parseo correcto en prefijo y slash.
4. **Permisos:** rechaza usuarios sin permisos con mensaje adecuado.
5. **Cooldown:** aplica en ambas modalidades.
6. **Persistencia:** escribe/lee las tablas correctas.
7. **Errores:** mensajes de error claros sin filtrar información interna.
8. **Tests:** unitarios + integración + paridad.

## 6. Riesgos y mitigaciones

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Doble escritura en `shared` durante transición | Inconsistencia en rachas y matrimonios | Cutover limpio; no ejecutar Bot1 y RustBot simultáneamente sobre `shared` hasta validar paridad. |
| Paridad incompleta de comandos complejos | Usuarios notan diferencias | Tests de paridad sistemáticos; fase de beta cerrada. |
| Dependencia de generación de imágenes | Aumenta tamaño de binario y complejidad | Posponer hasta aprobación; evaluar crate `image`. |
| Spotify fuera de alcance | Usuarios pierden funcionalidad | Decisión explícita documentada; mantener Bot1 Python activo. |
| Cambios en Developer Policy de Discord | Intents no aprobados | Revisar documentación oficial antes de cada fase. |
| Fuga de datos o tokens | Incumplimiento, seguridad | Checklist de seguridad, cifrado, sin hardcodeos. |

## 7. Estimaciones aproximadas

| Fase | Duración | Comandos aprox. |
|---|---|---|
| 0 — Fundamentos | 1-2 semanas | 1 (`/ping`) |
| 1 — Básicos y ayuda | 1 semana | 4 |
| 2 — Interacciones sin estado | 1-2 semanas | 22 |
| 3 — Interacciones con estado y pareja | 2-3 semanas | 10 |
| 4 — Diversión | 1-2 semanas | 13 |
| 5 — Configuración y moderación | 1-2 semanas | 5 |
| 6 — Staff | 2-3 semanas | ~10 |
| 7 — Jobs | 1 semana | — |
| 8 — Imágenes (condicional) | 2-3 semanas | 2 |
| 9 — Spotify (condicional) | 3-4 semanas | ~15 |

**Total sin Spotify ni imágenes:** 10-16 semanas.

## 8. Estado inicial de paridad

Antes de comenzar la implementación, todos los comandos están en estado `NOT_STARTED`. La matriz `docs/migration/WESTBOT_PARITY.md` debe actualizarse al final de cada fase con evidencia de pruebas.

### 8.1 Comandos P0/P1 (primeras fases)

| Comando | Estado inicial | Notas |
|---|---|---|
| `ping` | `NOT_STARTED` | — |
| `help` | `NOT_STARTED` | — |
| `privacidad` | `NOT_STARTED` | — |
| `botinfo` | `NOT_STARTED` | — |
| `avatar` | `NOT_STARTED` | — |
| `userinfo` | `NOT_STARTED` | — |
| `serverinfo` | `NOT_STARTED` | — |
| `hug` | `NOT_STARTED` | — |
| `kiss` | `NOT_STARTED` | — |
| `bloquear` | `NOT_STARTED` | — |
| `desbloquear` | `NOT_STARTED` | — |
| `bloqueados` | `NOT_STARTED` | — |
| `casamiento` | `NOT_STARTED` | — |
| `pareja` | `NOT_STARTED` | — |
| `divorcio` | `NOT_STARTED` | — |
| `recuperar` | `NOT_STARTED` | — |

### 8.2 Comandos excluidos

| Comando/Grupo | Razón |
|---|---|
| `test_*` | Comandos de test no confirmados. |
| `staff report` | No implementado en Bot1. |
| Sistema de tickets/sugerencias de Bot2 | Cheese Studio. |
| Spotify | Fuera de alcance inicial. |
| `ship`, `perfil` | Pospuesto hasta aprobación de imágenes. |

## 9. Checklist de cierre de fase

Al finalizar cada fase:

- [ ] Comandos implementados y registrados en Poise.
- [ ] Tests unitarios e integración pasan.
- [ ] Tests de paridad ejecutados (aunque sean manuales inicialmente).
- [ ] `docs/migration/WESTBOT_PARITY.md` actualizado.
- [ ] Documentación de comandos actualizada.
- [ ] Revisión de seguridad: sin secretos hardcodeados.
- [ ] Revisión de intents: solo los justificados.
- [ ] Revisión de cooldowns y permisos.

## 10. Próximos pasos inmediatos

1. Aprobar este plan y la arquitectura propuesta.
2. Crear/actualizar `docs/migration/WESTBOT_PARITY.md` con la lista completa de comandos y estados iniciales.
3. Iniciar **Fase 0 — Fundamentos**.
4. Preparar entorno de PostgreSQL aislado para pruebas.
5. Configurar token de prueba para RustBot (no reutilizar token de Bot1 Python).

## 11. Referencias

- `docs/migration/COMMAND_INVENTORY.md`
- `docs/migration/COMMAND_REDESIGN.md`
- `docs/architecture/COMMAND_ARCHITECTURE.md`
- `docs/architecture/DISCORD_COMPLIANCE.md`
- `docs/migration/WESTBOT_PARITY.md` (a actualizar)
- `docs/PROJECT_RELATIONSHIP.md`
