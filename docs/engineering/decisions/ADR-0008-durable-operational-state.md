# ADR-0008 — Durable operational state

## Metadata

- Identificador: ADR-0008.
- Título: Durable operational state.
- Estado: ACCEPTED.
- Fecha de aprobación: 2026-12-16.
- Approved by: Project Owner.
- Approval: Explicitly accepted by the project owner.
- Relacionada con: OWN-002A, OWN-002B, ADR-0003, DATA-008.

## Contexto

WRUST-001 identificó que recordatorios y borradores residen en `HashMap` protegidos por mutex en `src/app.rs:57-58`, sin persistencia, expiración ni límite de tamaño. El propietario ha confirmado requisitos de durabilidad para ambos estados.

## Decisión

### Recordatorios

- Deben persistir tras reinicios.
- Deben tener reintentos limitados.
- Deben distinguirse trabajos pendientes, completados y fallidos.
- PostgreSQL es la opción inicial de persistencia, conforme a ADR-0003.

### Borradores

- Persistencia temporal.
- Expiración obligatoria.
- Acceso apropiadamente restringido.
- Sin retención indefinida.

## Pendiente

- Número máximo de reintentos y política de backoff.
- TTL de borradores y de trabajos.
- Cuotas y límites de tamaño.
- Identidad física de borradores y su relación con usuario, servidor e interacción.
- Política de limpieza.
- Coordinación entre workers.
- Tratamiento de entregas ambiguas.
- Retención de trabajos fallidos.

No se promete entrega `exactly-once`. No se introduce Redis ni infraestructura adicional sin evidencia y autorización.

## Consecuencias

- Los estados operativos dejan de depender del ciclo de vida del proceso.
- Aumenta la complejidad de persistencia y de limpieza.
- Requiere pruebas de reinicio, reintento y expiración.

## Condiciones de reconsideración

Solo mediante decisión explícita del propietario; cualquier cambio que debilite la durabilidad aprobada requiere revisión arquitectónica.
