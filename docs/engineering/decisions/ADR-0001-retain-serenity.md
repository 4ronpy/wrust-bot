# ADR-0001 — Retener Serenity y Poise

## Metadata

- Identificador: ADR-0001.
- Título: Retener Serenity y Poise.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-15.
- Approved by: Project Owner.
- Approval date: 2026-12-15.
- Approval: Explicitly accepted by the project owner.

## Contexto

El stack actual incluye Serenity y Poise para gateway, REST y despacho de comandos. La auditoría inicial es estática y no demuestra que Serenity sea el cuello de botella.

## Problema

Decidir si conviene migrar el framework de Discord antes de estabilizar persistencia, aislamiento, supervisión y operaciones.

## Decisión propuesta

Mantener Serenity y Poise durante las fases iniciales de estabilización.

## Alternativas

- Migrar a Twilight.
- Implementar una capa propia sobre REST y Gateway.

## Justificación

Migrar ahora no resolvería automáticamente los problemas de persistencia, aislamiento y supervisión identificados. La auditoría no aporta evidencia de ejecución que justifique el coste y riesgo de una migración.

## Consecuencias positivas

- Continuidad del código existente.
- Menor riesgo operativo a corto plazo.
- Foco en problemas con evidencia documentada.

## Consecuencias negativas

- Puede mantenerse una limitación desconocida del framework.
- La migración futura puede ser más costosa si el proyecto crece mucho antes de abordarla.

## Condiciones de reconsideración

Reconsiderar cuando benchmarks, limitaciones técnicas comprobadas o necesidades arquitectónicas concretas lo justifiquen y exista una nueva ADR aprobada.
