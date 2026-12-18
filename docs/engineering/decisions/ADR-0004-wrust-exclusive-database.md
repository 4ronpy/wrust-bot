# ADR-0004 — WRust-exclusive PostgreSQL database and public schema

## Metadata

- Identificador: ADR-0004.
- Título: WRust-exclusive PostgreSQL database and public schema.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-15.
- Fecha de aprobación: 2026-12-15.
- Approved by: Project Owner.
- Approval: Explicitly confirmed by the project owner.

## Contexto

Históricamente existió una arquitectura con WestBot en Python y WRust en Rust, utilizando schemas `bot1`, `bot2` y `shared`. El propietario ha confirmado que WestBot está retirado, que solo WRust utiliza la base de datos y que el schema actual es `public`.

La documentación de WestBot sigue siendo útil como referencia histórica, pero ya no condiciona la arquitectura futura de WRust.

## Decisión

- WRust es la única aplicación propietaria de los datos del bot.
- Utilizar `public` como schema objetivo.
- No mantener compatibilidad operativa con WestBot como requisito de nuevas implementaciones.
- Preservar la documentación histórica.
- Mantener el historial de migraciones.
- No asumir que los schemas históricos están físicamente eliminados.

## Alternativas

- Mantener compatibilidad activa con WestBot.
- Mantener schemas independientes para cada aplicación.
- Crear schemas independientes por servidor de Discord.

Estas alternativas no forman parte de la arquitectura objetivo actual.

## Consecuencias

- Menor complejidad de compatibilidad entre aplicaciones.
- Menor complejidad operativa.
- Posibilidad de evolucionar los contratos de datos exclusivamente para WRust.
- Necesidad de verificar las migraciones y posibles datos históricos antes de realizar operaciones destructivas.

## Restricciones

Esta ADR no autoriza:

- Eliminar schemas.
- Eliminar tablas.
- Eliminar registros.
- Modificar migraciones históricas.
- Ejecutar migraciones.
- Eliminar código relacionado con WestBot.
- Acceder a producción.

## Condiciones de reconsideración

Reconsiderar si se introduce una nueva aplicación que deba compartir contratos de datos con WRust o si existen requisitos técnicos comprobados que justifiquen otro diseño.
