# ADR-0007 — Guild-scoped AFK

## Metadata

- Identificador: ADR-0007.
- Título: Guild-scoped AFK.
- Estado: ACCEPTED.
- Fecha de aprobación: 2026-12-16.
- Approved by: Project Owner.
- Approval: Explicitly accepted by the project owner.
- Relacionada con: OWN-001, DATA-007.

## Contexto

WRUST-001 observó que el estado AFK se almacena en un `HashMap<u64, AfkEntry>` cuya clave es únicamente `user_id` (`src/app.rs:56,87`). No existía una decisión aprobada sobre su ámbito, por lo que la auditoría lo clasificó como UNKNOWN. El propietario ha confirmado ahora que AFK debe ser independiente por servidor.

## Decisión

- AFK es independiente por servidor.
- La identidad lógica es `guild_id + user_id`.
- Activar, consultar o desactivar AFK en un servidor no afecta a otro servidor.
- No utilizar un fallback global implícito.

Esta decisión describe el comportamiento aprobado, no una implementación existente. La corrección del código queda pendiente de una tarea posterior autorizada.

## Pendiente

- Durabilidad tras reinicio.
- Comportamiento en mensajes directos, donde puede no existir contexto de servidor.
- Expiración y límites de tamaño.
- Diseño físico de la clave y de las restricciones.

## Consecuencias

- Evita la colisión de estado AFK entre servidores.
- Requiere propagar el contexto de servidor a todas las operaciones AFK.
- No autoriza persistir AFK indiscriminadamente; su durabilidad se tratará por separado.

## Condiciones de reconsideración

Solo mediante decisión explícita del propietario que modifique esta ADR o la sustituya.
