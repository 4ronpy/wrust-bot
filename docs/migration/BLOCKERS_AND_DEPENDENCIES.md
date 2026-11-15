# Bloqueadores y dependencias — Fase 3

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

Alcance exclusivo: WestBot. No se incluyen Cheese Studio ni sus tablas/comandos.

## Resumen de estados

| Bloqueador | Estado | ¿Impide comenzar Fase 4? |
|---|---|---|
| Error de sintaxis de interacciones | Corregido; baseline Git y árbol actual parsean | No; runtime y paridad aún requieren pruebas |
| Schema PostgreSQL real | Código catalogado; base real no verificada | Sí para migraciones/datos; no para scaffolding sin DB |
| Paridad de 42 filas | Delimitada y con criterios en `WESTBOT_PARITY.md` | No, salvo módulos bloqueados |
| Intents | Diseño confirmado; estado Portal desconocido | Sí para validación real, no para diseño |
| Contratos externos | Contratos fuente documentados; disponibilidad/rate limits no probados | No para adaptadores simulados; sí para pruebas de integración |
| Toolchain/build Rust | **Resuelto por traslado.** La implementación Rust está en `/home/aron/Documents/rustbot`; el repositorio Python ya no contiene artefactos Rust. `cargo fmt`, `cargo check`, `cargo clippy` y `cargo test` se ejecutaron en el repositorio correcto. | No |

## 1. Interacciones sociales

- **Estado:** corregido en el árbol de trabajo.
- **Evidencia:** `cogs/interacciones.py` parsea correctamente, conserva 1.622 líneas, 30 declaraciones de comando y las clases `HugView`, `KissView`, `BlocklistView` e `Interacciones`, incluyendo callbacks de aceptación/rechazo y acceso a stores. Se eliminó únicamente el texto de privacidad concatenado al import de `get_anime_gif`.
- **Funcionalidades afectadas:** WB-014–WB-018: bloqueos, acciones sociales y GIFs.
- **Impacto:** el bloqueo de parseo está resuelto; la disponibilidad de APIs y el comportamiento runtime siguen sin verificarse.
- **Acción:** usar el archivo corregido como baseline estático y ejecutar pruebas controladas en una fase posterior.
- **Inicio:** no impide comenzar implementación Rust, sujeto a los bloqueadores de PostgreSQL, aislamiento y despliegue.

La versión de Git demuestra implementación fuente, no ejecución exitosa ni disponibilidad de APIs. La existencia de 30 decoradores no basta para declarar paridad.

## 2. PostgreSQL

- **Estado:** esquema declarado por código catalogado en `docs/architecture/DATA_DESIGN.md`; schema efectivo pendiente.
- **Evidencia:** `CREATE TABLE`, `ALTER TABLE`, índices y consultas de `channel_config`, `staff_metrics`, stores de matrimonio/besos/abrazos/bloqueos y Spotify.
- **Impacto:** SQLx `query!` y migraciones necesitan tipos/columnas reales; una diferencia histórica puede causar pérdida o fallo de arranque.
- **Acción:** obtener dump/schema aprobado, comparar columnas, constraints, índices, extensiones, permisos, filas y zona horaria; generar migraciones solo después de esa comparación.
- **Inicio:** sí impide migrar datos y ejecutar migraciones; no impide diseñar modelos/repositorios.

No se verificaron filas, triggers, FK, grants ni índices adicionales porque hacerlo requeriría conectarse a PostgreSQL, operación prohibida.

## 3. Matriz de paridad

- **Estado:** 42 IDs delimitados en `docs/migration/WESTBOT_PARITY_WESTBOT_PORT.md`, todos `NOT_STARTED`.
- **Evidencia:** cada fila tiene fuente/área; los criterios de aceptación están definidos en la documentación de arquitectura previa y se concretan en `TESTING_STRATEGY.md`.
- **Impacto:** permite implementar por lotes sin mezclar Cheese Studio.
- **Acción:** conservar los IDs, añadir evidencia de prueba por cada implementación y no marcar una fila por existencia de un decorador.
- **Inicio:** no impide comenzar módulos no dependientes; WB-014–WB-018 requieren baseline seleccionado y WB-038 requiere schema real.

Clasificación de auditoría estática:

- 42 funcionalidades en alcance.
- 42 con implementación fuente parseable y recuperable desde el repositorio.
- 5 (WB-014–WB-018) ya no están bloqueadas por sintaxis, pero siguen sin verificación runtime.
- 0 verificadas en ejecución de bot, porque esta fase no permite iniciar Python ni llamar APIs.

## 4. Intents

- **Estado:** diseño confirmado; configuración efectiva del Portal pendiente.
- **Evidencia:** `INTENTS_AUDIT.md` y código WestBot: `on_message`, `on_member_join`, `on_member_remove`, `on_member_ban`, prefijo `w.` y tracking Dyno.
- **Impacto:** retirar `MESSAGE_CONTENT` rompe prefijo general y lectura de Dyno/staff; retirar `GUILD_MEMBERS` rompe bienvenida/despedida; `GUILD_PRESENCES` no es necesario.
- **Acción:** en Fase 4 declarar bits explícitos y probar con Portal previamente configurado; documentar justificación de los privilegiados.
- **Inicio:** no impide código de dominio; impide pruebas Gateway hasta conocer Portal.

Permisos como `MANAGE_MESSAGES`, `MODERATE_MEMBERS` y `BAN_MEMBERS` son independientes de intents y deben probarse por separado.

## 5. Integraciones

- **Estado:** contratos estáticos documentados; disponibilidad, respuestas actuales y límites de proveedor pendientes.
- **Evidencia:** URLs, métodos, parámetros, headers, JSON, timeouts, cache y fallbacks de `utils/nekosapi_handler.py` y `cogs/spotify.py`; descargas de Discord CDN en diversión/social/staff.
- **Impacto:** cambios de proveedor o respuestas no modeladas pueden alterar hasta 27 comandos de acción social y sus embeds/fallbacks.
- **Acción:** implementar clientes con mocks/fixtures primero; después contract tests controlados fuera de este repositorio y sin usar secretos en pruebas.
- **Inicio:** no impide interfaces ni tests unitarios; sí impide afirmar compatibilidad externa final.

## Dependencias entre módulos

`config` → `PgPool/AppState` → repositorios e integraciones → respuestas Discord → comandos → jobs. Spotify depende además del callback Axum y OAuth state. Staff depende de `MESSAGE_CONTENT`, tablas de métricas y estados de recordatorio. Interacciones dependen de stores de pareja, bloqueo y cliente GIF.

## Estado de la primera vertical

**Implementación Rust trasladada a `/home/aron/Documents/rustbot`.** El paquete `rustbot` compila y pasa pruebas; el repositorio Python quedó libre de código Rust. Persisten bloqueadores de schema/alcance, validación real de Discord/Spotify y datos vivos.

Esta tabla histórica queda complementada por `docs/migration/MIGRATION_BLOCKERS.md` y el dictamen independiente `docs/audit/ARCHITECTURE_REVIEW.md`; el registro Slash Python no está confirmado porque el entrypoint no muestra `tree.sync()`.

## 6. Comprobaciones que debe realizar el usuario en Developer Portal

Sin acceso al Portal no se puede afirmar ningún estado. Confirmar:

1. Toggle y estado de aprobación de `MESSAGE_CONTENT`.
2. Toggle y estado de aprobación de `GUILD_MEMBERS`.
3. Que `GUILD_PRESENCES` esté desactivado o, si aparece activo, justificar por qué; el código actual no lo necesita.
4. Que el código futuro solicite `GUILDS`, `GUILD_MESSAGES`, `DIRECT_MESSAGES` y `GUILD_MODERATION` según el diseño, y que no se confundan con permisos.
5. Estado de verificación/revisión de la aplicación y cualquier rechazo o solicitud previa.
6. Número de usuarios únicos accesibles y si se aproxima o supera el umbral vigente de 10.000.
7. Notificaciones de revisión anual o ventana de 90 días, si Discord las muestra.

El usuario debe aportar únicamente capturas o una descripción redactada del estado; nunca tokens, cookies ni credenciales.

## 7. Entorno mínimo pendiente

Para pruebas de Fase 4 se requiere una aplicación Discord separada, token de pruebas, guild privado, PostgreSQL independiente, variables de entorno separadas, datos sintéticos y credenciales externas de prueba cuando el proveedor lo permita. Este agente no crea ninguno de esos recursos.