# Revisión de Fase 0

**Resultado recomendado para iniciar Fase 1: CONDITIONAL GO**, una vez que exista una línea base Git válida y el usuario dé aprobación explícita. No se ha iniciado Fase 1. La auditoría Fase 0.1 ya cubre los pendientes arquitectónicos/documentales; derechos de catálogos y hardware físico son gates de módulos/releases posteriores.

## Estado del scaffold y evidencia

La plantilla original Tauri 2 + SvelteKit 2 + Svelte 5 + TypeScript usa adapter-static/fallback SPA, `frontendDist: ../build`, CSP `null` y capabilities `core:default`/`opener:default`. No se regeneró ni modificó manifiesto/configuración. Debian 12 WSL2 x86_64; Rust/Cargo 1.99.1; Node 22.23.4; npm 10.9.9; pnpm 12.23.0. NVM también contiene 24.22.3; el alias `default` es 22, explicando probablemente el Node observado en terminal distinta.

`pnpm check` concluyó con 0 errores/0 warnings (~49 s); `pnpm build` terminó con código 0 en 60.5 s y `adapter-static` escribió `build/`. `cargo check` y `pnpm tauri info` tienen duración/código final en `research/scaffold-validation.md`. Tauri info reconoció WebKitGTK/Rust, pero avisó que no pudo resolver DNS a crates.io; se canceló el retry (130), así que esa salida es parcial. La configuración WSLg y dependencias Tauri están presentes. La ventana gráfica aún requiere ejecución y confirmación visual.

`.git` es un directorio vacío no válido; Git no reconoce el proyecto y no se encontró repositorio padre en las rutas investigadas. No se inicializó, eliminó ni publicó nada. `.gitignore` cubre `node_modules`, `build`, `.svelte-kit` y env files, pero falta `target`, bases de datos locales, logs y temporales. Registrar reparación propuesta antes de cambios de código.

## Viabilidad y arquitectura

Técnicamente viable como producto local por capacidades, con incertidumbre y fallos parciales explícitos, sin proclamar cobertura universal. Se recomienda Cargo Workspace mínimo: miembro Tauri existente y un `linuxready-core` con módulos domain/application/ports; añadir crates de adapter, infrastructure, CLI y Live Probe únicamente al tener consumidores y frontera justificable. No es necesario dividir domain/application inicialmente. SQLite+SQLx, Tauri IPC tipado, reglas declarativas y cancelación son compatibles con los requisitos, sujetos a criterios Fase 1.

Tres correcciones conceptuales quedaron propuestas en los DTO antes de congelarlos: `TaskEvent` usa unión discriminada; tiempo importado ausente usa variante con razón; certificación externa se distingue de prueba funcional local. Materializar y verificar Rust/TypeScript parity en Fase 1. `csp: null` debe cambiarse durante Fase 1 después de revisar/dev-smoke con CSP restrictiva basada en Tauri.

## Plataforma y validación

P0 propuesto: Windows 11 x86_64, Linux x86_64 (Debian 12 baseline), macOS ARM64 (macOS 11+). P1: macOS Intel (10.15+ provisional), Windows 10 x86_64 legado solo si se acepta el fin de soporte y un canal soportado/ESU/LTSC, Linux ARM64 (Debian 12 baseline). P2: Windows ARM64. WSL2/WSLg es virtualizado, no Linux bare metal. Separar objetivo, compilado, ejecutado, validado funcionalmente y validado físicamente. Ver política de soporte.

`pnpm check`/build y `cargo check` comprueban scaffold en este host; no detectan hardware. `pnpm tauri dev` no inició porque el sandbox rechazó el bind loopback. El usuario confirma la vista default en navegador, pero la ventana nativa no abrió; su salida de error sigue pendiente. No se hizo prueba de sensor/SMART/USB, benchmark, VM externa ni equipo físico. Ausencia de equipos para todas las plataformas no bloquea el core, fixtures ni CI; sí bloquea claims de compatibilidad física.

## Pendientes clasificados

- **BLOCKER_PHASE_1:** crear o reparar el repo Git local y registrar baseline del scaffold; aprobación explícita del usuario; diagnosticar por qué la ventana nativa Tauri no abrió en la terminal habitual; elegir crates al entrar en cada incremento y materializar contratos corregidos. Los cambios de Git no se realizaron por el alcance de Fase 0.1.
- **BLOCKER_MODULE:** confirmar derechos y método autorizado antes de ingerir Ubuntu Certified, Linux Hardware Database, fabricantes y catálogos distro; API/permisos por capacidad; firma/anti-rollback antes de catálogo actualizable.
- **BLOCKER_RELEASE:** aprobar licencia del código propio (MIT OR Apache-2.0 preferida), final OS floor, runners/pruebas nativas, firma/notarización, SBOM/avisos, prueba física para cada capacidad que se anuncie.
- **NON_BLOCKING:** validación en todos los equipos físicos para construir infraestructura común; reporte PDF; benchmark GPU/energía; AI/fleet/plugins; replicación de datos externos.

No se afirma que LinuxReady supere a HWiNFO/AIDA64 u otros. La diferenciación por evidencia explicable, compatibilidad Linux y migración sigue siendo hipótesis.

## Documentos y ADR

La trazabilidad y auditoría de contenido están en `research/phase-0-coverage-matrix.md`; resultados detallados del entorno en `research/scaffold-validation.md`; shortlist de crates y datos/licencias en sus matrices dedicadas. Los tres ADR continúan `PROPOSED` y requieren aprobación. El resultado CONDITIONAL GO significa que la Fase 1 es técnicamente razonable después de los gates indicados; no autoriza su inicio.
# Revisión de Fase 0 — cierre actualizado

La validación del scaffold quedó cerrada tras la confirmación explícita del usuario de que `pnpm tauri dev --verbose` abrió la ventana Tauri nativa en su terminal habitual de Debian WSL. La evidencia y su límite de procedencia constan en `research/scaffold-validation.md` y `research/evidence-register.md`.

El resultado no representa validación de hardware físico ni compatibilidad multiplataforma. El fallo EPERM anterior corresponde al sandbox de ejecución.

Fase 0 y 0.1 se consideran cerradas documentalmente. La inicialización Git autorizada no pudo ejecutarse porque el sandbox monta `.git` en solo lectura; no se creó `main` ni commit baseline. Fase 1 permanece autorizada pero su inicio espera baseline válido.

