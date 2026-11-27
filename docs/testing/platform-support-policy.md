# Política de soporte de plataforma

**Estado:** propuesta P0/P1/P2; no equivale a soporte ya probado. Los mínimos son una frontera inicial de producto, no promesa de capacidades de cada API. Revisar con SDK/compiler y matriz de releases al configurar CI.

## Prioridad y piso inicial propuesto

| Prioridad | Target producto | Piso de SO propuesto | Motivo/limitación |
|---|---|---|---|
| P0 | Windows 11 x86_64 | Windows 11 x64 | Meta primaria; WebView2 runtime requerido. Tauri prerequisites contemplan Windows más viejo; Rust MSVC Tier 1 actual exige Windows 10 o superior. Windows 11 ofrece base soportada para release inicial. |
| P0 | Linux x86_64 nativo | Debian 12 x86_64 como baseline CI/paquete inicial; otras distros compatibles se deciden por paquetes ABI/dependencias | No hay un único mínimo “Linux” de Tauri: requiere webkit2gtk-4.1, GTK3 y libs distro. Rust GNU x86_64 Tier 1 documenta kernel 3.2+/glibc 2.17+, insuficiente para garantizar la versión de WebKitGTK. Baseline Debian 12 hace el release reproducible. |
| P0 | macOS Apple Silicon ARM64 | macOS 11 Big Sur+ | Rust `aarch64-apple-darwin` documenta macOS 11+; Tauri Desktop macOS requiere toolchain Xcode. APIs usadas pueden subir el deployment target posteriormente. |
| P1 | macOS Intel x86_64 | macOS 10.15 Catalina+ provisional | Tauri prerequisites documentan Catalina+; Rust target permite menor, pero release efectivo depende SDK, WebKit y APIs elegidas. Validar runner/ejecución Intel real o VM con backend compatible. |
| P1 | Windows 10 x86_64 legado | Windows 10 22H2 con ESU o LTSC soportado, si policy de producto lo admite | Rust MSVC target actual exige Windows 10+; WebView2 existe desde Windows 10 1803 según Tauri. Windows 10 general terminó soporte el 2025-10-14; solo mantener canal legado si seguridad/soporte extendido están explícitos. |
| P1 | Linux ARM64 nativo | Debian 12 ARM64 como baseline propuesto | Rust `aarch64-unknown-linux-gnu` Tier 1 indica Linux kernel 4.1+/glibc 2.17+; GUI/WebKit empaquetado y cobertura de adapters deben validarse por máquina/distribución. Live Probe headless puede tener ABI diferente. |
| P2 | Windows ARM64 | Windows 11 ARM64 | Rust target `aarch64-pc-windows-msvc` Tier 1; Tauri/WebView2/Build Tools y cada crate target deben compilar y ejecutar en host ARM nativo o runner. No prometer emulación x64 como validación ARM. |

## Qué significan las etiquetas de validación

Cada fila de matriz de release llevará estados independientes, con commit/version, fecha y log/artifact:

1. **Objetivo:** release pretende admitir el target y declara mínimo.
2. **Compilado:** toolchain produjo artefacto para target; no prueba runtime ni APIs.
3. **Ejecutado:** arranque/smoke y cierre en OS/arch declarados; VM/runner se identifica.
4. **Funcionalmente validado:** prueba de capacidades con fixtures, fallos/permiso, app nativa y resultado reproducible; no equivale a hardware físico.
5. **Validado en hardware físico:** modelo/IDs y funciones exactas comprobados en dispositivo real; registrar periféricos, versión OS/kernel/driver y protocolo.

No promover automáticamente un nivel al siguiente. CI cross-compile cuenta solo como compilado. Una prueba de VM cuenta como ejecutado/funcional en VM con evidencia y no como físico.

## Matriz de ejecución práctica

| Entorno | Compilar | Ejecutar GUI | Validar adapters | Validar hardware físico |
|---|---|---|---|---|
| Debian 12 WSL2 (actual) | Linux x64 nativo para WSL; cross-target sujeto a linker/sysroot | Sí, si WSLg funciona; requiere confirmación visual | Fixtures y datos WSL virtuales únicamente; no bare metal | No |
| Linux x64 CI (Debian 12) | Sí, artefacto Linux | Smoke GUI requiere display virtual o runner con desktop | adapters simulados/VM; API integrada depende dispositivos | No |
| Windows CI x64 | Sí con MSVC/SDK | Puede arrancar con WebView2 en runner desktop configurado; fijar smoke | API tests para mocks y VM/runner; acceso a hardware real limitado | No |
| macOS CI arm64/intel | Sí en runner Apple arch correspondiente | Sí, smoke bajo runner permitido/configurado | APIs y simuladores limitados; no emular sensores/periféricos | No |
| VM Linux/Windows/macOS | Sí o probar artefacto de CI | Sí cuando GUI/firmware VM lo permite | funciones virtuales de esa VM | No; reportar virtualidad |
| Bare metal Windows/Linux/macOS | Sí en host/runners pertinentes | Sí | APIs específicas y dispositivos instalados | Sí, solo para equipo/capacidades documentadas |
| Linux Live USB (Live Probe) | Build reproducible por ABI/arch objetivo | Terminal o GUI mínima según diseño | probar periféricos con pasos guiados | Sí, solo sesión arrancada y capacidades probadas |

## Dependencias de versión y fuentes

- Tauri v2 prerequisites: Windows 7+ listado por framework, WebView2 Windows 10 1803+, macOS Catalina 10.15+, dependencias Linux por distribución. Esto no basta para target actual: Rust MSVC actual establece Windows 10+; Apple ARM exige macOS 11; APIs propias pueden imponer pisos nuevos.
- Rust platform support: `x86_64-pc-windows-msvc`/`aarch64-pc-windows-msvc` Tier 1 Windows 10+; `aarch64-apple-darwin` Tier 1 macOS 11+; `x86_64-apple-darwin` macOS 10.12+; Linux GNU x86_64 kernel 3.2/glibc 2.17 y arm64 kernel 4.1/glibc 2.17 según target matrix.
- WSL2/WSLg se etiqueta explícitamente como virtualizado/híbrido. La app puede validarse como GUI Tauri bajo WSLg pero no puede usar eso como evidencia Linux bare-metal.

## Gate de release

Stable release por target requiere al menos: CI reproducible compilado + instalación/arranque/actualización/reversión/uninstall probados según formato; seguridad y permisos revisados; smoke/funcional nativo por SO/arch; prueba física de capacidades que se anuncien como compatibles; declaración visible de unknowns. Capacidades limitadas a VM/fixture no se etiquetan como detección física. Actualización firma/notarización y SBOM se gatean en `distribution/packaging-strategy.md`.

Fuentes: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), [Tauri macOS bundle](https://v2.tauri.app/distribute/macos-application-bundle/), [Rust platform support](https://doc.rust-lang.org/rustc/platform-support.html), [Rust Windows MSVC details](https://doc.rust-lang.org/nightly/rustc/platform-support/windows-msvc.html), [Microsoft Windows 10 EOS](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro).
