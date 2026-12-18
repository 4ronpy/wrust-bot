# Arquitectura de WRust

## Arquitectura actual

La siguiente descripción procede de la auditoría estática inicial `WRUST_AUDIT.md`; no es una inspección nueva ni una validación en ejecución.

- Discord Gateway y REST como canal de interacción.
- Serenity y Poise para gateway, comandos y despacho.
- Runtime Tokio para concurrencia.
- Eventos y comandos como entrada principal de comportamiento.
- Estado local mediante `HashMap` y mutex para datos operativos temporales.
- Repositorios SQLx como capa de persistencia.
- PostgreSQL como base de datos principal.
- Trabajos de recordatorios como tareas periódicas.
- Integraciones externas para servicios complementarios.
- Callback opcional de Spotify mediante Axum.

```mermaid
flowchart LR
    Discord[Discord Gateway y REST] --> Serenity[Serenity + Poise]
    Serenity --> Tokio[Runtime Tokio]
    Tokio --> Commands[Eventos y comandos]
    Commands --> State[Estado local: HashMap + Mutex]
    Commands --> Repos[Repositorios SQLx]
    Repos --> Postgres[(PostgreSQL)]
    Tokio --> Jobs[Trabajos de recordatorios]
    Commands --> Integrations[Integraciones externas]
    Jobs --> Integrations
    Integrations --> Callback[Axum: callback Spotify opcional]
```

## Arquitectura objetivo inicial

- Un único binario Rust modular.
- Una instancia inicial del bot.
- PostgreSQL como fuente de verdad para estado durable.
- Caché local acotada para estado prescindible.
- Tareas Tokio supervisadas, con cancelación y apagado ordenado.
- Registro de comandos separado del arranque ordinario.
- Observabilidad mediante logging estructurado y métricas cuando estén disponibles.
- Migraciones controladas y verificadas en entornos aislados.
- Aislamiento de datos según la semántica real de cada entidad, sin añadir `guild_id` indiscriminadamente.

```mermaid
flowchart TB
    Gateway[Discord Gateway y REST] --> App[Binario Rust modular]
    App --> Commands[Comandos y eventos]
    App --> Supervisor[Supervisor de tareas]
    App --> Registry[Registro de comandos explícito]
    App --> Observability[Logs y métricas]
    Commands --> Repos[Repositorios SQLx]
    Supervisor --> Repos
    Repos --> Postgres[(PostgreSQL: estado durable)]
    Commands --> Cache[Caché local acotada]
    Supervisor --> Cache
```

## Data ownership and tenant boundaries

Decisión aprobada por el propietario el 2026-12-15 y registrada en [ADR-0004](decisions/ADR-0004-wrust-exclusive-database.md), [ADR-0005](decisions/ADR-0005-global-social-data.md) y [ADR-0006](decisions/ADR-0006-guild-scoped-staff.md). Describe el modelo lógico objetivo, no tablas físicas separadas ni cambios ya implementados.

- Una aplicación: WRust. WestBot está retirado y no requiere compatibilidad operativa.
- Una base de datos PostgreSQL compartida entre todos los servidores de Discord.
- Schema objetivo: `public`.
- Relaciones sociales globales: matrimonios, besos, abrazos y rachas asociadas conservan su identidad independientemente del servidor.
- Staff aislado por servidor: configuraciones, estadísticas y operaciones propias de cada servidor.
- Aislamiento lógico según el ámbito de cada entidad, sin crear una base de datos ni un schema por servidor ni añadir `guild_id` indiscriminadamente.

Categorías conceptuales de ámbito:

| Categoría | Identidad lógica | Uso previsto |
|---|---|---|
| `GLOBAL` | Aplicación | Configuración general del bot. |
| `USER` | `user_id` | Preferencias globales de usuario. |
| `PAIR` | Pareja de usuarios | Matrimonios, besos y abrazos. |
| `GUILD` | `guild_id` | Configuración de staff. |
| `GUILD_USER` | `guild_id` + `user_id` | Métricas individuales de staff. |
| `UNKNOWN` | Sin confirmar | Entidades cuya semántica está pendiente de verificación. |

Estas categorías no representan necesariamente tablas físicas, claves primarias, restricciones ni índices. Su aplicación a entidades concretas será determinada por WRUST-001; no se clasifican entidades adicionales sin evidencia.

## Arquitectura objetivo futura

Propuesta para cuando exista evidencia de necesidad; no está implementada.

- Múltiples shards gateway.
- Distribución de shards entre procesos.
- Asignación exclusiva de shards para evitar duplicidad de eventos.
- Coordinación de trabajos compartidos.
- Control centralizado de rate limits REST.
- Escalabilidad horizontal basada en métricas reales.
- Infraestructura adicional únicamente cuando benchmarks y necesidades concretas lo justifiquen.

```mermaid
flowchart TB
    Discord[Discord] --> Shard1[Shard 1]
    Discord --> Shard2[Shard 2]
    Discord --> ShardN[Shard N]
    Shard1 --> Node1[Nodo A]
    Shard2 --> Node2[Nodo B]
    ShardN --> NodeN[Nodo N]
    Node1 --> Postgres[(PostgreSQL)]
    Node2 --> Postgres
    NodeN --> Postgres
    Node1 --> Coordinator[Coordinación de trabajos y rate limits]
    Node2 --> Coordinator
    NodeN --> Coordinator
```

## Arquitectura objetivo confirmada (ADR-0007 a ADR-0012)

Decisiones aprobadas por el propietario el 2026-12-16. Describen el diseño objetivo, no una implementación verificada.

- AFK con identidad `guild_id + user_id`, sin fallback global ([ADR-0007](decisions/ADR-0007-guild-scoped-afk.md)).
- Recordatorios y borradores con persistencia en PostgreSQL conforme a ADR-0003: reintentos limitados y estados diferenciados para trabajos; expiración obligatoria para borradores ([ADR-0008](decisions/ADR-0008-durable-operational-state.md)). No se promete entrega `exactly-once`.
- Bloqueos sociales globales y direccionales, sin `guild_id` en la identidad y sin representación simétrica ([ADR-0009](decisions/ADR-0009-global-directional-blocks.md)).
- Registros históricos sin procedencia: preservar y aislar; no asignar servidores arbitrariamente ni mezclarlos con estadísticas activas ([ADR-0010](decisions/ADR-0010-historical-data-preservation.md)).
- Operaciones privilegiadas: configuración de staff por servidor y prohibición sin excepciones de comandos globales destructivos ([ADR-0011](decisions/ADR-0011-privileged-operations.md)).
- Tiempo: UTC interno, zona configurable por servidor para métricas de staff y UTC para rachas globales ([ADR-0012](decisions/ADR-0012-timezone-policy.md)).

Los detalles físicos, parámetros y mecanismos de migración permanecen pendientes y se registran en `reports/WRUST_REMEDIATION_PLAN.md`.

## Operaciones privilegiadas

Requisito aprobado por el propietario el 2026-12-16 y registrado en [ADR-0011](decisions/ADR-0011-privileged-operations.md). No describe una implementación existente.

- Los comandos globales destructivos están prohibidos en producción, incluido el propietario; no hay excepciones por confirmación, auditoría, roles ni identidad.
- Los comandos de prueba destructivos y las rutas alternativas equivalentes deben quedar contenidos; la contención corresponde a WRUST-004 y aún no se ha implementado.
- La configuración de staff se mantiene por servidor, con autorización evaluada en el servidor correspondiente y sin bypass global implícito (OWN-007).
- Las operaciones sociales ordinarias sobre relaciones individuales no quedan prohibidas por esta decisión.
- El código actual contiene comandos de prueba con efectos globales (DATA-012); su existencia es evidencia observada en WRUST-001, no autorización para mantenerlos disponibles en producción.

## Límites y decisiones pendientes

- La capacidad para 100.000 servidores no ha sido demostrada.
- La auditoría inicial no realizó benchmarks.
- Se desconoce la utilización real de CPU, memoria, conexiones y almacenamiento.
- No se ha aprobado migrar a Twilight.
- No se ha aprobado migrar de hosting.
- No se ha aprobado introducir infraestructura distribuida adicional.
- Los componentes futuros descritos arriba son propuestas, no implementaciones existentes.
