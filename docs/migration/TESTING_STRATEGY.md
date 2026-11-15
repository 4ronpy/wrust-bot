# Estrategia de validación y pruebas

> **Ubicación autorizada:** este documento pertenece a `/home/aron/Documents/rustbot`.  
> **Referencia funcional:** `/home/aron/Documents/westbot` (solo lectura).  
> **Separación:** no copiar ni mezclar código, historiales, tokens o documentos entre ambos repositorios.

## Principios

- No ejecutar ambos bots con el mismo token.
- Python es referencia estática y, solo en un entorno controlado, oráculo funcional; Rust se prueba primero con mocks.
- Cada prueba referencia uno o más IDs `WB-*`.
- Ninguna prueba usa secretos reales, API externa real o PostgreSQL de producción.

## Niveles

### 1. Estático

- Parsear/compilar Python válido y registrar comandos, aliases, listeners y decoradores.
- Usar como baseline de lectura el código Python del working tree revisado; el módulo `cogs/interacciones.py` parsea actualmente. No sobrescribir cambios no comprometidos sin autorización.
- Validar matriz de intents contra eventos y permisos contra comandos.
- Revisar que cada comando Rust tenga ID, modalidad, argumentos, alias, check, cooldown y respuesta.

### 2. Unitario de dominio

- Juegos con RNG inyectable/semilla de test.
- Pair key independiente del orden, unlock de matrimonio a 15, racha diaria y máximo mensual de recuperación.
- Bloqueo simétrico según contrato del cog.
- Parser Dyno y clasificación de comandos.
- Selección de proveedor GIF y orden de fallback.
- Validación OAuth state, expiración y replay.
- Redacción de secretos y validación SSRF.

### 3. Persistencia

Contra PostgreSQL temporal con el schema fixture aprobado:

- `channel_configs`/`command_usage`: defaults, límites por ventana y registro.
- `staff_*`: conteos, reportes, links lógicos, limpieza y concurrencia.
- matrimonio/besos/abrazos/bloqueos: UPSERT, índices, fechas y transacciones.
- Spotify: tokens, expiry, state atómico y whitelist.
- Migraciones SQLx arriba/abajo solo en entorno de prueba; rollback y backup restore.

### 4. Discord simulado/controlado

Probar en guild de desarrollo con comandos guild:

- Slash y `w.` para cada comando que conserve ambas modalidades.
- Menciones, mensajes DM y comandos contextuales solo donde estén diseñados.
- Embeds: título, descripción, campos, color, footer, imágenes y archivos.
- Buttons/selects/modals: custom ID, usuario autorizado, timeout, defer y ephemeral. Validar expiración/reinicio conforme al Python actual: no hay registro persistente de views; el estado en memoria no se reanuda tras reinicio.
- Permisos de servidor y jerarquía separados de intents.
- `GUILD_MEMBERS` join/remove y `GUILD_MODERATION` ban event.
- `4013`/`4014` con configuración inválida en entorno de integración, sin producción.

### 5. HTTP contractual

Usar servidores/mock fixtures, nunca proveedores reales durante esta fase:

- GIF: 200 válido, status no 200, JSON inválido, URL inválida, timeout, categorías vacías.
- Imágenes: content type incorrecto, tamaño excedido, redirect, host privado, timeout.
- Spotify: auth code, refresh, 401, 403, 404, 429 con `Retry-After`, 5xx y payload incompleto.
- Verificar método, path, query, headers, body, timeout y fallback.

### 6. Jobs y concurrencia

- Fake clock para reminder cada 30 min y expiración a 2 h.
- CancellationToken y SIGTERM simulado.
- Una sola ejecución por reminder/state.
- Semáforo Spotify y pool SQL bajo concurrencia.
- Reinicio con componentes temporales: estado no reanudado, callback expirado/no reconocido con respuesta segura; no crear persistencia nueva como supuesto de paridad.

## Criterio objetivo de migración

Una fila `WB-*` solo puede pasar de `NOT_STARTED` cuando:

1. Su código compila y está registrado en la modalidad requerida.
2. Tiene tests unitarios y de error pertinentes.
3. Tiene prueba de integración Discord o fixture equivalente para respuesta/components.
4. Si usa persistencia, tiene comparación antes/después sin pérdida; si Python usa solo estado temporal/memoria, documenta y prueba esa semántica sin inventar persistencia.
5. Tiene permiso, cooldown, alias, intent y dependencia documentados.
6. No expone secretos ni permite SSRF/replay/acción fuera de jerarquía.
7. La prueba pasa dos veces consecutivas y deja evidencia reproducible.

## Métricas de aceptación

- 100% de comandos WestBot del inventario con snapshot de registro.
- 100% de los 42 IDs clasificados; las filas sociales requieren pruebas runtime aunque el baseline fuente parsea.
- 0 diferencias no justificadas en embeds/componentes.
- 0 fallos de autorización en matriz de permisos.
- 0 tokens/secretos en logs y artefactos.
- 0 migraciones ejecutadas contra producción durante pruebas.
- Recuperación/rollback de backup verificado antes de transición.