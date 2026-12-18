# Documentación de ingeniería de WRust

Este directorio es la fuente organizada de contexto técnico para agentes, desarrolladores y revisión humana. No sustituye al código ni a las pruebas: describe estado, decisiones, tareas y evidencia.

## Documentos principales

| Documento | Responsabilidad |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | Arquitectura observada por la auditoría inicial y arquitectura objetivo propuesta. |
| [ROADMAP.md](ROADMAP.md) | Roadmap oficial por fases, dependencias, tareas y criterios de aceptación. |
| [PROJECT_STATE.md](PROJECT_STATE.md) | Resumen operativo breve del estado real del proyecto. |
| [CODING_STANDARDS.md](CODING_STANDARDS.md) | Estándares técnicos iniciales para implementaciones futuras. |
| [TESTING.md](TESTING.md) | Estrategia de validación futura y matriz por tipo de cambio. |
| [AGENT_WORKFLOW.md](AGENT_WORKFLOW.md) | Roles, clasificación de tareas, escalamiento y ciclo de vida. |
| [SECURITY.md](SECURITY.md) | Políticas de seguridad propuestas y controles pendientes de verificación. |
| [DEPLOYMENT.md](DEPLOYMENT.md) | Infraestructura conocida y política de despliegue propuesta. |

## Documentación preexistente

Fuera de `docs/engineering/` existe documentación previa que puede contener diseños históricos:

- `docs/architecture/`
- `docs/audit/`
- `docs/database/`
- `docs/deployment/`
- `docs/migration/`
- `docs/legacy/`
- `docs/PROJECT_RELATIONSHIP.md`

No se afirma que todos estos documentos estén obsoletos. Su vigencia debe evaluarse individualmente antes de utilizarlos como base de una implementación. No mover, eliminar, renombrar ni modificar estos documentos como parte de WRUST-000.

## Directorios

- [decisions/](decisions/README.md): Architecture Decision Records (ADRs).
- [tasks/](tasks/README.md): especificaciones y ejecución de tareas.
- [reports/](reports/README.md): auditorías, informes técnicos y evidencia.
- [runbooks/](runbooks/README.md): procedimientos operativos verificados en el futuro.

## Orden recomendado para un agente nuevo

1. `AGENTS.md` en la raíz del repositorio.
2. `PROJECT_STATE.md`.
3. Especificación de la tarea asignada.
4. Documentos técnicos relacionados con esa tarea.
5. ADRs aplicables.
6. Informes necesarios.

## Orden recomendado para un desarrollador humano

1. `README.md` de este directorio.
2. `ARCHITECTURE.md`.
3. `ROADMAP.md`.
4. `PROJECT_STATE.md`.
5. `AGENT_WORKFLOW.md`.
6. ADRs e informes según el área de trabajo.

Estos archivos deben mantenerse actualizados cuando cambie el estado real del proyecto. La documentación no sustituye al código ni a las pruebas.
