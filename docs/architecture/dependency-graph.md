# Grafo de dependencias

La dirección normativa está definida en `system-architecture.md` y `cargo-workspace-design.md`.

```mermaid
graph TD
  domain[domain module: std + tipos] --> app[application module: casos de uso / ports]
  app --> infra[future infrastructure adapter: SQLite / export / signatures]
  app --> platform[future platform adapter]
  tauri[src-tauri existing member: Tauri IPC] --> app
  cli[future CLI binary crate] --> app
  probe[future Live Probe binary crate] --> app
  infra --> sqlite[SQLx + SQLite]
  platform --> win[Win32 / WMI / DXGI]
  platform --> lin[procfs / sysfs / udev / ioctl read-only]
  platform --> mac[IOKit / SystemConfiguration / Metal]
```

Prohibidas: crate dominio importa framework; frontend importa objetos de base de datos; adaptador ejecuta comando arbitrario; dependencia entre adapters de OS; compatibilidad depende de Tauri; catálogo procesa código.

La primera unidad reusable propuesta es un único crate `linuxready-core` con módulos domain/application; nuevos crates aparecen solo cuando hay adapters/binarios reales. Las crates externas listadas son propuestas por capacidad, no adopciones aprobadas. Ver `../research/rust-libraries.md`.
