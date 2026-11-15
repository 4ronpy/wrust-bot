# Diseño de integraciones WestBot

## Cliente HTTP común

Un `reqwest::Client` reutilizable por integración, con TLS rustls, User-Agent identificable, timeout total/conexión/lectura, límite de bytes y política de redirects explícita. Cada proveedor devuelve tipos Serde y errores normalizados; ningún token aparece en logs. No se cambian proveedores ni contratos en esta fase.

## GIFs

| Proveedor | Contrato existente | Diseño Rust |
|---|---|---|
| OtakuGIFs | `GET /gif/allreactions`; `GET /gif?reaction=<type>&format=gif`; JSON `reactions`/`url`; timeout 6/3/5 s | `OtakuClient`, cache TTL de categorías, status/JSON validado, sin reintentos agresivos |
| Nekos.best | `GET /endpoints`; `GET /{category}?amount=5`; JSON mapa/resultados `url` | `NekosClient`, cache de endpoints y selección aleatoria |
| waifu.pics | `GET /sfw/{reaction}`; JSON `url` `.gif` | Solo categorías legadas existentes |
| Tenor/assets | URLs GIF estáticas como fallback | mapa compilado; no usar la variable API key hasta verificar endpoint activo |

Orden obligatorio: OtakuGIFs/Nekos.best → waifu.pics para categorías legadas → GIF estático. Errores, timeout, status no 200, JSON inválido y URL no HTTP pasan al siguiente fallback. Cachear solo metadatos como Python; no introducir cache de resultado sin decisión de paridad.

## Imágenes

Las descargas de avatares/fondos pasan por allowlist de `https`, resolución DNS segura, límites de tamaño, content-type, número de redirects y timeout. No aceptar localhost, redes privadas, metadata de credenciales ni protocolos alternativos. La composición visual se aislará detrás de `ImageRenderer`; el equivalente de Pillow requiere golden tests y fuente instalada definida.

## Spotify

- `https://accounts.spotify.com/authorize`: GET con client id, code, redirect URI, scopes existentes, `state` aleatorio y `show_dialog=true`.
- `https://accounts.spotify.com/api/token`: POST form-urlencoded; Basic client credentials; nunca registrar header.
- `https://api.spotify.com/v1`: Bearer; conservar `/search`, reproducción, queue/playlist, shuffle/repeat y estado observados.
- `state`: generado con CSPRNG, ligado a user ID, TTL 180 s, consumo atómico una sola vez; callback solo acepta redirect URI configurado y `GET /health` no revela estado.
- Pool semáforo para API; timeout configurable; cache de búsquedas TTL 30 s compatible con Python; respuesta 429 respeta `Retry-After` con backoff acotado y jitter.
- Access/refresh tokens cifrados o protegidos por KMS/secret store; nunca embeds, logs, errores HTTP ni URLs.

## Rate limits y errores

Discord/Spotify/GIFs tienen límites propios. El diseño usará el status y headers del proveedor, backoff con límite y circuit breaker solo si las pruebas demuestran necesidad. No se asumirán rate limits no documentados. Discord REST será realizado por Serenity para respetar su ratelimiter.
