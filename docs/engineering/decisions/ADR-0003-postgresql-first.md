# ADR-0003 — PostgreSQL como fuente de verdad

## Metadata

- Identificador: ADR-0003.
- Título: PostgreSQL primero para estado durable.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-15.
- Approved by: Project Owner.
- Approval date: 2026-12-15.
- Approval: Explicitly accepted by the project owner.

## Contexto

PostgreSQL ya forma parte del stack mediante Heroku Postgres y SQLx. Existen datos durablemente persistidos y estado operativo que podría ser prescindible.

## Problema

Seleccionar la estrategia inicial de persistencia y coordinación sin introducir infraestructura innecesaria.

## Decisión propuesta

Utilizar PostgreSQL como fuente principal de verdad para estado durable y mantener caché local acotada para estado prescindible.

## Alternativas

- Redis como requisito inicial.
- Broker de mensajes como requisito inicial.
- Sistemas de persistencia adicionales desde el inicio.

## Justificación

PostgreSQL permite transacciones, restricciones y mecanismos de coordinación apropiados para muchas necesidades iniciales. Introducir sistemas adicionales sin evidencia aumentaría complejidad y coste.

## Consecuencias positivas

- Una sola fuente de verdad para datos durables.
- Integridad transaccional disponible desde el inicio.
- Menos componentes operativos.

## Consecuencias negativas

- Algunas necesidades de caché o coordinación pueden resolverse de forma menos especializada.
- Future escalabilidad puede requerir evaluación adicional.

## Condiciones de reconsideración

Reconsiderar cuando exista evidencia de cuellos de botella, requisitos de latencia o coordinación no cubiertos por PostgreSQL, con una nueva ADR aprobada.
