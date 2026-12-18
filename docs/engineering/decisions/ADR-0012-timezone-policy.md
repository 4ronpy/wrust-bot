# ADR-0012 — Timezone policy

## Metadata

- Identificador: ADR-0012.
- Título: Timezone policy.
- Estado: ACCEPTED.
- Fecha de aprobación: 2026-12-16.
- Approved by: Project Owner.
- Approval: Explicitly accepted by the project owner.
- Relacionada con: OWN-006, DATA-014.

## Contexto

WRUST-001 observó dos bases de fecha distintas: las métricas de staff usan `Utc::now().date_naive()` y las rachas sociales usan una fecha fija UTC-5 (`bogota_date()` en `src/persistence/relationships.rs`). No existía una política aprobada.

## Decisión

- UTC es la referencia interna para instantes temporales.
- La zona horaria es configurable por servidor para las métricas de staff.
- UTC es la referencia para las rachas sociales globales.
- Cambiar la zona horaria de un servidor no altera la identidad temporal global de las rachas.

## Propuestas técnicas

- Utilizar identificadores de zona horaria IANA.
- Considerar cambios de horario de verano.
- Distinguir instantes absolutos de fechas locales.

## Pendiente

- Zona horaria predeterminada.
- Efecto de cambiar la zona horaria en métricas ya registradas.
- Interpretación de registros históricos.
- Migración de fechas existentes.
- Compatibilidad con las ventanas de rachas actuales.

No reinterpretar automáticamente timestamps históricos como UTC. No implementar cambios de zona que alteren la identidad global de las rachas.

## Consecuencias

- Separa claramente tiempo absoluto y agrupación local.
- Evita que la configuración de un servidor modifique datos sociales globales.
- Requiere decisiones técnicas adicionales antes de implementar.

## Condiciones de reconsideración

Solo mediante decisión explícita del propietario; cualquier cambio que permita que un servidor altere la identidad temporal global requiere revisión arquitectónica.
