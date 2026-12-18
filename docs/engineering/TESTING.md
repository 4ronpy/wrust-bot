# Estrategia de pruebas de WRust

Estrategia futura de validación. Los comandos mostrados son referencias, no evidencia de ejecución.

## Tipos de prueba

- Pruebas unitarias para lógica pura y reglas de dominio.
- Pruebas de integración para módulos y flujos completos.
- Pruebas de PostgreSQL en entornos aislados.
- Pruebas de migraciones sobre copias aisladas.
- Pruebas de aislamiento entre servidores.
- Pruebas de permisos y jerarquía.
- Pruebas de reinicios y recuperación.
- Pruebas de concurrencia.
- Pruebas de carga.
- Pruebas de despliegue autorizadas.

## Comandos de referencia futura

```bash
cargo fmt --all -- --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Estos comandos deben adaptarse a las features y requisitos reales del repositorio. No se debe afirmar que el repositorio cumple estos comandos hasta ejecutarlos.

## Precauciones

- No ejecutar pruebas que puedan utilizar una base de datos de producción.
- Comprobar variables y entorno antes de ejecutar integraciones con PostgreSQL.
- No usar tokens reales de Discord para dos procesos simultáneos.
- Distinguir fallos preexistentes de regresiones introducidas.
- Ejecutar pruebas pertinentes a la tarea.
- Reservar validaciones completas para cambios que las justifiquen y controles de integración o entrega.

## Matriz de validación

| Tipo de cambio | Validación mínima |
|---|---|
| Documentación | Revisión de archivos, enlaces y diff. |
| Cambio pequeño de Rust | Formato, compilación y pruebas relevantes. |
| Cambio de persistencia | Pruebas aisladas de PostgreSQL. |
| Migraciones | Ensayo en copia aislada, integridad y recuperación. |
| Concurrencia | Pruebas de comportamiento, límites y recuperación. |
| Release | Validación completa autorizada. |

Los resultados reales deben registrarse en el informe de ejecución de cada tarea.
