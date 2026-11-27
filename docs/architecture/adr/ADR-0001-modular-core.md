# ADR-0001: núcleo modular compartido

- Estado: **PROPOSED**
- Fecha: 2026-11-26
- Contexto: desktop, CLI y Live Probe comparten lógica de diagnóstico/compatibilidad y tienen requisitos de permisos distintos.
- Propuesta: monolito modular Rust-first, módulos domain/application y puertos limpios, Tauri como adapter. Workspace inicia con el crate `src-tauri` existente y `linuxready-core`; crates de infrastructure/platform/CLI/Live Probe aparecen cuando exista frontera y consumidor real (ver `cargo-workspace-design.md`).
- Alternativas: lógica Tauri-coupled; microservicios; todo en un único crate sin límites.
- Consecuencias: reutilización y test sin UI; necesita mantener DTO/adapters y no fragmentar antes de necesitarlo.
- Decisión pendiente: aprobación al cerrar Fase 0; validar cargos/CLI/probe durante Fase 1.
