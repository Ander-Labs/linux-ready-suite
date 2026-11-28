# ADR-0001: núcleo modular compartido

- Estado: **ACCEPTED for Phase 1 foundation**
- Fecha: 2026-11-26
- Contexto: desktop, CLI y Live Probe comparten lógica de diagnóstico/compatibilidad y tienen requisitos de permisos distintos.
- Propuesta: monolito modular Rust-first, módulos domain/application y puertos limpios, Tauri como adapter. Workspace inicia con el crate `src-tauri` existente y `linuxready-core`; crates de infrastructure/platform/CLI/Live Probe aparecen cuando exista frontera y consumidor real (ver `cargo-workspace-design.md`).
- Alternativas: lógica Tauri-coupled; microservicios; todo en un único crate sin límites.
- Consecuencias: reutilización y test sin UI; necesita mantener DTO/adapters y no fragmentar antes de necesitarlo.
- Decisión: raíz Cargo workspace con el `src-tauri` existente y un `linuxready-core`; el core contiene contratos y puertos sin depender de Tauri, SQLx ni APIs de plataforma. Fases posteriores pueden añadir módulos o crates cuando haya consumidores reales. CLI/Probe no se implementan aquí.
- Integración de plugins (2026-11-28): Single Instance y Window State pertenecen al builder del adaptador Desktop y se compilan solo en targets Desktop. Ningún plugin se incorpora al core, CLI o Live Probe. La evaluación y MSRV vigente se registra en `../tauri-plugin-strategy.md`.
