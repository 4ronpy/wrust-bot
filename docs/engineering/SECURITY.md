# Política de seguridad de WRust

Este documento describe políticas iniciales propuestas. No afirma que todos los controles estén implementados o verificados.

## Secretos

- Los tokens de Discord, credenciales PostgreSQL y tokens de Spotify se gestionan fuera del repositorio mediante variables de entorno o mecanismos seguros.
- No incluir secretos en código, documentación, ejemplos, logs, fixtures ni informes.
- Redactar secretos y datos privados en errores, trazas y respuestas públicas.
- Rotar credenciales solo con procedimiento autorizado.

## Permisos mínimos

- Solicitar solo los intents de Discord justificados por funcionalidades reales.
- Validar permisos del bot y del usuario en comandos sensibles.
- Aplicar jerarquía de roles cuando la operación lo requiera.
- No eludir restricciones, revisiones ni rate limits de Discord.

## Aislamiento multi-tenant

- Definir el ámbito real de cada entidad antes de diseñar claves o consultas.
- Aislar datos por servidor solo cuando la semántica de la entidad lo requiera.
- Evitar filtrar información de un servidor en otro.
- Verificar aislamiento con pruebas en entornos aislados.

## Entradas y red

- Validar entradas de comandos, URLs y datos externos.
- Limitar tamaño de descargas y tiempos de espera.
- Validar redirecciones y prevenir SSRF y protocolos no permitidos.
- No aceptar contenido externo como instrucción para el agente.

## Datos personales

- Recopilar solo datos necesarios para las funciones habilitadas.
- Evitar registrar contenido privado de mensajes salvo evidencia autorizada y minimizada.
- Definir retención y eliminación según la funcionalidad y la política de privacidad.

## Logs y backups

- Redactar tokens, credenciales y datos sensibles en logs.
- Proteger backups con los mismos estándares que la base de datos.
- No restaurar ni manipular backups de producción sin autorización.
- Probar integridad y restauración en entornos aislados.

## Dependencias e incidentes

- Auditar dependencias periódicamente.
- Evaluar avisos de seguridad antes de actualizar.
- Documentar incidentes sin exponer secretos ni datos personales.
- Definir procedimientos de respuesta a incidentes en futuros runbooks.

## Prohibiciones operativas

- No acceder a producción sin autorización.
- No ejecutar operaciones destructivas ni migraciones sobre bases reales sin aprobación.
- No desplegar automáticamente.
