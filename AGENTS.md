# Instrucciones permanentes para agentes — RustBot

## Identidad y alcance

- Este proyecto es **RustBot**, un bot de Discord implementado en Rust.
- Es **independiente** de WestBot (Python). Ambos viven en repositorios Git separados.
- RustBot es la implementación progresiva del segundo bot de Discord.
- WestBot, Cheese Studio y sus funcionalidades exclusivas están fuera de alcance.
- No se asume que funcionalidades de Cheese Studio deban reimplementarse en RustBot.

## Arquitectura aprobada

- **Lenguaje:** Rust stable.
- **Framework Discord:** Serenity + Poise.
- **Runtime:** Tokio.
- **HTTP:** Reqwest.
- **Serialización:** Serde/serde_json.
- **Persistencia:** SQLx con driver PostgreSQL, migraciones versionadas.
- **Callback web (si aplica):** Axum únicamente para Spotify/health. Spotify es exclusivo de WestBot salvo decisión explícita.
- **Logs/errores:** Tracing + tracing-subscriber; thiserror en dominios, anyhow en frontera.
- **Buildpack Heroku:** `emk/rust` (sin buildpack Python).

## Base de datos

- RustBot trabaja sobre una única base PostgreSQL disponible para el proyecto.
- Todas las tablas de RustBot pertenecen al schema `public` (calificadas explícitamente como `public.*` en Rust).
- No existe separación de datos entre bots ni schemas `bot1`/`bot2`/`shared`.
- La migración `20261216000000_unify_public.sql` consolida en `public` las tablas de instalaciones anteriores que estuvieran en `bot2` o `shared`.
- No crear dependencias entre repositorios mediante rutas locales, symlinks ni submódulos.

## Reglas de desarrollo

- Mantener cambios pequeños, revisables y limitados a la tarea asignada.
- No realizar refactorizaciones ajenas, eliminar archivos ni cambiar configuraciones sin justificación.
- No fijar ni cambiar versiones o dependencias sin verificar compatibilidad.
- No migrar funcionalidades de Cheese Studio.
- No modificar WestBot ni su código Python.

## Discord e intents

- Solicitar solo intents justificados por dependencias reales.
- `GUILD_PRESENCES` no está justificado actualmente.
- `GUILD_MODERATION` solo si se implementan eventos de ban/warn.
- `MESSAGE_CONTENT` solo si se implementa prefijo o listeners de contenido.
- No eludir restricciones, revisiones, rate limits ni requisitos de Discord.

## Seguridad

- Nunca incluir tokens, contraseñas, claves API, refresh tokens ni credenciales en código, documentación, ejemplos o logs.
- Usar variables de entorno o mecanismos seguros de configuración.
- Redactar secretos y datos privados en errores, trazas y fixtures.
- Validar URLs y descargas; prevenir SSRF, límites excesivos y protocolos no permitidos.
- Usar consultas parametrizadas; mantener SQL en la capa de persistencia.
- Aplicar autorización, permisos y jerarquía de roles en comandos sensibles.

## PostgreSQL

- PostgreSQL es la persistencia principal; SQLx gestiona migraciones versionadas.
- Verificar el schema real antes de crear migraciones.
- No inventar columnas, tipos, constraints, índices, triggers, secuencias, relaciones o permisos.
- No modificar producción durante auditorías o planificación.
- Probar integridad, compatibilidad, backup, restore y rollback en una base aislada.
- Calificar tablas explícitamente en queries Rust (`shared.marriage_state`, `bot2.mi_tabla`).

## Calidad y pruebas

- Priorizar corrección, seguridad y paridad sobre velocidad.
- Usar pruebas unitarias, integración, persistencia, componentes, intents y paridad según el módulo.
- Verificar errores, límites, permisos, cooldowns, aliases y reinicios.
- No declarar una tarea completada sin ejecutar las verificaciones disponibles.
- Informar qué pruebas no se ejecutaron y el motivo; nunca inventar resultados.
- No usar APIs externas reales, PostgreSQL de producción ni el mismo token para dos procesos en pruebas.

## Git

- RustBot tiene su propio repositorio Git independiente.
- No mezclar historiales ni reutilizar el repositorio de WestBot.
- No hacer commits automáticamente salvo instrucción explícita.
- Asegurar que `.gitignore` excluye `target/`, `.env`, credenciales, binarios y archivos temporales.

## Forma de trabajo

1. Revisar alcance, instrucciones y estado del repositorio.
2. Identificar archivos afectados y cambios previos; no sobrescribir trabajo ajeno.
3. Comprender módulo, dependencias y criterios de paridad antes de implementar.
4. Presentar cambios acotados y verificables.
5. Ejecutar pruebas y revisiones apropiadas.
6. Informar archivos modificados, evidencia, limitaciones y riesgos.
7. Solicitar aprobación ante decisiones arquitectónicas importantes o riesgos irresueltos.

## Documentación de referencia

- `docs/architecture/RUST_STRUCTURE.md`
- `docs/architecture/TECHNICAL_DECISIONS.md`
- `docs/architecture/DISCORD_DESIGN.md`
- `docs/architecture/INTEGRATIONS_DESIGN.md`
- `docs/architecture/INTENTS_AUDIT.md`
- `docs/database/DATA_ISOLATION_AUDIT.md`
- `docs/database/SQLX_MIGRATION_DESIGN.md`
- `docs/PROJECT_RELATIONSHIP.md`
