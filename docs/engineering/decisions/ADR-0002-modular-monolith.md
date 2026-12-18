# ADR-0002 — Monolito modular

## Metadata

- Identificador: ADR-0002.
- Título: Mantener un monolito modular.
- Estado: ACCEPTED.
- Fecha de creación: 2026-12-15.
- Approved by: Project Owner.
- Approval date: 2026-12-15.
- Approval: Explicitly accepted by the project owner.

## Contexto

WRust opera actualmente como un único binario Rust en un worker de Heroku. El objetivo de largo plazo es crecer de forma progresiva, sin evidencia todavía de necesidad de separación distribuida.

## Problema

Definir la forma arquitectónica inicial que equilibre simplicidad operativa y crecimiento futuro.

## Decisión propuesta

Mantener un monolito modular en Rust, inicialmente con un único binario y una instancia.

## Alternativas

- Microservicios.
- Múltiples ejecutables independientes.
- Arquitectura distribuida desde el inicio.

## Justificación

Reducir complejidad operativa y mantener una ruta de crecimiento progresivo basada en evidencia. La infraestructura actual no justifica dividir el sistema.

## Consecuencias positivas

- Menos superficie operativa.
- Depuración y despliegue más simples.
- Permite mejorar módulos sin coordinación distribuida prematura.

## Consecuencias negativas

- El binario puede crecer en tamaño y responsabilidades.
- Algunos límites de escalado deberán resolverse más adelante.

## Condiciones de reconsideración

Reconsiderar cuando métricas de carga, aislamiento, despliegue o fallos justifiquen separar procesos, con una nueva ADR aprobada.
