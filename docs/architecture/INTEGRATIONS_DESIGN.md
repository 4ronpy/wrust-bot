# Diseño de integraciones RustBot

## Cliente HTTP común

Un `reqwest::Client` reutilizable por integración, con TLS rustls, User-Agent identificable, timeout total/conexión/lectura, límite de bytes y política de redirects explícita. Cada proveedor devuelve tipos Serde y errores normalizados; ningún token aparece en logs. No se cambian proveedores ni contratos en esta fase.

## GIFs

RustBot comparte el mismo contrato de proveedores GIF que WestBot para las interacciones sociales:

| Proveedor | Contrato existente | Diseño Rust |
|---|---|---|
| OtakuGIFs | `GET /gif/allreactions`; `GET /gif?reaction=<type>&format=gif`; JSON `reactions`/`url`; timeout 6/3/5 s | `OtakuClient`, cache TTL de categorías, status/JSON validado, sin reintentos agresivos |
| Nekos.best | `GET /endpoints`; `GET /{category}?amount=5`; JSON mapa/resultados `url` | `NekosClient`, cache de endpoints y selección aleatoria |
| waifu.pics | `GET /sfw/{reaction}`; JSON `url` `.gif` | Solo categorías legadas existentes |
| Tenor/assets | URLs GIF estáticas como fallback | mapa compilado; no usar la variable API key hasta verificar endpoint activo |

Orden obligatorio: OtakuGIFs/Nekos.best → waifu.pics para categorías legadas → GIF estático. Errores, timeout, status no 200, JSON inválido y URL no HTTP pasan al siguiente fallback. Cachear solo metadatos.

## Imágenes

Las descargas de avatares/fondos pasan por allowlist de `https`, resolución DNS segura, límites de tamaño, content-type, número de redirects y timeout. No aceptar localhost, redes privadas, metadata de credenciales ni protocolos alternativos. La composición visual se aislará detrás de `ImageRenderer`; el equivalente de Pillow requiere golden tests y fuente instalada definida.

## Spotify

Spotify es **exclusivo de WestBot** salvo decisión explícita de reimplementarlo en RustBot. Si en el futuro se decide portarlo, el diseño deberá cubrir:

- `https://accounts.spotify.com/authorize` con `state` aleatorio ligado a user ID, TTL 180 s, consumo atómico una sola vez.
- `https://accounts.spotify.com/api/token` sin registrar headers en logs.
- `https://api.spotify.com/v1` con Bearer, rate limits y `Retry-After`.
- Access/refresh tokens cifrados o protegidos por secret store.

## Rate limits y errores

Discord, Spotify (si aplica) y GIFs tienen límites propios. El diseño usará el status y headers del proveedor, backoff con límite y circuit breaker solo si las pruebas demuestran necesidad. No se asumirán rate limits no documentados. Discord REST será realizado por Serenity para respetar su ratelimiter.
