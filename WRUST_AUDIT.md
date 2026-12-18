# Auditoría estática de WRust

Fecha: 2026-12-15. Alcance: revisión estática selectiva del repositorio, sin compilación, pruebas, red, análisis de dependencias instaladas ni acceso a producción. Las severidades expresan impacto potencial, no frecuencia medida. Complejidad: S (pequeña), M (media), L (grande); no son plazos. El análisis no certifica ausencia de otros defectos.

## Arquitectura actual

```mermaid
flowchart LR
 D[Discord Gateway y REST] <--> S[Serenity + Poise: proceso Tokio]
 S --> E[Eventos y comandos]
 E --> A[Data: HashMaps y mutex]
 E --> P[SQLx: repositorios]
 P --> DB[(PostgreSQL)]
 S --> J[Tareas de recordatorios]
 J --> A
 J --> P
 E --> I[Reqwest: Spotify, GIF, imágenes]
 I --> X[Servicios externos]
 X --> C[Axum: callback Spotify opcional]
 C --> P
```

Entrada y ciclo de vida en src/main.rs; árbol y framework en src/app.rs y src/discord/commands; eventos en src/discord/events.rs; persistencia en src/persistence; jobs e integraciones separados. Existe separación por carpetas, pero events.rs concentra muchos comportamientos. El Procfile declara un worker.

## Hallazgos

Cada entrada indica evidencia, impacto, solución, complejidad y dependencias. «Riesgo» indica una consecuencia plausible que requiere validación.

1. **Alta — sharding no implementado para la escala objetivo, comprobado.** src/main.rs:104-109,162 usa client.start(), sin configuración explícita de múltiples shards ni reparto entre procesos. Impacto: 100.000 servidores no están respaldados por una estrategia de conexiones, reparto o recuperación. Solución: planificar sharding con la API de la versión fijada, reparto determinista, límites de inicio y observabilidad; validar con Discord y pruebas. L. Depende de observabilidad y pruebas de reconexión.
2. **Alta — estado operativo volátil y por proceso, comprobado.** src/app.rs:56-58,87-89 guarda AFK, recordatorios y borradores en HashMap locales; src/jobs/reminders.rs:8-17 los recorre. Reinicio pierde datos y réplicas no los comparten. Persistir los estados que deban sobrevivir, TTL para los efímeros, claves de ámbito adecuadas y recuperación. M/L. Depende del diseño de datos.
3. **Alta — trabajos sin coordinación ni supervisión, comprobado; duplicación distribuida es riesgo.** src/main.rs:151-159 inicia ambos loops con spawn y descarta sus handles; solo gestiona Ctrl-C para shards. src/discord/events.rs:1563-1577 contiene otro loop. Un fallo puede detener un job silenciosamente y varias réplicas podrían ejecutar el mismo trabajo. Supervisar y propagar fallos, apagado con señales y drenaje; usar asignación o reclamación transaccional e idempotencia cuando se escale. M/L. Depende de persistencia.
4. **Alta — consolidación de datos puede omitir filas, comprobado.** migrations/20261216000000_unify_public.sql:5,47-69 copia columnas comunes con ON CONFLICT DO NOTHING, favoreciendo public; :81-88 reajusta secuencias. Conflictos pueden ocultar divergencias y la migración puede ser costosa o bloquear tablas. Auditar conflictos y esquema real antes de ejecutar, validar recuentos y semántica, ensayar backup/restore y migración en copia aislada. L. Depende de inventario de datos; no se verificó ninguna ejecución real.
5. **Alta — aislamiento por servidor insuficiente en subsistemas concretos, comprobado; impacto depende del producto.** src/persistence/staff.rs:131,251-267,409-421 consulta o elimina por usuario/fecha sin guild_id; :583-594 usa configuración por key global. Si estas funciones se ofrecen a varios servidores, datos y ajustes pueden mezclarse o borrarse entre ellos. Definir explícitamente el ámbito por entidad; añadir guild_id y autorización donde proceda, migrar y probar dos servidores. L. Depende del diseño de datos y de reconciliar datos existentes.
6. **Alta — procesamiento de imágenes síncrono en rutas asíncronas, riesgo sustentado.** src/integrations/images.rs:14-22,103-108,148-182 descarga hasta 8 MiB y decodifica, redimensiona y codifica; el límite comprimido no limita dimensiones descomprimidas. Puede bloquear hilos Tokio o agotar memoria bajo concurrencia. Limitar dimensiones y decodificación, usar spawn_blocking con semáforo y rechazo controlado; medir. M. Depende de pruebas de carga.
7. **Alta — registro de comandos en cada arranque, comprobado.** src/main.rs:124-139 sincroniza antes de iniciar y continúa si falla; src/discord/registration.rs:75-105 contiene rutas de registro y limpieza global. Despliegues múltiples pueden repetir operaciones, producir cambios no deseados o dejar comandos obsoletos. Separar sincronización en una operación de despliegue única, comparar cambios y hacer visible el fallo; revisar específicamente modo guild-only. M. Depende de CI/despliegue.
8. **Alta — límites de tasa distribuidos no demostrados, riesgo.** src/main.rs:93,105 crea dos objetos HTTP Serenity; no se observa coordinación entre procesos. No se ha inspeccionado internamente la implementación de Serenity ni su comportamiento de rate limit. Riesgo de límites agregados, especialmente con múltiples réplicas; evitar suponer que los límites locales coordinan procesos. Medir 429/reintentos y planificar coordinación solo cuando se requiera. M/L. Depende de sharding y carga.
9. **Media — cache e intents amplios, comprobado.** Cargo.toml:23-34 habilita cache en Poise y Serenity; src/discord/mod_file.rs:11-17 solicita GUILD_MEMBERS, MESSAGE_CONTENT y GUILD_MODERATION. Los dos primeros pueden requerir autorización; memoria y volumen dependen de carga. Confirmar necesidades reales y aprobación, eliminar intents injustificados y perfilar el cache. M. Depende del inventario funcional y verificación de Discord.
10. **Media — creación de tareas por evento y contención, riesgo.** src/discord/events.rs:269-270,296-297 crea tareas temporizadas por mensaje; src/app.rs:56-58 usa mutex globales y src/discord/events.rs:247,253 usa unwrap. Grandes ráfagas pueden aumentar tareas/memoria y un mutex envenenado provocar panics adicionales. Medir, acotar concurrencia, preferir colas temporizadas y manejar fallos de bloqueo. M. Depende de métricas.
11. **Media — fallos de servidor callback no afectan al estado de arranque, comprobado.** src/main.rs:187-205 registra errores de bind/serve en una tarea separada; el bot puede seguir sin callback. Iniciar y comprobar listener antes de readiness y supervisar la tarea. M. Depende de health checks.
12. **Media — exposición de datos en logs, riesgo sustentado.** src/app.rs:148-151 registra input de parseo a nivel debug y :194-195 registra error completo; src/app.rs:227-230 registra identificador de usuario. Revisar redacción y retención, evitar argumentos sensibles, probar filtros con datos sintéticos. S/M. Depende de política de privacidad.
13. **Media — tokens Spotify en base de datos, comprobado.** src/persistence/repositories.rs:319-321,340-341 almacena access_token y refresh_token. Compromiso de base o copias expone credenciales de terceros. Restringir permisos y backups, definir cifrado y rotación de claves según amenaza, revocación y retención. M. Depende de gestión de secretos.
14. **Media — seguridad de descargas y redirecciones requiere revisión, riesgo.** src/shared/http.rs:10-13 permite hasta cinco redirecciones y :24-47 limita bytes; verificar validación de destinos en cada salto, DNS y rutas de entrada antes de concluir SSRF. Mantener límites de tamaño, restringir destinos/protocolos según caso y probar redirecciones y direcciones privadas. M. Depende del inventario de URLs.
15. **Media — observabilidad operativa insuficiente, comprobado en archivos inspeccionados.** src/main.rs:47-52 configura tracing fmt; src/main.rs:187-205 expone callback opcional, no se identificó endpoint general de readiness ni métricas de operación. Diagnóstico y detección de shards caídos, latencia, errores, 429, pool y jobs son limitados. Añadir métricas de baja cardinalidad, salud y alertas basadas en objetivos; evitar IDs como etiquetas. M. Sin dependencia fuerte.
16. **Media — pool y capacidad no dimensionados, riesgo.** src/persistence/pool.rs:15-19 configura pool y timeouts; cada réplica añade conexiones. No se conocen presupuesto ni carga reales. Hacer límite configurable, presupuestar conexiones totales, observar espera y saturación, ensayar degradación. S/M. Depende de topología y capacidad PostgreSQL.
17. **Media — consultas y crecimiento de tablas requieren medición, riesgo.** migrations/20261115000000_westbot_baseline.sql:245-246 incluye índice staff por usuario/fecha; migrations/20261216000000_unify_public.sql:141-143 índices honeypot; src/persistence/staff.rs:311 agrega métricas y src/persistence/repositories.rs:201,219 cuenta uso. No se verificaron planes ni cardinalidades. Medir EXPLAIN en datos representativos, retención y vacuums; añadir índices solo con evidencia. M. Depende de datos reales.
18. **Media — cobertura y CI no demostradas, comprobado como límite de evidencia.** tests/ contiene pruebas de staff, relaciones, persistencia y honeypot; src/lib.rs contiene pruebas del árbol de comandos. No se encontró .github ni Dockerfile en el árbol visible; no se ejecutaron pruebas ni se calculó cobertura, y puede existir CI externo. Añadir CI con formato, clippy, pruebas aisladas y migraciones; probar permisos, reconexiones, fallos y reinicios. M. Depende de entorno aislado.
19. **Media — despliegue y apagado incompletos, comprobado.** Procfile:1 solo define worker; src/main.rs:154-165 atiende Ctrl-C y finaliza gateway, sin coordinación explícita de tareas ni SIGTERM. Riesgo de corte de trabajo durante despliegues. Implementar cancelación, SIGTERM en plataformas pertinentes, drenaje y cierre de pool con plazo; documentar despliegue y rollback. M. Depende de supervisión.
20. **Baja — dependencias y builds requieren inventario, comprobado como límite.** Cargo.toml:22-81 declara Serenity/Poise, SQLx, Tokio, Axum, reqwest y bibliotecas de imagen; Serenity usa native TLS y reqwest rustls. Cargo.lock existe, pero no se ha auditado el grafo, licencias, CVEs ni compatibilidad efectiva. Revisar lockfile y deny.toml en CI sin cambios especulativos; medir impacto de features y TLS. S/M. Depende de CI.
21. **Baja — complejidad concentrada en eventos, comprobado.** src/discord/events.rs:1563 contiene jobs además de handlers y supera 1.500 líneas. Aumenta coste de revisión y riesgo de regresión; extraer por dominio gradualmente tras pruebas, sin reescritura. M. Depende de cobertura funcional.
22. **Media — recordatorios pueden perder entrega tras error, revisar semántica.** src/jobs/reminders.rs:60-68 registra error y elimina entrada del mapa; comprobar rutas exactas y política de reintento antes de cambiar. Riesgo de pérdida de notificaciones. Modelar estados, reintentos acotados e idempotencia. M. Depende de persistencia.

Controles existentes: consultas con parámetros en rutas revisadas, por ejemplo src/persistence/relationships.rs:257-270; advisory locks transaccionales en src/persistence/relationships.rs:97-103; consumo atómico de OAuth state en src/persistence/repositories.rs:276-283; límites de descarga y timeouts en src/shared/http.rs:10-47; permisos explícitos en src/discord/commands/moderation.rs:13-14. No se extrapolan estos controles a todas las rutas.

## Evaluación de preparación: 30/100

Valoración conservadora de evidencia estática, no benchmark ni garantía: arquitectura y mantenimiento 6/15; fiabilidad y recuperación 3/20; seguridad y aislamiento 5/20; escala y capacidad 2/20; operación y observabilidad 4/15; pruebas y entrega 2/10. Total 22/100. Puntuación final **22/100**. No significa que el bot no funcione; expresa que no hay evidencia suficiente para producción general o 100.000 servidores. Puntuación parcial por existencia de separación, repositorios, permisos y pruebas, no por ejecución exitosa.

## Arquitectura objetivo

Mantener un único binario Rust modular y PostgreSQL. Introducir shards múltiples primero en un proceso, después grupos de shards en réplicas con asignación explícita y sin solapamientos. Cada instancia conserva cache acotada y estado efímero prescindible; PostgreSQL almacena trabajo y estado durable con ámbito de guild, transacciones, índices medidos y reclamaciones idempotentes. Un rol de proceso o líder ejecuta trabajos compartidos cuando sea necesario, sin crear servicios separados por defecto. Registro de comandos y migraciones se ejecutan una vez por despliegue. Métricas, readiness, supervisión, shutdown y límites de concurrencia se integran en el mismo binario. Diseñar coordinación de REST y arranque según límites reales de Discord y topología observada; no introducir Redis o broker sin evidencia de necesidad.

## Roadmap y aceptación

1. **Fase 0 — inventario y seguridad (S/M).** Definir alcance por servidor, inventariar datos, permisos/intents, despliegue, secretos y migraciones. Aceptación: matriz de entidades y permisos aprobada; conflictos de migración cuantificados en copia; backup y restore ensayados; sin secretos en artefactos revisados.
2. **Fase 1 — lanzamiento controlado (L).** Resolver aislamiento donde aplique, migración segura, estado durable necesario, supervisión, apagado, errores y sincronización de comandos; habilitar métricas mínimas y CI. Aceptación: pruebas aisladas de dos servidores, restart y fallo de DB; migración y rollback ensayados; alertas probadas; checklist de permisos/intents aprobada; sin hallazgos críticos/altos abiertos aplicables.
3. **Fase 2 — capacidad y resiliencia (L).** Limitar imágenes y concurrencia, medir pool, cache, consultas, latencias y 429; ensayar reconexión. Aceptación: objetivos de servicio y presupuesto de recursos definidos por operadores; carga representativa y fallos inyectados cumplen dichos objetivos; planes e índices revisados con datos representativos.
4. **Fase 3 — crecimiento horizontal (L).** Implementar sharding y luego distribución solo cuando las medidas lo justifiquen; coordinar trabajos y gestión REST. Aceptación: sin solapamiento de shards durante despliegue/fallo; trabajos idempotentes; reconexión y reparto verificados; pruebas de crecimiento por etapas y recuperación cumplen objetivos. 100.000 servidores es objetivo de diseño, no capacidad demostrada.

## Antes del lanzamiento

- Resolver aislamiento entre servidores según la semántica aprobada y verificar permisos.
- Ensayar migraciones, integridad, respaldo y restauración; reconciliar conflictos.
- Garantizar recuperación de estado y tareas, apagado seguro y visibilidad de fallos.
- Separar registro de comandos de cada arranque y comprobar readiness.
- Validar intents privilegiados, secretos, retención, callback y límites de entrada.
- Ejecutar CI y pruebas en entornos aislados; definir alertas, SLO y procedimiento de rollback.
- Delimitar capacidad inicial mediante mediciones; no afirmar soporte de 100.000 servidores.

## Puede posponerse

Distribución multinodo, coordinación externa, broker, Redis, microservicios, optimizaciones de índices no justificadas, particionado de tablas y reestructuración amplia de módulos. Sharding debe adelantarse cuando el número de servidores o los requisitos de Discord lo exijan.

## No verificado

No se ejecutaron compilaciones, pruebas, auditorías de vulnerabilidades, benchmarks ni consultas SQL; no se consultaron fuentes externas. Se desconocen configuración de producción, permisos reales, estado de datos, versiones resueltas efectivas, comportamiento interno de Serenity/Poise, CI externo, límites actuales de Discord, métricas y capacidad. La inspección fue selectiva y no demuestra cobertura exhaustiva de todos los handlers, autorizaciones, redirecciones o migraciones. Los riesgos deben validarse antes de aceptar la arquitectura objetivo.


