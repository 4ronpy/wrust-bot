# ADR-0011 — Privileged operations and authorization

## Metadata

- Identificador: ADR-0011.
- Título: Privileged operations and authorization.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-16.
- Fecha de aprobación: 2026-12-16.
- Approved by: Project Owner.
- Approval: Explicitly accepted by the project owner.

## Contexto

WRUST-001 documentó en DATA-012 la existencia de comandos ocultos de prueba (`test_setstreak`, `test_setkisses` y reinicios de recuperaciones) restringidos al propietario del bot, con efectos sobre datos sociales globales. Dicha observación describe comportamiento implementado, no una autorización vigente.

El propietario ha revocado explícitamente la decisión anterior sobre OWN-005, que permitía al propietario ejecutar operaciones globales destructivas con confirmación y auditoría. La nueva decisión no admite excepciones y tiene precedencia sobre cualquier instrucción previa en sentido contrario.

## Configuración de staff

Se mantiene intacta OWN-007:

- Los administradores pueden modificar la configuración de staff de su propio servidor.
- La autorización debe evaluarse respecto al servidor correspondiente.
- No existe un bypass global implícito.

Esta decisión no autoriza cambios de configuración de staff en otros servidores.

## Comandos globales destructivos

- Los comandos globales destructivos están prohibidos en producción.
- La prohibición incluye al propietario de WRust.
- No existen excepciones basadas en confirmación, auditoría, roles o identidad.
- Los comandos de prueba destructivos no deben estar disponibles en producción.
- Ninguna confirmación, token de un solo uso ni registro de auditoría convierte una operación prohibida en autorizada.
- No se implementarán mecanismos de confirmación destinados a habilitar estas operaciones.
- No se crearán nuevas herramientas administrativas destructivas globales.
- Cualquier futura reconsideración requiere una decisión explícita del propietario y una revisión arquitectónica independiente.

Esta decisión afecta a comandos administrativos, comandos de prueba y rutas equivalentes capaces de eliminar, reiniciar o modificar destructivamente datos sociales globales de forma masiva.

No afecta a operaciones sociales ordinarias y legítimas sobre relaciones individuales, como divorcios, desbloqueos o modificaciones permitidas.

No constituye autorización ni prohibición absoluta de migraciones futuras: las operaciones de mantenimiento de base de datos requieren su propia autorización explícita.

## Consecuencias

- Menor superficie de riesgo administrativo.
- Menor probabilidad de pérdida accidental de datos.
- Eliminación de la necesidad inmediata de diseñar mecanismos de confirmación para comandos globales destructivos.
- Necesidad de contener las rutas destructivas existentes.
- Necesidad de pruebas que demuestren que ni siquiera el propietario puede ejecutar estas operaciones en producción.

## Historial de decisión

- Decisión anterior (OWN-005, ahora revocada): se permitían operaciones globales destructivas ejecutadas exclusivamente por el propietario, con confirmación y auditoría. No había sido persistida como ADR en el repositorio antes de esta revisión.
- Estado de la decisión anterior: REVOCADA el 2026-12-16, sustituida íntegramente por la prohibición registrada en esta ADR.
- No mantener ambas decisiones como simultáneamente vigentes.
- Se conserva la evidencia histórica de la aprobación anterior como parte de este historial; no se elimina.

## Condiciones de reconsideración

Solo mediante decisión explícita del propietario y revisión arquitectónica independiente. No se prevé reactivación automática tras implementar auditoría o confirmaciones.
