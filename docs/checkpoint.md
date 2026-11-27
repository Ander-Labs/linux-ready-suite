# Checkpoint de proyecto

**Estado:** Fase 0/0.1 documentalmente cerradas; inicio de Fase 1 pendiente de baseline Git · **corte:** 2026-11-27 · etiquetas: VERIFIED / SUPPORTED / PROPOSED / UNKNOWN / BLOCKED.

## Smoke nativo

El usuario confirma que `pnpm tauri dev --verbose` abrió la ventana nativa desde su terminal Debian WSL habitual; Vite 8.3.8, URL 127.0.0.1:1420, Cargo `dev` 1m02s y binario ejecutado. Evidencia de usuario, no reproducida aquí. No acredita hardware físico ni compatibilidad multiplataforma.

## Baseline Git

La identidad Git está configurada (`Ander-Labs`, correo local existente). No se pudo inicializar porque `.git` está montado de solo lectura en este entorno (`git init -b main` falla al crear `.git/hooks`). `.gitignore` actualizado cubre `target`, dependencias, build, DB locales y secretos. Lockfiles conservados. Aún no hay rama ni baseline commit; sin remoto. Fase 1 no se inicia hasta establecer ese baseline, como condición indicada por el usuario.

## Verificado

- Árbol existente conserva la plantilla Tauri 2/SvelteKit 2/Svelte 5/adapter-static. No se regeneró, migró ni modificó config/manifests.
- Dependencias del frontend instaladas: Svelte 5.59.1, SvelteKit 2.70.4, adapter-static 3.0.11, Vite 8.3.8, TS 6.0.3, Tauri JS/CLI 2.12.5/2.12.6.
- Host Debian 12 WSL2 x86_64; kernel `6.18.54.1-microsoft-standard-WSL2`; Rust/Cargo 1.99.1; Node 22.23.4/npm 10.9.9/pnpm 12.23.0. NVM contiene Node 24.22.3, pero alias `default` es 22.
- `svelte-kit sync`: exit 0, 59.9 s; `pnpm check`: exit 0, 0 errores y 0 advertencias (~49 s); `pnpm build`: exit 0, adapter-static escribió `build/` (60.5 s).
- `cargo check --locked --manifest-path src-tauri/Cargo.toml`: exit 0; Cargo informó `Finished dev profile` tras 28 min 01 s.
- WebKitGTK 4.1 2.50.6, GTK 3.24.38, librsvg y dependencias de compilación instaladas; WSLg env/socket presentes.
- `git` falla: `.git` directorio vacío; sin repo padre detectado. No se inicializó ni reparó.
- `pnpm tauri info` imprimió entorno nativo, pero DNS a crates.io falló; se canceló durante reintentos, código 130. Resultado parcial.
- `pnpm tauri dev` en sandbox inició Vite, pero el bind a `127.0.0.1:1420` falló con `EPERM`. El usuario confirma que en su terminal el navegador muestra la plantilla default, pero la ventana nativa no abrió; falta el stderr del intento habitual.

## Arquitectura/documentos

- 38 docs previos fueron auditados por contenido y ahora tienen matriz requerimiento→doc→evidencia→validación en `research/phase-0-coverage-matrix.md`.
- Nuevo diseño de workspace minimiza crates: `src-tauri` + `linuxready-core` inicial; adapters/CLI/Probe se crean en fases con necesidad real.
- Hallazgos DTO documentados: `TaskEvent` discriminado, import sin hora con razón, certificación diferenciada de prueba local; implementarlos/parity tests en Fase 1.
- Propuesta P0/P1/P2, floors de OS, entorno compiled/executed/functional/physical y rights review: ver documentos nuevos.
- Los ADR permanecen PROPOSED. Ninguna dependencia se añadió; sin cambios a `Cargo.toml`, `package.json`, Tauri config, `.gitignore` o sistema.

## Gates abiertos

- **BLOCKER_PHASE_1:** repo Git local válido + baseline recuperable, aprobación explícita del usuario y diagnosticar ventana Tauri nativa no abierta; escoger crates al iniciar el incremento correspondiente.
- **BLOCKER_MODULE:** rights de datasets externos; validar API/permisos/adapter por capacidad; catalog signing antes de actualizar.
- **BLOCKER_RELEASE:** aprobación de licencia de código, ejecutables nativos/VM/hardware por plataforma, signing/notarization, SBOM y derechos cerrados.
- **NON_BLOCKING:** ausencia de hardware de todas las plataformas para elaborar core/fixtures/CI; PDF/GPU-energy benchmark/AI/fleet.

## Reanudación

Leer `phase-0.1-review.md`, `research/scaffold-validation.md` y `research/phase-0-coverage-matrix.md`. Si se retoma el smoke, revisar el stderr de `pnpm tauri dev` de la terminal del usuario; Fase 1 no empieza sin aprobación explícita. No asumir que UNKNOWN significa que el hardware o función está ausente.
