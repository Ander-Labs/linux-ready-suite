# Matriz de cobertura y trazabilidad de Fase 0.1

**Corte:** 2026-11-26. Estado de un requisito y fuerza de evidencia son conceptos separados. `VERIFIED` indica inspección/prueba directa local; `SUPPORTED` documentación primaria; `PROPOSED` diseño aún no implementado; `UNKNOWN` falta prueba o derecho de uso; `BLOCKED` una dependencia externa impide avanzar.

## Cobertura de los 38 documentos existentes

| Grupo documental | Archivos revisados | Auditoría de coherencia |
|---|---|---|
| Arquitectura y decisiones | `architecture/system-architecture.md`, `cargo-workspace-design.md`, `dependency-graph.md`, `ipc-contracts.md`, `data-model.md`, `architecture/adr/ADR-0001-modular-core.md`–`ADR-0003-persistencia-sqlite.md` | Dirección consistente: monolito modular, capas y pocos crates. Durante auditoría se actualizó contrato conceptual de evento a unión discriminada y fuente temporal importada con razón; implementar/generar esos tipos en Fase 1. ADR siguen PROPOSED. |
| Producto y aceptación | `specifications/functional-spec.md`, `technical-spec.md`, `non-functional-requirements.md`, `module-catalog.md`, `acceptance-criteria.md` | Los seis módulos están cubiertos. Alcance funcional de Technician incluye PDF condicional, coherente con el catálogo. Aceptación de Fase 0 se marcaba casi completa antes de validación de scaffold; este documento reemplaza esa lectura: cierre documental condicionado a Git, rights review y límites de plataforma. |
| Compatibilidad | `compatibility/compatibility-engine.md`, `knowledge-base-design.md`, `evidence-policy.md` | Estados, regla bloqueante, incertidumbre, origen, caducidad y firma data-only son coherentes. “VERIFIED” puede originarse en certificación oficial o prueba local, dos clases que deben seguir diferenciadas en UI y reporte (la etiqueta no puede sugerir certificación cuando es prueba local). Derechos de catálogo son blocker de ingestión, no del core. |
| Adaptadores, plataforma y entorno | `architecture/platform-capabilities.md`, `research/native-apis.md`, `research/wsl-limitations.md`, `research/environment-audit.md` | La división por API/capacidad evita asumir datos universales. Requiere nuevos pisos de SO y política de prueba en `testing/platform-support-policy.md`. WSL queda explícitamente virtualizado. |
| Competencia, dependencias y fuentes | `research/competitor-analysis.md`, `rust-libraries.md`, `official-sources.md`, `evidence-register.md` | El análisis distingue “no documentado” de “inexistente” y no afirma superioridad. La matriz previa aún no resolvía gradualmente qué crates pertenecen a cada fase; se agrega en `dependency-selection-matrix.md`. Datos de Canonical/comunidad/fabricantes no tienen licencia de redistribución general demostrada. |
| Seguridad, datos y ejecución | `security/threat-model.md`, `privacy-design.md`, `permissions-model.md`, `migration/live-probe-design.md`, `benchmarks/benchmark-methodology.md` | Alineados con local-first, no root, importación acotada, no destructivo y export explícito. Requiere validación posterior de cuotas, parsing y límites de tareas. |
| UI, pruebas y distribución | `ui/information-architecture.md`, `ui/frontend-design.md`, `testing/test-strategy.md`, `testing/hardware-validation-matrix.md`, `distribution/packaging-strategy.md` | Estrategia distingue build de evidencia de hardware; tabla de soporte por fase se precisa abajo. PDF/E2E nativo permanecen propuestas sujetas a prototipo. Firma/notarización y costos son release blockers, no de Fase 1. |
| Plan y avance | `roadmap.md`, `checkpoint.md`, `phase-0-review.md` | Fases 0–9 y entradas/salidas existen. Se actualizan ahora para reflejar los builds que sí terminaron, el Git inválido y el plan concreto Fase 1. |

## Requisitos, documentos, evidencias y validación

| Requisito | Documentos fuente | Evidencia trazable | Estado de validación actual |
|---|---|---|---|
| Preservar scaffold y comprobar entorno | `research/environment-audit.md`, `research/scaffold-validation.md` | manifests/lockfiles/config leídos; comandos fechados en el nuevo registro | **VERIFIED** en este host para lint de tipos/build front-end/Rust check/Tauri info; ventana requiere confirmación visual del usuario |
| Seis módulos y límites de producto | `specifications/functional-spec.md`, `module-catalog.md`, `acceptance-criteria.md` | requisitos aprobados del brief y cobertura de cada módulo en catálogo | **SUPPORTED/PROPOSED**; especificación documental, no implementación |
| Arquitectura común Desktop/CLI/Probe | `architecture/system-architecture.md`, `cargo-workspace-design.md`, `dependency-graph.md` | grafo sin dependencia de UI en dominio; esbozo Cargo | **PROPOSED**, viable; workspace aún no creado |
| Interfaces nativas y estados por plataforma | `architecture/platform-capabilities.md`, `research/native-apis.md`, `testing/platform-support-policy.md` | docs oficiales Microsoft, Kernel, Apple, Tauri, Rust | **SUPPORTED**; sin validación funcional multiplataforma |
| No confundir WSL con hardware Linux | `research/wsl-limitations.md`, `research/environment-audit.md` | kernel `microsoft-standard-WSL2`, WSLg env/dispositivos en este host | **VERIFIED** detección del entorno; hardware físico **UNKNOWN** |
| Observaciones/evidencias parciales, IPC/data | `architecture/ipc-contracts.md`, `data-model.md`, `compatibility/evidence-policy.md` | modelos conceptuales revisados; hallazgos de `TaskEvent` y fecha opcional | **PROPOSED** con dos ajustes concretos pendientes antes de congelar contratos |
| Reglas de compatibilidad sin score único | `compatibility/compatibility-engine.md`, `knowledge-base-design.md` | precedencia de bloqueantes, UNKNOWN, regla data-only descritos | **PROPOSED**; validación determinista y firma en módulo Compatibility |
| Seguridad/privacy/privilegios | `security/*`, `architecture/ipc-contracts.md` | STRIDE, capacidades Tauri, permisos mínimos e import quotas | **PROPOSED**; CSP sigue null en plantilla y debe endurecerse antes de UI real |
| Crates, versiones, seguridad y licencia | `research/rust-libraries.md`, `research/dependency-selection-matrix.md` | manifests oficiales/docs.rs/repos enlazados; revisión de mantenimiento/licencias | **SUPPORTED** a nivel de shortlist; no auditoría exhaustiva de advisories ni licencia transitiva por lockfile |
| Catálogos y derecho de redistribución | `research/official-sources.md`, `research/license-and-data-rights.md` | PCI IDs dual GPL-2-or-later/3-clause BSD; Ubuntu API y LVFS docs; condiciones puntuales | **UNKNOWN** para bulk reuse de Ubuntu, LHDB, fabricantes y catálogos distro. Usar enlaces/IDs propios hasta autorización clara |
| Validación por target/arquitectura | `testing/hardware-validation-matrix.md`, `testing/platform-support-policy.md` | documentación Tauri/Rust; CI/build no prueba detectores | **PROPOSED**; Windows y macOS necesitan runners/mac hardware, Linux físico aún ausente |
| Empaquetado/licencias/firma | `distribution/packaging-strategy.md`, `license-and-data-rights.md` | documentación Tauri y vendors, sin firma local | **PROPOSED**; release blocker específico, no bloquea el core de Fase 1 |
| Fases y criterios verificables | `roadmap.md`, `specifications/acceptance-criteria.md` | entradas/salidas de fases | **SUPPORTED** como plan; los criterios de ejecución se concretan en actualización de roadmap |

## Discrepancias y corrección requerida

1. Los reportes anteriores clasificaban `cargo check` y SvelteKit como inconclusos. Los nuevos intentos terminaron exitosamente; la causa inmediata de la demora fue trabajo real de compilación/transformación y salida tardía, no una prueba de cuelgue. Los intentos previos se cortaron antes de dar un margen suficiente.
2. El hallazgo de `TaskEvent.payload: unknown` quedó corregido conceptualmente como unión discriminada versionada; aún se debe implementar y verificar Rust/TypeScript parity.
3. `TimeProvenance` ahora usa variantes separadas para captura/import con hora/import sin hora/derivación; la variante sin hora requiere razón no vacía. `source` debe incluir método/versión cuando se conozcan.
4. `VERIFIED` necesita subclasificar certificación de tercero frente a prueba local; no usar un único badge que sugiera el mismo nivel de autoridad.
5. `.gitignore` no cubre `target/`, logs, temporales ni bases de datos locales; el registro de Git propone una corrección para Fase 1. No se alteró el archivo en esta fase.
6. Las prioridades P0/P1/P2 no estaban fijadas en los docs previos; ahora se separan plataforma objetivo, compilada, ejecutada y probada.

## Criterio de cierre de auditoría

Los documentos existentes fueron leídos por su contenido, no solo por existencia/enlaces. Evidencias experimentales se limitan al host WSL actual. Las incógnitas de rights y hardware no invalidan el core arquitectónico, pero bloquean sembrar/republicar catálogos y declarar soporte de capacidad/plataforma.
