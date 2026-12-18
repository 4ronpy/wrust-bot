# ADR-0005 — Global social data across Discord guilds

## Metadata

- Identificador: ADR-0005.
- Título: Global social data across Discord guilds.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-15.
- Fecha de aprobación: 2026-12-15.
- Approved by: Project Owner.
- Approval: Explicitly confirmed by the project owner.

## Decisión

Las funcionalidades sociales confirmadas deben mantener una identidad global entre servidores:

- Matrimonios.
- Besos.
- Abrazos.
- Rachas sociales asociadas.

Una relación entre dos usuarios debe conservar su identidad independientemente del servidor desde el que se utilice la funcionalidad.

No añadir `guild_id` a las claves de identidad de estas relaciones únicamente para convertirlas en entidades multi-tenant.

La presencia de `guild_id` como metadato, contexto de autorización o procedencia de un evento puede ser válida cuando esté justificada.

## Consideraciones

- La identidad global no implica autorización universal para consultar datos privados.
- La identidad global no elimina la necesidad de validar permisos.
- No modificar el contrato de `pair_key` durante esta tarea.
- No asumir que todas las funcionalidades sociales adicionales tienen exactamente la misma semántica.
- Clasificar recuperaciones, bloqueos, preferencias y otras entidades relacionadas durante WRUST-001.
- No inventar reglas sobre exclusividad matrimonial, divorcios, recuperación de rachas o privacidad.

## Consecuencias

- Experiencia social consistente entre servidores.
- Identidades independientes de `guild_id` para relaciones globales.
- Necesidad de pruebas que comprueben la consistencia entre servidores.
- Necesidad de controles adecuados de privacidad y autorización.

## Condiciones de reconsideración

Reconsiderar únicamente ante cambios explícitos de requisitos funcionales aprobados por el propietario.
