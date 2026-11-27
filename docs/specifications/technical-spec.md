# Especificación técnica

**Estado:** propuesta para aprobación. Véase `../architecture/system-architecture.md`.

## Plataformas objetivo

- Desktop: Windows x86_64 primero; Linux x86_64 primero; macOS arm64 y x86_64 sujetos a validación y priorización explícita. Linux ARM64 y Windows ARM64 son objetivos de portabilidad, no garantía de cobertura inicial.
- Live Probe: Linux x86_64 y arm64 según libc/kernel y dependencias del build; el artefacto debe indicar ABI, arquitectura y versión.
- WSL, VM, contenedor y sistema Live se identifican como contextos distintos del SO anfitrión/físico.

## Límites y contratos

- Dominio Rust independiente de Tauri, FS, SQLite, SO concreto y framework UI.
- Entrada de presentación mediante comandos Tauri de solicitud/respuesta y eventos de tarea versionados; la UI no llama directamente a APIs de plataforma ni ejecuta comandos del shell.
- Adaptadores de plataforma exponen capacidades pequeñas y resultados tipados. `Unsupported`, `PermissionDenied`, `Unavailable`, `Stale`, `Partial` y `Failed` son estados explícitos.
- Operaciones largas reciben `TaskId` y token de cancelación; lotes limitados por simultaneidad, tiempo, bytes y frecuencia.
- Persistencia local SQLite mediante repositorio de infraestructura. No hay servidor obligatorio.
- Catálogo/reglas firmados, esquemas versionados y no ejecutables; adquisición de red futura será opt-in.

## Stack validado

Las versiones que realmente están en los manifests/lockfiles están en `../research/environment-audit.md`. Tauri 2 + SvelteKit 2 + Svelte 5 + adapter-static son compatibles conceptualmente según las guías oficiales de Tauri; SPA estática con fallback está ya configurada. Stack aprobado por el usuario se conserva. El índice de releases consultado ahora muestra SvelteKit 3.x además de la línea 2 instalada; como el stack aprobado especifica 2, mantener `^2`/major 2 es una decisión deliberada y evaluar major upgrade requeriría ADR; no asumir que major latest es compatible automáticamente.

Tailwind CSS 4 requiere navegadores modernos (documenta Chrome 111, Safari 16.4 y Firefox 128); las versiones de WebView incluidas por Tauri en cada SO deben cumplir el target efectivo o evitarse utilities modernas no soportadas. shadcn-svelte actual documenta compatibilidad con Svelte 5 y Tailwind 4. Ninguno está instalado hoy. Vitest, Playwright, Tokio, SQLx, tracing, clap, thiserror, proptest, Tailwind 4, shadcn-svelte, LayerChart/ECharts y bibliotecas de firmas requieren pin/version matrix, licencias y build check durante Fase 1; no se agregan en Fase 0.

| Tecnología aprobada | Estado a 2026-11-26 | Compatibilidad / acción |
|---|---|---|
| Rust 2024 | estable desde Rust 1.85; host 1.99.1, oficial lista 1.100.0 | conservar edition, actualizar/pinear toolchain antes de CI |
| Tauri 2 | lock Rust 2.12.7; JS API 2.12.5 y CLI 2.12.6 | frontend build y Rust `cargo check` pasan en WSL; Tauri info partial por DNS, GUI launch no completó por sandbox EPERM |
| Svelte 5 / SvelteKit 2 / adapter-static | lock 5.59.1 / 2.70.4 / 3.0.11 | estático/fallback ya aplicado; no migrar. SvelteKit 3 aparece en releases actuales pero no entra en stack aprobado |
| TypeScript / pnpm | 6.0.3 / pnpm 12.23.0 | instalado. Strict config debe comprobarse en `tsconfig.json` durante fase 1 |
| Tailwind CSS 4 / shadcn-svelte | no instalados | upstream docs describen Svelte 5+Tailwind 4; WebView/browser floor y API de instalación/versiones requieren pin |
| SQLite / SQLx / Tokio | no instalados | SQLx 0.9.1 docs actuales incluye SQLite pero usa libsqlite3-sys; Tokio propuesto para async orchestration |
| Serde / thiserror / tracing / clap | solo Serde/serde_json en scaffold; versiones 1.0.229/1.0.154 | resto no instalado; pin por feature y target |
| Rust tests / Vitest / Playwright | solo svelte-check instalado | strategy propuesta; Tauri native E2E parity pendiente |
| GitHub Actions | no observado en repo | añadir cuando exista repo Git válido y alcance de fase 1 aprobado |

Fuentes de versión/current docs: [Tauri release](https://github.com/tauri-apps/tauri/releases), [SvelteKit releases](https://github.com/sveltejs/kit/releases), [Svelte 5](https://svelte.dev/blog/svelte-5-is-alive), [Tailwind 4 compatibility](https://tailwindcss.com/docs/compatibility), [shadcn-svelte Tailwind 4](https://www.shadcn-svelte.com/docs/migration/tailwind-v4), [SQLx SQLite](https://docs.rs/sqlx/latest/sqlx/sqlite/), [proptest](https://docs.rs/proptest/latest/proptest/).

## Compatibilidad y datos

La política para estado de conocimiento está en `../compatibility/`. El esquema conceptual, retención e índices están en `../architecture/data-model.md`. El formato de IPC serializa discriminadores explícitos; nunca serializar structs internos como API accidental.

## No objetivos

Servicios remotos obligatorios, microservicios, acceso automático a anfitriones, root/admin permanente, scraping indiscriminado, modificación de sistema y pruebas destructivas.
