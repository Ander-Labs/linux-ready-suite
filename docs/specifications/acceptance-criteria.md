# Criterios de aceptación de Fase 0 / 0.1

Fase 0 se acepta cuando:

1. [x] Se auditaron 38 documentos de Fase 0 por contenido, contradicciones, criterios, evidencia y trazabilidad (no solo archivos/enlaces); mapa de cobertura actualizado.
2. [x] Scaffold original verificado sin regenerar/migrar; `pnpm check`, `pnpm build`, `svelte-kit sync` y `cargo check --locked` tienen resultados y límites medidos.
3. [x] Entorno, Node/NVM discrepancy, recursos, WebKitGTK/WSLg, DNS, Git vacío y `.gitignore` documentados.
4. [x] P0/P1/P2 propuesta con pisos por plataforma y distinción target/compile/execute/functional/physical.
5. [x] Dependencias clasificadas progresivamente por fase y auditores/SBOM evaluados; pin/advisory/full transitive closure queda para cada selección.
6. [x] Licencias de código/docs/UI/icons/datasets separadas; derechos ambiguos permanecen UNKNOWN y prohíben bulk redistribution hasta clearance.
7. [x] Arquitectura de core mínimo, IPC discriminado, disponibilidad/tiempo/evidencia, errores parciales, cancelación y CSP propuesta quedan documentados; cambios todavía PROPOSED.
8. [x] Roadmap de Fase 1 incremental compilable actualizado; fases posteriores incluyen gates, riesgos y pruebas.
9. [x] Todos los ADR siguen PROPOSED; no se añadió dependencia, no se modificaron manifests/config, no se inició implementación ni Fase 1.
10. [~] `pnpm tauri info` fue parcial por DNS; `pnpm tauri dev` falló en sandbox por EPERM. Usuario confirma que el navegador muestra el frontend default, pero la ventana nativa no abrió; smoke Tauri sigue sin validar.
11. [~] No hay validación física de Windows/Linux bare-metal/macOS; esto es BLOCKER_RELEASE por plataforma/capacidad, no bloqueo para la infraestructura común.

**Estado Fase 0.1:** investigación documental y comandos scaffold terminados con sus límites; revisar `../phase-0.1-review.md`. Los unknowns de licensing/hardware están asignados a módulos/releases y no impiden un core. Git válido y confirmación del smoke gráfico pertenecen a BLOCKER_PHASE_1. Todos los ADR siguen PROPOSED.
