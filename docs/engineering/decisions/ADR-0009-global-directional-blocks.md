# ADR-0009 — Global directional social blocks

## Metadata

- Identificador: ADR-0009.
- Título: Global directional social blocks.
- Estado: ACCEPTED.
- Fecha de aprobación: 2026-12-16.
- Approved by: Project Owner.
- Approval: Explicitly accepted by the project owner.
- Relacionada con: OWN-003, ADR-0005, DATA-010.

## Contexto

WRUST-001 observó que `public.interaction_blocks` usa una clave con `guild_id`, `owner_user_id` y `blocked_user_id`, mientras que los datos sociales confirmados como globales usan `pair_key` sin servidor. La semántica deseada de los bloqueos no estaba confirmada y se clasificó como UNKNOWN. El propietario ha decidido que los bloqueos son globales y direccionales.

## Decisión

- Los bloqueos son globales entre servidores.
- Los bloqueos son direccionales.
- La identidad lógica diferencia al usuario que bloquea del usuario bloqueado.
- A bloquea a B no crea automáticamente B bloquea a A.
- La identidad no depende de `guild_id`.
- No utilizar una representación simétrica que pierda la dirección.

## Pendiente

- Operaciones sociales exactas afectadas por un bloqueo.
- Tratamiento de relaciones preexistentes.
- Migración de bloqueos actualmente asociados a servidores.
- Reconciliación de duplicados.
- Privacidad y notificaciones.

No eliminar bloqueos existentes. No duplicarlos automáticamente. La migración requiere autorización e inventario previos.

## Consecuencias

- Coherencia con la identidad global de los datos sociales de ADR-0005.
- La dirección pasa a formar parte de la identidad.
- Requiere revisar las consultas que actualmente filtran por `guild_id` y la migración de registros históricos.

## Condiciones de reconsideración

Solo mediante decisión explícita del propietario que cambie la semántica social aprobada.
