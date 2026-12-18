# Despliegue de WRust

## Current deployment

Información conocida y proporcionada por el propietario:

- Hosting: Heroku.
- Dyno: Basic.
- Tipo de proceso: worker.
- Comando observado: `./target/release/rustbot`.
- Base de datos: Heroku Postgres.
- Plan PostgreSQL: Essential 0.
- Coste mensual estimado observado: 12 USD.

Pendiente de verificación: región, buildpack, pipeline, versión de PostgreSQL, almacenamiento, límites de conexiones, configuración de red, política de backups, variables de entorno y métricas reales. No inventar estos datos.

## Deployment requirements

Objetivos futuros:

- Despliegues reproducibles.
- Migraciones controladas y ejecutadas explícitamente.
- Apagado ordenado del worker.
- Supervisión de procesos.
- Verificación posterior al despliegue.
- Rollback documentado y probado.
- Backups y restauración comprobada en entorno aislado.
- Entornos separados cuando sean necesarios.

## Scaling policy

- Mantener Heroku mientras sea suficiente según evidencia real.
- No aumentar recursos sin evidencia de necesidad.
- No migrar de hosting sin evaluación y aprobación.
- No ejecutar múltiples workers del bot sin verificar asignación exclusiva de shards y coordinación de tareas compartidas.
- No asumir que Docker es obligatorio para el despliegue; evaluarlo solo si aporta valor concreto.

No realizar despliegues como parte de WRUST-000.
