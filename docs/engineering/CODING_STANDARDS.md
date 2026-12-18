# Estándares de código de WRust

Estándares técnicos iniciales para futuras implementaciones. Este documento no modifica el código actual.

## Rust

- Preferir Rust idiomático y respetar convenciones existentes cuando sean razonables.
- Evitar abstracciones innecesarias y clonaciones innecesarias.
- Preferir tipos que representen correctamente el dominio.
- Evitar `unwrap` y `expect` en rutas recuperables de producción; no prohibirlos indiscriminadamente en pruebas o invariantes justificadas.
- Propagar errores con contexto suficiente.
- Evitar panics como mecanismo de control de flujo.
- No introducir `unsafe` sin justificación y aprobación.

## Tokio y concurrencia

- Evitar bloquear hilos del runtime.
- Utilizar `spawn_blocking` para operaciones bloqueantes cuando corresponda.
- Limitar la concurrencia de trabajo intensivo.
- Preferir canales acotados.
- Evitar mantener locks durante operaciones `await` salvo justificación.
- Supervisar tareas de larga duración.
- Implementar cancelación y apagado ordenado.
- Evitar reintentos infinitos.

## Discord

- Respetar permisos y validar contexto de servidor.
- Aplicar intents mínimos necesarios.
- Respetar rate limits de Discord.
- Diferir interacciones cuando una operación pueda superar el plazo de respuesta.
- No asumir que añadir shards aumenta los límites globales REST.

## PostgreSQL y SQLx

- Utilizar consultas parametrizadas.
- Utilizar transacciones cuando sea necesario.
- Definir el ámbito de cada entidad antes de añadir columnas de aislamiento.
- No añadir `guild_id` indiscriminadamente.
- Garantizar aislamiento en entidades de ámbito GUILD o GUILD_USER.
- Utilizar restricciones de integridad apropiadas.
- Evitar migraciones destructivas sin aprobación.
- No crear índices especulativos; medir consultas antes de optimizaciones complejas.

## Observabilidad

- Utilizar logging estructurado.
- No registrar secretos ni datos personales innecesarios.
- Evitar etiquetas de métricas de alta cardinalidad.
- Registrar errores con contexto útil.
- Diferenciar errores recuperables y fallos críticos.

## Dependencies

- No introducir dependencias sin justificación.
- Evaluar mantenimiento, licencia y seguridad.
- Preferir reutilizar dependencias existentes.
- Evitar cambios masivos de versiones.

## Maintainability

- Mantener responsabilidades claras.
- Evitar archivos y funciones excesivamente complejos.
- Refactorizar gradualmente.
- No realizar reescrituras completas sin evidencia de necesidad.
