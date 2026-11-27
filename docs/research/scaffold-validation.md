# Validación del scaffold existente

## Actualización: ejecución nativa confirmada por el usuario

El usuario confirma que desde su terminal habitual de Debian WSL ejecutó `pnpm tauri dev --verbose` y vio abrirse la ventana nativa con la plantilla original. Reportó Vite 8.3.8 disponible en `http://127.0.0.1:1420/`, Cargo compilando el perfil dev en 1m02s y ejecución de `target/debug/linux-ready-suite`. Esta es evidencia declarada por el usuario, no una ejecución reproducida por Codex. La prueba sandbox anterior terminó en `EPERM` al enlazar loopback; no contradice el resultado de la terminal habitual.

El smoke confirma arranque y ventana nativa de la plantilla en ese entorno WSL. No valida inventario de hardware, sensores, funcionamiento de módulos, hardware físico ni compatibilidad de otros sistemas/plataformas.

**Fecha de registro:** 2026-11-26 (America/Lima). Comprobaciones limitadas a la plantilla, sin migración ni instalación. Duraciones medidas por tiempo observado; shell de herramientas puede introducir varios segundos de sobrecosto. `cargo check` se lanzó desde el proyecto con manifest de `src-tauri` porque la raíz todavía no tiene `Cargo.toml`.

## Diagnóstico del entorno

| Área | Resultado observado |
|---|---|
| Procesos | No había procesos de build activos visibles en la auditoría. Los comandos con sesión larga trabajaron dentro de su propia sesión aislada y fueron consultados hasta su salida. No se atribuyó “bloqueo” por ausencia momentánea de texto. |
| Recursos | Memoria 6.7 GiB total, 5.6 GiB disponible, swap 2 GiB libre. FS del workspace y `/tmp`: ~1007 GiB total, ~929 GiB libre. `src-tauri/target` parcial previo ocupaba 4.5 GiB. |
| WSLg | WSL2 (`6.18.54.1-microsoft-standard-WSL2`), `DISPLAY=:0`, `WAYLAND_DISPLAY=wayland-0`, `PULSE_SERVER=unix:/mnt/wslg/PulseServer`; existen `/mnt/wslg/runtime-dir` y socket X11. Esto comprueba configuración visible, no que una ventana específica sea renderizada. |
| Dependencias Linux Tauri | WebKitGTK 4.1 2.50.6, GTK 3.24.38, librsvg 2.54.7, `build-essential`, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, appindicator, `patchelf`, `pkg-config` presentes. No se requiere instalación para estas validaciones. |
| PATH/NVM | `node`, `npm`, `pnpm`, `cargo`, `rustc` se resuelven en rutas Linux bajo NVM/Cargo. PATH también contiene entradas Windows, pero Node/Linux de NVM aparece primero. NVM tiene 20.16.0, 22.17.1, 22.22.0, 22.23.4, 24.22.1 y 24.22.3; alias `default` contiene `22`. |
| Versions | En este shell: Node 22.23.4, npm 10.9.9, pnpm 12.23.0, Rust/Cargo 1.99.1 stable, target host x86_64-unknown-linux-gnu. Rustup solo tiene ese toolchain/target instalado. |
| Node discrepancy | No se encontró Node 24 en el PATH activo, pero sí está instalado bajo NVM. La explicación más probable es una terminal con `nvm use 24`/alias distinto; ambas terminales no comparten necesariamente el mismo alias/PATH. No se cambió NVM. Para confirmar en la terminal referida, comparar `command -v node`, `node -v`, `nvm current`, `nvm alias default` y shell login/interactivo. |
| Package registries | npm/pnpm config apuntan a `http://registry.npmjs.org/`; `curl` a npm registry y `cargo search serde --limit 1` fallaron al resolver DNS; `pnpm tauri info` también falló para crates.io. Los builds locales usaron dependencias ya presentes y lockfiles; no se intentó descargar/reinstalar. |
| Permisos | No se usó sudo ni se modificó el sistema. Los chequeos corrieron como usuario. |

## Resultados medidos

| Comando | Duración observada | Código | Resultado/limitación |
|---|---:|---:|---|
| `svelte-kit sync` directo (límite de diagnóstico 45 s) | 45.4 s | 124 por límite | Primer intento superó el límite mientras usaba CPU; no era evidencia de bloqueo. La orden equivalente dentro de `pnpm check` concluyó después. |
| `./node_modules/.bin/svelte-kit sync` separado | 59.9 s | 0 | Terminó sin salida/errores; directorio generado presente. `pnpm check` también lo ejecutó como primera etapa. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` (intento inicial histórico) | >1 min, interrumpido | 130 | Llegó a compilar `linux-ready-suite` y se interrumpió antes de salida final. No fue resultado. |
| `pnpm check` | ~49 s | 0 | `svelte-kit sync` + `svelte-check`; 0 errores y 0 warnings. |
| `pnpm build` | 60.5 s (Vite) | 0 | Vite 8.3.8 generó build estático y adapter-static escribió `build/`. Callback lento: SvelteKit `writeBundle`, ~53.3 s. No mide app nativa. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` (Fase 0.1) | 28 min 01 s (Cargo) | 0 | `Finished dev profile`; scaffold Rust/Tauri compila. Primera compilación de este target arrastró GTK/WebKitGTK/Tao/Wry/Tauri; salida espaciada pero artefactos recientes confirmaron actividad. |
| `pnpm tauri info` | ~2 min 04 s | 130 (cancelado manualmente tras espera) | Imprimió Debian 12 x86_64, WebKit 2.50.6, librsvg, rustc/cargo, Node/pnpm; fallaron consultas latest-version a crates.io con DNS `Temporary failure in name resolution`. No terminó reporte completo porque reintentaba acceso externo. |
| `pnpm tauri dev` en sandbox | ~1 min 25 s | 1 | Vite procesó/optimizó dependencias pero falló al hacer `listen 127.0.0.1:1420`, `EPERM: operation not permitted`; limitación del sandbox, no error demostrado del producto. |
| `pnpm tauri dev --verbose` en terminal habitual Debian WSL (usuario) | Vite 88460 ms; Cargo 1m02s | no reportado | **Confirmado por el usuario:** la ventana nativa abrió y mostró la plantilla Tauri + Svelte original. No reproducido por Codex; no cubre hardware ni otras plataformas. |

## Causa del retraso observada

El primer `cargo check` tardó 28 min 01 s y compiló muchas dependencias nativas que ya existían parcialmente en `target`; `pnpm check` terminó (~49 s), mientras `pnpm build` tardó 60.5 s, mayormente en `writeBundle`. El `svelte-kit sync` aislado terminó en 59.9 s, mientras su intento anterior de 45.4 s alcanzó límite por demasiado corto. `tauri info` quedó afectado por DNS explícito de crates.io y se canceló tras ~2 min. En sandbox, `tauri dev` llegó a Vite y el bind loopback fue rechazado con EPERM. En su terminal, el usuario vio el frontend default en navegador pero no la ventana nativa; la página HTTP no demuestra que el proceso Tauri/WebView arrancara. La causa concreta de esta última diferencia queda UNKNOWN, pendiente del stderr de ese intento.

El build reporta `PLUGIN_TIMINGS` y permite ver que gran parte del tiempo se consumió en escribir/generar salida. El primer costo incluye trabajo incremental; los tiempos deben medirse otra vez en CI y host nativo. PATH largo no resultó la causa: la ejecución con PATH Linux reducido también consumió tiempo. No se deben repetir builds sin necesidad ahora que check/build tienen resultado.

## Guía reproducible para el usuario

Para resolver la discrepancia de versión en otra terminal, correr los comandos pedidos de forma separada en ese mismo terminal: `type -a node npm pnpm cargo rustc`, `command -v node`, `node --version`, `nvm current`, `nvm alias default`. Este registro describe el shell de ejecución de Codex, no todas las sesiones del usuario.
