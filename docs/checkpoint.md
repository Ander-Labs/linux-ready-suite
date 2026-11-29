# Checkpoint de proyecto

**Estado actual (2026-11-29):** Fase 2 autorizada. Rama activa `feat/phase-2-discover`, dependiente de `feat/phase-1-foundation` (`92b571d`). PR [#1](https://github.com/Ander-Labs/linux-ready-suite/pull/1) sigue abierto contra `main`; propietario autorizó su merge cuando esté listo, pero no se ha fusionado. No cambiar `main` directamente.

PR dependiente de Fase 2: [#2](https://github.com/Ander-Labs/linux-ready-suite/pull/2), draft contra `feat/phase-1-foundation`; no fusionar mientras la base #1 no esté integrada.

## Fase 2 — inicio

- Baseline revisado: `main` local/remoto en `0889149`; working tree limpio antes de crear la rama; PR #1 abierto, head `92b571d`.
- Evidencia de Fase 1 preservada: workspace `cargo check --locked`, tests linuxready-core (3), pnpm check, Vitest (1) y pnpm build pasaron según checkpoint/PR.
- Deuda heredada: `cargo test --workspace --locked` detenido en GTK codegen sin resultado; Playwright `pnpm test:e2e` agotó timeout de Vite. No se repitió auditoría F1.
- F2.1 en curso: nuevo crate `linuxready-discover`, modelos serializables para request/options/session/progress/result/snapshots/devices/capabilities/warnings/evidence/provenance y token de cancelación. Reutiliza `Observation`, `Capability`, `Id` de core. Aún sin recopiladores de hardware ni persistencia.
- Investigación API/dependencias y evidencia de detección real aún pendientes; no declarar cobertura de plataforma hasta validar cada adaptador.
- Continuación: cancelación observable mientras `run_collector` espera, timeout diferenciado, capacidades explícitas por categoría y `DiscoverObservation` tipado. Pruebas cancelación previa/en curso, timeout, serialización/privacidad y capacidades añadidas; resultado cargo en curso/no atribuir éxito hasta completar.
- F2.2: recopilador Linux OS implementado con `std`, `os-release`, procfs/sysfs. Windows/macOS sólo identifican el target y reportan adaptador pendiente; no verificados. Análisis: `docs/discover/platform-apis.md`. Virtualización sólo como indicio, sin comando externo.
- Evidencia real Linux generada por `cargo run -p linuxready-discover --example system_snapshot --locked`: Debian GNU/Linux 12 (bookworm), ID `debian`, VERSION_ID `12`, kernel `6.18.54.1-microsoft-standard-WSL2`, arquitectura `x86_64`, entorno `wsl`. JSON incluye estado, fuente, método, fecha, evidencia y procedencia; no lee hostname/seriales. Es WSL guest, no evidencia del Windows host.
- Validación en Linux x86_64: `cargo fmt --all -- --check` pasó; `cargo test -p linuxready-discover --locked` pasó (8 tests); `cargo check --workspace --locked` pasó; `cargo clippy -p linuxready-discover --all-targets --locked -- -D warnings` pasó. No representa validación Windows/macOS.

**Estado:** Fase 0/0.1 cerradas; Fase 1 en implementación/cierre · **corte:** 2026-11-28 · etiquetas: VERIFIED / SUPPORTED / PROPOSED / UNKNOWN / BLOCKED.

## Smoke nativo

El usuario confirmó previamente que `pnpm tauri dev --verbose` abrió una ventana nativa desde Debian WSL. Es evidencia del usuario, no reproducida durante esta revisión y no acredita hardware físico ni compatibilidad multiplataforma.

## Verificado durante el cierre

- Baseline recuperable `0889149`; rama activa `feat/phase-1-foundation`, con upstream `origin/feat/phase-1-foundation`.
- `cargo check --locked --workspace` pasó antes de integrar plugins. `pnpm check` pasó: cero errores y cero advertencias. Estos checks no reprodujeron E0277/E0597 del IPC.
- Resolución después de añadir plugins: `tauri-plugin-single-instance 2.5.5`, `tauri-plugin-window-state 2.5.0`; Cargo indicó 99 paquetes resueltos para MSRV 1.90. `cargo check --locked --workspace` pasó en Linux x86_64 en 14m30s.
- Rustup solo tiene `stable-x86_64-unknown-linux-gnu` activo (Rust/Cargo 1.99.1); no hay toolchain exacto 1.90 instalado. Solo el target Linux x86_64 puede validarse en este entorno.
- HTTP de crates.io requirió ejecución autorizada fuera del sandbox para resolver/descargar dependencias. El lockfile raíz se debe conservar en el commit.
- El callback Single Instance se registra primero, y ejecuta `unminimize`, `show` y `set_focus` sobre `main` si existe. Window State se registra segundo. Ningún permiso plugin ni binding frontend se añadió.
- CLI independiente aún no se inicia; las nuevas dependencias se compilan para Desktop y no afectan al crate `linuxready-core`.

## Arquitectura/documentos

- 38 docs previos fueron auditados por contenido y ahora tienen matriz requerimiento→doc→evidencia→validación en `research/phase-0-coverage-matrix.md`.
- Nuevo diseño de workspace minimiza crates: `src-tauri` + `linuxready-core` inicial; adapters/CLI/Probe se crean en fases con necesidad real.
- Hallazgos DTO documentados: `TaskEvent` discriminado, import sin hora con razón, certificación diferenciada de prueba local; implementarlos/parity tests en Fase 1.
- Propuesta P0/P1/P2, floors de OS, entorno compiled/executed/functional/physical y rights review: ver documentos nuevos.
- Fase 1 implementa `linuxready-core`, persistencia inicial SQLite/SQLx desde Rust, IPC tipado Rust/TypeScript y shell Svelte/Tauri. El workspace tiene raíz `Cargo.toml` y lockfile en raíz; el antiguo lockfile bajo `src-tauri/` se retiró al convertirse en workspace.
- `docs/architecture/tauri-plugin-strategy.md` registra evaluación completa. Se integran únicamente Single Instance 2.5.5 y Window State 2.5.0 en `src-tauri`; su scope es Desktop y no hay permisos/frontend APIs habilitados. Se eleva `rust-version` a 1.90 por el requisito oficial de plugins-workspace v2.
- Cargo informó resolución de 99 paquetes compatibles con Rust 1.90; la validación de compilación de esta resolución está en curso. La compilación Linux previa con el workspace antes de los plugins pasó. No se ha validado Windows/macOS ni toolchain exacto 1.90.
- `cargo test --locked -p linuxready-core` pasó: 3 tests, 0 fallidos. `cargo test --locked --workspace` fue detenido tras quedar varios minutos en codegen GTK; no devolvió diagnóstico ni resultado final. El plugin/adaptador sí pasó `cargo check`.
- `pnpm check` pasó con 0 errores / 0 warnings; Vitest pasó con 1 test. `pnpm build` pasó y escribió `build/`.
- `pnpm test:e2e` agotó el timeout de 120 s esperando Vite tanto dentro del sandbox como con permisos ampliados; e2e permanece sin resultado. Se requiere reproducir en el entorno nativo de desarrollo.
- E0277 y E0597 no se reproducen en `cargo check --locked --workspace` ni en `pnpm check`.
- ADR-0001 y ADR-0003 anotan los límites de integración; ADR-0004 toma la decisión de plugins y MSRV. No se actualiza `package.json` para añadir bindings de plugin.

## Gates abiertos

- **CIERRE_FASE_1:** implementación y PR publicados; `cargo check`, tests core, checks/tests/build frontend pasan. E2E y `cargo test --workspace` quedan como limitaciones de esta sesión, sin fallo de compilación demostrado. Dejar PR abierto; no fusionar ni iniciar Fase 2.
- **BLOCKER_MODULE:** rights de datasets externos; validar API/permisos/adapter por capacidad; catalog signing antes de actualizar.
- **BLOCKER_RELEASE:** aprobación de licencia de código, ejecutables nativos/VM/hardware por plataforma, signing/notarization, SBOM y derechos cerrados.
- **NON_BLOCKING:** ausencia de hardware de todas las plataformas para elaborar core/fixtures/CI; PDF/GPU-energy benchmark/AI/fleet.

## Cierre de esta revisión

Verificar las salidas finales de `cargo check/test`, `pnpm check/test/build` y formato/lints elegidos; confirmar el estado del PR. No fusionar el PR ni comenzar Fase 2. No asumir que UNKNOWN significa que el hardware o función está ausente.
