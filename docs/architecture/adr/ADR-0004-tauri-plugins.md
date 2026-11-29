# ADR-0004: selección y encapsulación de plugins oficiales de Tauri

- Estado: **ACCEPTED for Phase 1 Desktop shell; future plugin evaluations proposed**
- Fecha: 2026-11-28
- Contexto: evaluar reutilización de funcionalidades de shell sin añadir autoridad al frontend, duplicar core o acoplar CLI/Live Probe a Tauri. El workspace declara MSRV 1.85, mientras que la rama oficial Tauri plugins v2 declara Rust 1.90 mínimo.
- Decisión: integrar `tauri-plugin-single-instance` y `tauri-plugin-window-state` únicamente en el adaptador Desktop, target Windows/macOS/Linux, resolviendo releases v2 estables y actualizando el MSRV del workspace a 1.90. Single Instance se registra primero y la segunda ejecución desminimiza, muestra y enfoca `main`. Window State persiste la geometría de ventana; preferencias de producto siguen en SQLite/SQLx. No se habilitan permisos de plugin en capabilities ni guest JS APIs. Los demás plugins se dejan para las fases asignadas en `tauri-plugin-strategy.md`; no se instalan anticipadamente.
- Alternativas: reimplementar guard singleton y guardado/restauración de ventana con APIs Tauri core; integrar permisos frontend y bindings JS; mantener MSRV 1.85 y excluir los plugins actuales.
- Consecuencias: se reduce código de ciclo de vida de ventana y se alinea el MSRV con requisitos oficiales. Añade dependencias Desktop acotadas y sube el MSRV declarado, lo que afecta a contribuyentes/build runners. Se deben validar los casos de ventana en OS reales. Otros módulos siguen Rust-first y Tauri-independent.
- No decisiones: SQLite permanece SQLx Rust; CLI usa Clap; tracing mantiene observabilidad; IPC continúa tipado; no Tauri SQL ni Shell genérico. Logging/Store no aportan capacidades necesarias frente a la infraestructura actual.
- Evidencia de versiones al aceptar: `tauri-plugin-single-instance 2.5.5`, `tauri-plugin-window-state 2.5.0`; ver `Cargo.lock` y matriz de `tauri-plugin-strategy.md`.
