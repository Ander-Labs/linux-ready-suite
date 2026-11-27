# Arquitectura del sistema

**ADR-0001, propuesta:** monolito modular Rust-first, puertos/adaptadores; sin servicios remotos obligatorios. Todos los componentes de plataforma en proceso del usuario para V1.

```mermaid
flowchart LR
  UI[SvelteKit static UI] -->|IPC DTO v1, TaskId/events| TAURI[Tauri adapter / composition root]
  CLI[CLI clap] --> APP[Application use cases]
  TAURI --> APP
  PROBE[Live Probe CLI] --> APP
  APP --> DOM[Domain: observations, rules, diagnostics]
  APP --> PORTS[Ports: collectors, repository, clock, signer]
  PORTS --> LINUX[Linux adapter]
  PORTS --> WIN[Windows adapter]
  PORTS --> MAC[macOS adapter]
  PORTS --> DB[SQLite repository]
  APP --> KNOW[versioned offline rule/catalog data]
```

## Capas

- **Domain:** tipos y reglas deterministas puros; estados de evidencia, compatibilidad, diagnósticos y benchmark metadata. Sin Tauri/SQLx/UI/OS dependencies.
- **Application:** casos de uso, orquestación, cuotas de concurrencia, cancelación, autorización, trazas redacted, transacciones y manejo de fallos parciales. Define puertos.
- **Infrastructure:** SQLite, serialización durable, import/export, firma/validación catálogo, reloj/IDs, logging.
- **Platform adapters:** implementación por sistema/capacidad; lectura mínima, APIs oficiales y rutas sysfs permitidas; sin elevar permisos.
- **Tauri shell:** composition root, ventanas y frontera IPC. Commands validan DTO, tamaños y permisos; solo traducen a use cases.
- **CLI/Probe shells:** composición alternativa del mismo application/core; ningún servidor escucha en red.

## Concurrencia y cancelación

Una sesión crea un `TaskId`, deadline, `CancellationToken`, límites de operaciones y canal de progreso. Lectores independientes corren en concurrencia acotada (propuesta de semáforo; límites se configuran por caso). Tareas OS bloqueantes corren en pool dedicado; una API no interrumpible puede terminar después de cancelación, pero su resultado se descarta/etiqueta y el deadline limita espera. No bloquear el hilo UI. Errores de cada capacidad se agregan; solo un requisito de flujo puede abortar toda sesión. Evitar tiempo real de alta frecuencia: métricas muestreadas y agregadas.

## Workspace propuesto

El objetivo inicial es pocos crates reales, ampliables cuando haya más de un consumidor o aislamiento comprobable. Ver `cargo-workspace-design.md`; preservar `src-tauri` hasta Fase 1.

## Escalado/extensiones

Compatibilidad por reglas declarativas firmadas y offline; nuevos OS adapters detrás de puertos; formato de probe independiente de Tauri; extensión futura mediante manifests/capabilities y procesos aislados solo tras threat model propio. El catálogo no ejecuta código. AI, fleet y servidor están fuera de V1.

## Decisiones propuestas

- Mantener SO/contexto como primera clase, no como dato inferido de un uname aislado.
- Ningún helper privilegiado en V1; revisar caso por caso si un campo es inaccesible en permisos normales.
- SQLite local y repositorios; UI no tiene SQL arbitrario.
- Eventos versionados y baja frecuencia; fetch IPC para detalle, no difundir series completas sin límites.
- Identificadores internos estables UUID/ULID sujeto a decisión; hardware IDs normalizados con tipo/vendor/device/subsystem/revision y fuente original.

## Fuentes

Tauri opera como anfitrión de contenido estático y recomienda capacidades finas para IPC: [frontend configuration](https://v2.tauri.app/start/frontend/), [capabilities/config reference](https://v2.tauri.app/reference/config/). Este diagrama es diseño propuesto, no validación de rendimiento.
