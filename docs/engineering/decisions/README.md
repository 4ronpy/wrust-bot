# Architecture Decision Records

Este directorio contiene las decisiones arquitectónicas de WRust. Cada ADR registra contexto, problema, decisión propuesta, alternativas, justificación, consecuencias y condiciones de reconsideración.

## Estados

- PROPOSED: propuesta pendiente de decisión.
- ACCEPTED: aprobada explícitamente por el propietario.
- SUPERSEDED: sustituida por una ADR posterior.
- REJECTED: rechazada.

Una decisión solo puede pasar a ACCEPTED con aprobación explícita del propietario. No editar retrospectivamente una ADR aceptada para cambiar su significado; crear una nueva ADR que la sustituya.

## ADRs registradas

- [ADR-0001 — Retain Serenity](ADR-0001-retain-serenity.md) — ACCEPTED.
- [ADR-0002 — Modular monolith](ADR-0002-modular-monolith.md) — ACCEPTED.
- [ADR-0003 — PostgreSQL first](ADR-0003-postgresql-first.md) — ACCEPTED.
- [ADR-0004 — WRust-exclusive database and public schema](ADR-0004-wrust-exclusive-database.md) — ACCEPTED.
- [ADR-0005 — Global social data](ADR-0005-global-social-data.md) — ACCEPTED.
- [ADR-0006 — Guild-scoped staff system](ADR-0006-guild-scoped-staff.md) — ACCEPTED.
- [ADR-0007 — Guild-scoped AFK](ADR-0007-guild-scoped-afk.md) — ACCEPTED.
- [ADR-0008 — Durable operational state](ADR-0008-durable-operational-state.md) — ACCEPTED.
- [ADR-0009 — Global directional social blocks](ADR-0009-global-directional-blocks.md) — ACCEPTED.
- [ADR-0010 — Historical data preservation](ADR-0010-historical-data-preservation.md) — ACCEPTED.
- [ADR-0011 — Privileged operations and authorization](ADR-0011-privileged-operations.md) — ACCEPTED.
- [ADR-0012 — Timezone policy](ADR-0012-timezone-policy.md) — ACCEPTED.

Fecha de aprobación de ADR-0001 a ADR-0006: 2026-12-15. Fecha de aprobación de ADR-0007 a ADR-0012: 2026-12-16. Todas mediante aprobación o confirmación explícita del propietario.

ADR-0011 revoca la decisión anterior sobre operaciones globales destructivas (OWN-005); la decisión anterior queda registrada solo como historial dentro de esa ADR.

Cada archivo ADR individual es la fuente canónica de su decisión, estado y condiciones de aprobación.
