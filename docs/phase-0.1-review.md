# Revisión de Fase 0.1

**Resultado recomendado para iniciar Fase 1: CONDITIONAL GO.** La dirección es técnicamente viable; Fase 1 no se inició y exige aprobación explícita. Se recomienda resolver primero el baseline Git. El usuario confirma que el frontend default se ve en navegador, pero que la ventana nativa Tauri no abrió.

## Resumen ejecutivo

- Se auditaron los 38 documentos previos por coherencia, trazabilidad, fuentes, interfaces y criterios, con mapa requisito→documento→evidencia→estado en [`research/phase-0-coverage-matrix.md`](research/phase-0-coverage-matrix.md).
- El scaffold preservado pasa `pnpm check`, `pnpm build`, `svelte-kit sync` y `cargo check`. `cargo check` fue muy lento en esta sesión (28 min 01 s), aunque terminó con código 0.
- Tauri info encontró Debian 12, WebKitGTK, GTK/librsvg y toolchain; la consulta de nuevas versiones falló por DNS de crates.io. `pnpm tauri dev` en el sandbox no abrió la app por EPERM al enlazar Vite. El usuario confirma que en su terminal ve la plantilla default en navegador, pero no abrió la ventana nativa; no valida WebView ni IPC. El error de su ejecución nativa no está disponible.
- `.git` está vacío e inválido, no hay repositorio padre conocido y Git no registra cambios. Reparación local antes de código queda como blocker de Fase 1; no se inició repo remoto.
- Arquitectura: Workspace con `src-tauri` existente y un `linuxready-core` inicial, domain/application como módulos, adapters/CLI/Probe separados solo cuando su frontera sea real. Contratos IPC deben usar eventos union discriminada y tiempo/evidencia explícitos.
- Prioridades propuestas: P0 Windows 11 x64, Linux x64 (Debian 12 baseline), macOS Apple Silicon macOS 11+; P1 macOS Intel 10.15+ provisional, Windows 10 heredado condicionado, Linux ARM64; P2 Windows ARM64. Build, ejecución, validación funcional y física se reportan como niveles distintos.
- Código propio preferido `MIT OR Apache-2.0`, no aprobado. Catálogo Ubuntu, Linux Hardware Database, fabricantes y catálogos distro no se redistribuyen hasta resolver términos. IDs PCI/USB se pueden evaluar con sus avisos/licencias de snapshot.

## Resultados de entorno y comandos

El registro completo está en [`research/scaffold-validation.md`](research/scaffold-validation.md). Recursos del host no estaban agotados: 5.6 GiB de memoria disponibles, 929 GiB en filesystem, WebKitGTK/GTK/librsvg y build tools instalados. PATH Linux usa Node v22.23.4. NVM también contiene Node v24.22.3 y alias default `22`, lo que explica probablemente la diferencia entre terminales. No se reinstaló/actualizó herramienta ni se usó sudo.

| Comprobación | Resultado verificable | Limitación |
|---|---|---|
| `svelte-kit sync` | exit 0, 59.9 s | El intento con timeout 45 s fue demasiado corto. |
| `pnpm check` | exit 0, ~49 s; 0 errores/0 warnings | Frontend type diagnostics, no Tauri runtime. |
| `pnpm build` | exit 0, 60.5 s; build estático creado | No ejecuta la app nativa. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` | exit 0, Cargo informó `Finished dev profile` en 28 min 01 s | Primera compilación pesada de dependencies gtk/webkit/tao/wry/tauri; no equivale a test/runtime. |
| `pnpm tauri info` | salida parcial de entorno | DNS `Temporary failure in name resolution` para crates.io; cancelado tras ~2 min (130). |
| `pnpm tauri dev` (sandbox) | exit 1 después de ~1 min 25 s | Vite `listen EPERM 127.0.0.1:1420`; sandbox impide bind. |
| Vista del usuario (terminal habitual) | código/duración no reportados | El navegador muestra el frontend default, pero no abrió la ventana nativa; no equivale a ejecución Tauri. stderr de ese intento no disponible. |

## Auditoría, contradicciones y ajustes

1. Se corrigió el reporte histórico inconcluso: comandos completos de frontend y Rust terminaron; la demora no probaba bloqueo. El tiempo de Rust sí es un coste medido real de este host.
2. `TaskEvent.payload: unknown` era incompatible con IPC tipado; se sustituyó en el contrato conceptual por una unión discriminada.
3. La ausencia de instante en observación importada necesita razón y conservar hora de importación separada de hora de captura.
4. `VERIFIED` debe informar si es certificación de tercero o prueba funcional local; no son la misma autoridad.
5. Git vacío y `.gitignore` incompleto se documentan; no se tocaron.
6. Roadmap concreta la primera arquitectura Workspace/contratos/frontend/CSP/SQLite, sin iniciar implementación.
7. Los 38 documentos mantienen trazabilidad; 3 ADR permanecen PROPOSED. Ningún competitor claim se considera benchmark comparativo. No se atribuyó inexistencia a una función que no estuviera documentada.

## Selección progresiva, derechos y validación física

El core Fase 1 solo necesita los serializadores ya presentes y candidatos mínimos de error/observabilidad/persistencia que deben aprobarse en cada incremento. `sysinfo` y APIs específicas se evalúan para Discover; udev/rusb/battery quedan condicionados a capacidad; NVML/wgpu pospuestos; `clap` al CLI; herramientas `cargo-deny`, `cargo-audit` y SBOM se incorporan al diseño de calidad cuando haya policy. No se añade ninguna dependencia aquí.

Para datos: preferir links y metadatos propios. PCI IDs declara dual GPL-2-or-later/BSD-3-Clause; revisar aviso de snapshot USB IDs. La certificación Canonical está documentada y tiene API, pero bulk republication no está autorizada por evidencia revisada; los términos/dataset de LHDB siguen UNKNOWN; LVFS puede redistribuir firmware bajo su acuerdo de vendor pero esa autorización no se traslada a LinuxReady. Sin scraping indiscriminado.

Validación progresiva: fixtures/adapters simulados en Debian WSL2; CI por target; máquinas virtuales para arranque/OS API; smoke nativo; hardware físico para cada capacidad anunciada; programas comunitarios controlados posteriormente. WSL2 nunca se presenta como Linux bare metal.

## Pendientes clasificados

- **BLOCKER_PHASE_1:** repo Git local válido y baseline; aprobación explícita de la fase; entender por qué Tauri no abre su ventana en la terminal habitual antes de tomar el scaffold como smoke nativo; elegir dependencias al comenzar cada incremento.
- **BLOCKER_MODULE:** rights de los datasets antes de importarlos; adapters, permisos y APIs antes de anunciar una capacidad; catálogo signed/anti-rollback antes de update.
- **BLOCKER_RELEASE:** aprobar licencia del código propio (MIT OR Apache-2.0 preferida, no definitiva); mínimos finales de OS; instalación de artefactos por target; signing/notarization; advisories+transitive license closure+SBOM; hardware físico por capacidad publicitada.
- **NON_BLOCKING:** no disponer de hardware de todas las plataformas para iniciar core/fixtures/CI; exactitud universal de sensores (se representa parcial/unknown); PDF, GPU/energy benchmark y funcionalidades de fase futura.

## Plan Fase 1

Los incrementos compilables, cambios y criterios están en [`roadmap.md`](roadmap.md). Orden: baseline Git; toolchain/CI; workspace compacto; DTO versionados; IPC/capabilities/CSP; frontend Tailwind/shadcn/i18n/a11y; SQLite mínima; observabilidad y errores; aceptación. Reutilizar SvelteKit ya presente; no volver a migrarlo/regenerarlo. Cada crate/dependencia nueva requiere consumidor y revisión de licencia/MSRV/features. Todo el plan queda en estado propuesto hasta aprobación.

## Cobertura y límites

Se cubrió la auditoría documental y el scaffold en el único entorno disponible. Web search comprobó páginas primarias actuales en fecha de corte, pero los términos legales completos y advisories transitivos de futuros pins no se evaluaron legalmente ni sobre un lockfile futuro. Sin hardware Windows/macOS y sin bare-metal Linux no existe evidencia física de compatibilidad. Git es inválido y la ventana Tauri no abrió (aunque el usuario vio la página web default); ambos quedan en gates separados. Estas limitaciones están asignadas, no ocultas bajo un GO general.
# Revisión de Fase 0.1 — cierre actualizado

La evidencia del scaffold se completa con el smoke nativo confirmado por el usuario (ver `research/scaffold-validation.md`). La ejecución gráfica no fue reproducida por Codex en el sandbox y no aporta evidencia sobre hardware o plataformas distintas.

Se amplió `.gitignore` para artefactos y dependencias, conservando lockfiles. La identidad Git está configurada, pero el sandbox impide escribir en `.git`; no se creó repositorio/commit baseline. Fase 0.1 queda cerrada en investigación; Fase 1 está autorizada y espera que `git init -b main` y el baseline se completen en un entorno con `.git` escribible.

