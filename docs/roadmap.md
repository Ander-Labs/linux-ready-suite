# Roadmap propuesto

Fase 0 y Fase 0.1 están cerradas. Fase 1 está autorizada explícitamente, pero su ejecución está condicionada al baseline Git válido; no comenzar cambios F1 antes de establecerlo.

## Fase 0 — investigación, arquitectura y validación

- Objetivos: auditar repo/env, verificar fuentes/stack, diseñar contracts/architecture/security/testing and roadmap.
- Alcance: documentación only; dependencies/configs unchanged.
- Dependencias: access to repository, internet/docs and available environment.
- Entregables: document set under docs, evidence register, phase review.
- Riesgos: no hardware/OS target, fluctuating sources, empty git directory.
- Entrada: plantilla Tauri existente; salida: revisión completa, unknowns explícitos, Git válido y aprobación explícita del propietario antes de iniciar Fase 1.
- Aceptación/pruebas: checklist in `specifications/acceptance-criteria.md`; document link audit only, no code tests.

## Fase 1 — configuración del proyecto, Cargo Workspace, frontend y contratos

- Objetivos: preservar el scaffold, formar el workspace mínimo y establecer contratos/seguridad/persistencia base solo tras aprobación.
- Alcance: toolchain/MSRV policy; workspace con `src-tauri` miembro existente + crate `linuxready-core` con módulos `domain`/`application`; mantener `svelte.config.js` y adapter-static sin migración; Tailwind CSS 4 + shadcn-svelte; IPC discriminado/versionado; SQLite migración inicial; i18n y accesibilidad; seguridad CSP/capabilities; CI. No hardware detectors ni features de producto.
- Dependencias: cierre documental aceptado, Git local válido con baseline recuperable, aprobación explícita de iniciar Fase 1, revisión del ADR modular mínimo y de crates necesarias en cada incremento. La licencia de código debe aprobarse antes de publicación, no bloquea el esqueleto privado.
- Entregables: workspace compilable, contratos serializables y verificables, shell Tauri restringido, esquema/migración inicial, frontend tokens/componentes base, CI de compilación y evidencia por estado de plataforma.
- Riesgos: mover manifests/build paths, runtime duplicado (Tauri/Tokio), adapter-static SPA fallback, SQLx bundled C/migration, Tailwind/shadcn compatibility, CSP bloqueando assets/IPC, Linux WebKit versions y Git sin trazabilidad.
- Salida: root metadata/check valid; check/build frontend; package crate check; Tauri dev visual smoke en host Linux; contratos con estados parciales/unknown; migración forward en fixture; CI builds anotados por target; CSP/capabilities revisión; ningún claim de detección de hardware.

### Incrementos propuestos de Fase 1 (no autorizados ni iniciados)

Cada incremento se hace como cambio pequeño después de permiso para toda la fase. Mantener estado compilable y comprobable tras cada cambio.

| Incremento | Cambios concretos | Comprobación de salida y rollback |
|---|---|---|
| 1. Git y línea base | Resolver `.git` vacío con autorización; conservar intactos los archivos; registrar baseline del scaffold | `git status/diff`, `cargo check --locked`, `pnpm check`, `pnpm build`; revertible sin perder docs |
| 2. Toolchain/CI mínimo | Fijar toolchain compatible y Node/pnpm por documentación, agregar CI Linux/Windows/macOS build-only y cache segura | cargo metadata/locked check y pnpm frozen check/build; cada target etiquetado compiled-only |
| 3. Cargo workspace compacto | root workspace `resolver=3`; unir package `src-tauri` existente sin mover frontend; crear `linuxready-core` library con módulos domain/application/ports | `cargo metadata --locked`, check por miembro, `pnpm tauri info`, Tauri build Linux; comparar `build.rs`, tauri config y target dirs |
| 4. Contratos fundamentales | availability/error/time/evidence/task DTOs discriminados, `schemaVersion`, unit/provenance types; generar/compartir TS vía schema acordado | roundtrip fixtures Rust/TS, golden JSON, unknown/partial/error checks, sin IPC arbitrario |
| 5. IPC + shell endurecido | command allowlist mínimo, event types, input limits/cancel task API abstracta; remover permisos Tauri de scaffold no requeridos tras revisión | revisión capabilities y origin, prueba IPC allow/deny, CSP evalúa producción y dev; sin remote network |
| 6. UI foundation | Tailwind 4 y shadcn-svelte compatibles con el repo real; tokens semánticos, estructura navegación vacía, temas/locale es/en, accesibilidad | pnpm check/build, keyboard/theme smoke; no pantallas funcionales ni detectores |
| 7. Persistencia mínima | SQLx SQLite solo si pin/features/licencias aprobados; una migración metadata/preferences/sessions vacía; repositorio Rust | migrate up/rollback con DB temporal, FK/schema version, corruption/open failure; sin sensor time-series |
| 8. Observabilidad + errores | thiserror boundary y tracing redacted, stable error codes/message keys y cancel/partial result handling | fixtures de serialización/log redaction y check workspace; evitar PII |
| 9. Aceptación Fase 1 | cerrar security review/CSP, accessibility, migration and platform matrix; fijar debt/next gates | CI compile + GUI smoke por runner disponible; informe de límites; no compat/hardware claims |

- Internacionalización: UI catalogs es/en en frontend; Rust transporta `messageKey` y params tipados. Añadir locale Rust solo para salida CLI si se justifica.
- CSP inicial por evaluar, no aplicar todavía: `default-src 'self' asset:; connect-src ipc: http://ipc.localhost; img-src 'self' asset: http://asset.localhost data: blob:; font-src 'self' data:; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'`. Tauri inyecta nonce/hash para bundles; ajustar sources tras dev/prod smoke y probar si se puede eliminar `unsafe-inline`. Sin origins remotos. Fuente: [Tauri CSP](https://v2.tauri.app/security/csp/).
- Calidad/CI: incorporar gradualmente `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `pnpm check`, `pnpm build`, native smoke y contract fixtures. Estas acciones requieren autorización Fase 1, no forman parte de esta investigación. `cargo-deny`/`cargo-audit` y SPDX/CycloneDX SBOM se habilitan tras fijar policy; no demuestran ausencia de vulnerabilidades.

## Fase 2 — LinuxReady Discover

- Objetivos: read-only inventory initial adapters, Linux first then Windows/macOS capability gated.
- Alcance: CPU/SO/PCI/USB/GPU/display/network/storage basics and provenance; no SMART health guarantees.
- Dependencies: phase 1, physical test matrix.
- Deliverables: per-capability DTO, CLI/GUI inventory, fixtures/reports.
- Risks: driver/permissions/virtualization, identifiers/privacy.
- Entry: ports/platform CI; exit: supported per explicit SKU/device tests, partial errors and WSL labels accepted.
- Tests: unit/golden/adapters, VM and hardware by classes; R/D/H evidence.

### Estado de ejecución (2026-11-29)

- F2.1 contratos compartidos y cancelación/timeouts: implementado en rama dependiente `feat/phase-2-discover`; 8 tests del crate pasan.
- F2.2 Linux OS: recopilador real mediante `std`, os-release, procfs/sysfs; evidencia WSL guest inspeccionada. Windows/macOS están explícitamente incompletos y sin validación cruzada.
- Próximo: completar recopilación OS nativa Windows/macOS y orquestador/persistencia/IPC/UI según incrementos, luego F2.3. No iniciar Diagnose ni posteriores.

## Fase 3 — LinuxReady Diagnose

- Objectives: bounded metrics, sensors, storage health, diagnostics hypotheses.
- Scope: read-only sensor adapters, short histories, explainable diagnostic rules; no automated remediation.
- Dependencies: Discover capabilities, data retention/security review.
- Deliverables: sample sessions, alerts, rules trace.
- Risks: thermal inaccuracies, DB growth, false diagnoses.
- Entry/exit: rates/quotas/consent ready; sensor references tested; every health claim has source, unknown supported, no unsafe writes.
- Tests: simulator, time/cancel/load, DB growth and physical sensor validation.

## Fase 4 — LinuxReady Compatibility

- Objectives: offline deterministic evaluator and initial curated catalog Ubuntu/Debian/Fedora/Mint/openSUSE.
- Scope: hardware/driver/distro/kernel/arch evidence rules; separate dimensions, no score.
- Dependencies: evidence governance, source/license policy, verified signatures/catalog pipeline.
- Deliverables: rule schema/catalog snapshots/explanations.
- Risks: stale/conflicting evidence and overclaim.
- Entry/exit: rule schema and ownership approved; blocker logic/expiry/signatures/conflicts reproducible and UNKNOWN safe.
- Tests: unit/property/golden, signature negative tests, curated human review.

## Fase 5 — LinuxReady Migration and Live Probe

- Objectives: planner, checklists, alternatives, read-only portable Live assessment.
- Scope: import/export, guided functionality and comparison.
- Dependencies: compatibility catalog, file parser security, Linux packaging.
- Deliverables: probe binaries, schema, import UX, report.
- Risks: false certification, physical interactions, ABI differences.
- Entry/exit: format security-reviewed; actions are opt-in and never change system; Linux Live hardware validation.
- Tests: parser fuzz/quotas, distro VMs, real Live boot/hardware.

## Fase 6 — Benchmark Lab

- Objectives: reproducible, short, safe CPU/memory/storage/hash suites.
- Scope: no destructive tests; GPU and energy only later if viable.
- Dependencies: workload policies, consent, telemetry accuracy.
- Deliverables: suite metadata, cancellation, comparison.
- Risks: heat/wear/variance and misleading cross-OS results.
- Entry/exit: safety budget and methodology approval; bounded storage write/cancel/cleanup; reproducible same-host repeated runs.
- Tests: deterministic harness, watchdog, thermal abort, hardware variance.

## Fase 7 — LinuxReady Technician

- Objectives: independent CLI, batch profiles, JSON/CSV/HTML and session comparison.
- Scope: no remote fleet; anonymization and local files.
- Dependencies: shared core stable and report schemas.
- Deliverables: CLI docs, output compatibility/versioning.
- Risks: CLI output/support contract, batch memory exhaustion.
- Entry/exit: profile limits and exit codes documented; output contracts stable and privacy preview in GUI where appropriate.
- Tests: integration snapshots, shell quoting/fuzz, batch/large dataset.

## Fase 8 — security, platform validation, packaging and publication

- Objectives: release quality; complete Windows/Linux/macOS matrix and supply chain.
- Scope: audit capabilities, signer/notarization, installers/update only if approved.
- Dependencies: physical tests, license choice approval, release credentials/account.
- Deliverables: signed artifacts, SBOM, docs, support policy.
- Risks: certificate cost, API/OS variation, third-party obligations.
- Entry/exit: triage critical findings, install/uninstall/upgrade verified, no CI-only claims.
- Tests: penetration/review, target VM/hardware, reproducibility, sign/verify all artifacts.

## Fase 9 — ampliaciones futuras

- Objectives: optional AI, fleet/refurbishment, community KB, plugins, multiple devices/economic lifecycle.
- Scope: only separate approved capabilities; external sharing/remote control not implicit.
- Dependencies: opt-in governance, threat/privacy review, sandbox/identity service, source rights.
- Deliverables: independent ADRs/products.
- Risks: data exposure, code execution, operational costs and biased valuation.
- Entry/exit: each extension has user need/security scope; testing/private data governance approved.
- Tests: extension-specific threat model, permission sandbox, tenant/data isolation, economic model validation.
