# Integraciones externas

No se ejecutaron llamadas HTTP. Este inventario procede únicamente de URLs y código fuente.

## Discord API / CDN

Es la integración principal: Gateway y REST mediante `discord.py`. Se usan mensajes, embeds, archivos, moderación, canales/roles, miembros, presencia propia, botones, select menus y modales. Se descargan avatares/adjuntos y un conjunto estático de imágenes/GIFs alojado en `cdn.discordapp.com`/`media.discordapp.net`; son assets, no APIs JSON. Errores se manejan principalmente con excepciones Discord.py y mensajes de fallback.

## GIFs

### OtakuGIFs

- Base: `https://api.otakugifs.xyz/gif`.
- `GET /gif/allreactions`: descubre reacciones; respuesta esperada `{ "reactions": [...] }`; resultado se guarda en caché de proceso.
- `GET /gif?reaction=<tipo>&format=gif`: espera `{ "url": "https://..." }`.
- Header `User-Agent` identificador del bot y `Accept: application/json`.
- Timeout total 6 s, conexión 3 s, lectura 5 s. Solo status 200 y JSON objeto; errores retornan `None`.

### Nekos.best

- Base: `https://nekos.best/api/v2`.
- `GET /endpoints`: descubre categorías y las guarda en caché de proceso.
- `GET /{category}?amount=5`: espera `{ "results": [{ "url": "..." }] }`; se elige un resultado aleatorio.
- Mismos headers/timeouts y tratamiento genérico de errores.

### waifu.pics (compatibilidad legada)

- `GET https://api.waifu.pics/sfw/{reaction}` para categorías exclusivas (`cringe`, `bonk`, `yeet`, `glomp`, `kill`, `awoo`).
- Espera `{ "url": "...gif" }`; se descarta si no termina en `.gif`.

### Tenor y assets estáticos

`utils/nekosapi_handler.py` conserva URLs GIF estáticas de `media1.tenor.com` como fallback por reacción. Otros cogs incluyen una URL de Tenor para fondos/GIF y varias URLs de imágenes de Discord. No se encontró en los cogs inspeccionados una llamada activa al endpoint JSON de Tenor; las variables `TENOR_API_KEY*` aparecen configuradas pero su uso efectivo debe verificarse.

Orden: OtakuGIFs/Nekos.best cuando soportan la categoría (orden aleatorio si ambos), luego waifu.pics para categorías legadas, finalmente GIF estático. No hay rate-limit/backoff explícito; el caché solo cubre categorías, no URLs de reacción.

## Imágenes y bienvenida

- `cogs/diversion.py` y `cogs/social.py`: `aiohttp GET` de avatares y fondos; leen bytes y procesan con Pillow. Se comprueba principalmente status/errores mediante `try/except`.
- `cogs_bot2/bienvenida.py`: `aiohttp GET` a una URL proporcionada por administrador, timeout 30 s, valida status y `Content-Type` de imagen, guarda localmente. El avatar se obtiene de Discord.
- `message_builder.py` (legado): `aiohttp GET avatar_url`, timeout 10 s, genera PNG temporal con Pillow y lo borra después en el caller.
- No hay proveedor externo específico de imágenes aparte de URLs de usuario, Discord CDN, DuckDuckGo proxy de imagen y assets estáticos.

## Spotify Web API

Configurado en `cogs/spotify.py`.

### OAuth

- Base cuentas: `https://accounts.spotify.com`.
- `GET /authorize`: parámetros `client_id`, `response_type=code`, `redirect_uri`, scopes de reproducción, `state`, `show_dialog=true`; state aleatorio expira en 180 s y se persiste.
- `POST /api/token`: `application/x-www-form-urlencoded`, `Authorization: Basic base64(client_id:client_secret)`, datos de authorization code/refresh según el flujo.
- `SPOTIFY_REDIRECT_URI`, client id/secret y timeout provienen del entorno; no se muestran valores.
- Callback HTTP local opcional: `GET /health` y ruta derivada del redirect URI, solo con `SPOTIFY_ENABLE_WEB=1` y dyno web.

### API de reproducción

- Base: `https://api.spotify.com/v1`.
- Se observan `GET /search?q=<query>&type=track&limit=5`, `PUT /me/player/play`, `PUT /me/player/pause`, `POST /me/player/next`, `POST /me/player/previous`, `PUT /me/player/volume?volume_percent=<0..100>`, además de endpoints para estado, cola, playlist, shuffle y repeat en las funciones restantes.
- Header Bearer con access token; refresh cuando expira según el store/cliente.
- Semáforo de concurrencia configurable (`SPOTIFY_MAX_CONCURRENCY`, default de código 3); timeout configurable. Caché de búsquedas en memoria con TTL configurable, por defecto 30 s. Auto-borrado de mensajes configurable.
- Errores HTTP se convierten en embeds; caso de token/estado no conectado se informa al usuario. Rate limits de Spotify no tienen backoff explícito verificado: debe probarse `429` y `Retry-After` en diseño.

## Instagram y enlaces

`social.py` no consulta Instagram: construye un enlace `https://instagram.com/{username}` en un embed. No hay autenticación ni API de Instagram.

## Base de datos externa

PostgreSQL vía psycopg2 usando `DATABASE_URL`, normalizando `postgres://` a `postgresql://` y forzando `sslmode=require`; pool global 2–10. Las operaciones son SQL parametrizadas en stores. `data/*.db` son SQLite existentes, pero el código de `utils/db.py` actualmente exige `DATABASE_URL`, por lo que la afirmación de fallback SQLite no está verificada en el runtime actual.

## Riesgos de integraciones

- Proveedores GIF sin versionado/contrato formal y sin rate-limit handling.
- URLs configurables de bienvenida abren riesgo SSRF/archivos grandes si no se endurecen en Rust.
- Tokens Spotify persistidos en base de datos; requiere cifrado/rotación y redacción de logs en diseño.
- Claves de Tenor tienen fallback literal en configuración: tratar como comprometidas y reemplazar por entorno en una fase separada.
- No se muestran credenciales ni valores de secretos en esta auditoría.
