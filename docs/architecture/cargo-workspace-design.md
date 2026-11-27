# Diseño propuesto de Cargo Workspace

No aplicado en Fase 0. La raíz actual es una app Rust dentro de `src-tauri/`; evitar mover archivos antes de Fase 1.

```text
Cargo.toml                   # [workspace], resolver = "3" (edition 2024)
crates/
  linuxready-core/           # domain + application modules, sin frameworks/OS/DB
src-tauri/                   # paquete existente, config + shell Tauri; conserva manifest miembro
# crates/linuxready-platform/ se añade al introducir el primer adapter nativo real
# crates/linuxready-cli/ y linuxready-live-probe/ se añaden en las fases de esos ejecutables
```

## Cuándo añadir crate

- `linuxready-core`: en inicio contiene módulos Rust `domain` y `application`, contratos y puertos. Es un crate reutilizable por Desktop/CLI/Probe; separar domain/application en crates solo si ciclos, feature sets o consumidores muestran una frontera concreta.
- `src-tauri`: el miembro existente se mantiene como shell/composition root. No se mueve la plantilla frontend ni su config.
- Infrastructure comienza como módulos del crate delgado que la usa; separar `infrastructure` cuando SQLite/import/catalog requieran aislamiento/licencias/compilación propios o exista más de un consumidor.
- Platform adapter/crate solo cuando una API y target reales tengan tests, dependencia nativa o `unsafe` que merezca frontera propia; no un crate genérico vacío.
- CLI y Probe obtienen crates/binarios separados al implementarse en sus fases; compartirán core y adapters compatibles, sin arrastrar Tauri/SQLite si no los requieren.
- No crear crates por módulo funcional, DTO, API o sistema operativo antes de necesitar build/capability aislada.

## Grafo de dependencias

Flujo lógico dentro del core: `domain ← application (ports)`. Adaptadores (`src-tauri`, future platform/infrastructure/CLI/Probe) dependen del core/ports; core nunca depende de framework, SQLx, Clap ni API de SO. `platform` no depende de UI ni repositorio. Ningún adapter depende de otro OS adapter; no ciclos.

Workspace versionado con lockfile; `resolver = "3"` es propuesta coherente con Edition 2024, sujeto a validar con Cargo disponible. Features opcionales por backend, evitar `default-features` grandes y construir por `--target` en CI.

## Integración de plantilla

La migración consiste en añadir raíz de workspace y mover el crate de `src-tauri` a miembro sin cambiar frontend/config Tauri; mantener nombre de package y lib mientras sea práctico. `src-tauri/Cargo.toml` puede permanecer como manifest de miembro. Fase 1 debe comparar `cargo metadata`, paths de build.rs/config y comandos tauri antes/después. No generar nuevo proyecto. No es necesario migrar a SvelteKit: ya se usa.
