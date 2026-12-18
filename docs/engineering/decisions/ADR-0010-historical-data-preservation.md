# ADR-0010 — Historical data preservation

## Metadata

- Identificador: ADR-0010.
- Título: Historical data preservation.
- Estado: ACCEPTED.
- Fecha de aprobación: 2026-12-16.
- Approved by: Project Owner.
- Approval: Explicitly accepted by the project owner.
- Relacionada con: OWN-004, DATA-004, DATA-009.

## Contexto

Los registros históricos de staff no contienen `guild_id`, por lo que no puede determinarse su procedencia a partir de las migraciones y el código inspeccionados. La migración de consolidación hacia `public` copia columnas comunes con `ON CONFLICT DO NOTHING` y elimina tablas de origen, sin registro de divergencias (DATA-009). El estado físico real se desconoce.

## Decisión

- Preservar los datos históricos.
- Aislar los registros sin procedencia verificable.
- Asignar registros a servidores únicamente mediante evidencia.
- No asignar `guild_id` arbitrarios ni usar el servidor principal como valor por defecto.
- No duplicar registros automáticamente entre servidores.
- No eliminar registros divergentes sin reconciliación autorizada.
- No mezclar automáticamente datos históricos sin procedencia con estadísticas activas.

El mecanismo físico de aislamiento permanece pendiente de diseño y autorización.

## Migraciones de alto riesgo

Requieren:

- Inventario físico autorizado.
- Backup adecuado.
- Restauración comprobada en entorno aislado.
- Ensayo aislado de la migración.
- Reconciliación explícita.
- Validación posterior.
- Autorización explícita del propietario.

Esta ADR no autoriza ejecutar migraciones, eliminar datos ni acceder a producción.

## Consecuencias

- Evita la pérdida irreversible de atribución.
- Puede requerir un estado de cuarentena para parte del histórico.
- Aumenta el trabajo de reconciliación, pero preserva la evidencia.

## Condiciones de reconsideración

Solo mediante decisión explícita del propietario basada en evidencia física y restauración verificada.
