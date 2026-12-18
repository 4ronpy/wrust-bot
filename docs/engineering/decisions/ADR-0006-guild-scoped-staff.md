# ADR-0006 — Guild-scoped staff system

## Metadata

- Identificador: ADR-0006.
- Título: Guild-scoped staff system.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-15.
- Fecha de aprobación: 2026-12-15.
- Approved by: Project Owner.
- Approval: Explicitly confirmed by the project owner.

## Decisión

El sistema de staff debe mantener aislamiento lógico por servidor.

Cada servidor debe disponer de sus propias configuraciones, estadísticas y operaciones de staff.

Un mismo usuario puede tener información de staff diferente en múltiples servidores.

## Requisitos de comportamiento

- Las configuraciones de staff deben pertenecer al servidor correspondiente.
- Las métricas individuales deben pertenecer al usuario dentro del servidor correspondiente.
- Las consultas deben respetar el ámbito del servidor.
- Las actualizaciones deben respetar el ámbito del servidor.
- Las eliminaciones y reinicios deben respetar el ámbito del servidor.
- Las operaciones administrativas deben validar autorización dentro del servidor correspondiente.
- Las agregaciones no deben mezclar información de diferentes servidores salvo que exista una funcionalidad global expresamente autorizada.

## Ejemplo de aceptación

Un usuario tiene 20 horas de staff en el Servidor A y 10 horas en el Servidor B.

- Consultar el Servidor A debe devolver 20 horas.
- Consultar el Servidor B debe devolver 10 horas.
- Reiniciar las estadísticas del Servidor A no debe modificar las estadísticas del Servidor B.

Estos son escenarios propuestos, no pruebas ejecutadas.

## Consideraciones

- No determinar todavía la clave primaria física de cada tabla.
- No añadir columnas indiscriminadamente.
- No modificar SQL.
- No modificar migraciones.
- No asignar automáticamente `guild_id` a registros históricos cuya procedencia sea desconocida.
- WRUST-001 determinará las discrepancias entre el comportamiento actual y esta decisión.

## Condiciones de reconsideración

Cualquier funcionalidad de staff global deberá contar con aprobación explícita y no podrá debilitar el aislamiento entre servidores.
