# Auditoría del entorno y la plantilla

**Corte de auditoría:** 2026-11-26. Comandos de lectura; no se ejecutaron builds ni tests.

## Entorno verificado

| Elemento | Resultado | Evidencia |
|---|---|---|
| Host visible | Debian GNU/Linux 12 Bookworm, kernel `6.18.54.1-microsoft-standard-WSL2`, x86_64 | `/etc/os-release`, `uname -a`, `/proc/version`, `/proc/sys/kernel/osrelease` |
| WSL | WSL2 explícito por sufijo de kernel `microsoft-standard-WSL2` | `uname -a` y osrelease |
| Rust | `rustc 1.99.1 (58cf8f9c3 2026-10-13)` stable | `rustc --version`, `rustup show active-toolchain`; la lista oficial ya enumera 1.100.0 el 2026-11-12, así que no es el último stable en el corte |
| Cargo | `cargo 1.99.1 (5f94df478 2026-08-27)` | `cargo --version`; usable con edition 2024 pero toolchain debe fijarse y actualizarse en fase de implementación |
| Node | v22.23.4 (NVM) | `node --version`, path bajo `~/.nvm` |
| Node 24 discrepancy | NVM también contiene v24.22.1 y v24.22.3; alias default contiene `22`, el shell activo resuelve 22.23.4 | `ls ~/.nvm/versions/node`, `~/.nvm/alias/default`, `command -v node`; la causa probable de diferencia entre terminales es `nvm use`/PATH distinto, no una actualización hecha durante la auditoría |
| pnpm | 12.23.0 | `pnpm --version` |
| Frontend | Svelte 5.59.1, SvelteKit 2.70.4, adapter-static 3.0.11, Tauri JS API 2.12.5/CLI 2.12.6, Vite 8.3.8, TS 6.0.3 | `pnpm list --depth 0`, lockfile |
| Rust manifest y lock | Tauri 2.12.7, tauri-build 2.7.6, opener 2.7.3, serde 1.0.229, serde_json 1.0.154; edition 2024 | `src-tauri/Cargo.toml`, `Cargo.lock` parsed with Python tomllib |
| Git | `.git` existe como directorio vacío; `git status`, `git log`, `rev-parse` responden “not a git repository” | lectura de `.git`, comandos fallidos |
| Build output | `src-tauri/target` partial ocupaba ~4.5 GiB antes; `cargo check` terminó con éxito en 28 min 01 s; `pnpm check` y build también pasaron | ver `scaffold-validation.md` |

## Plantilla real

- `svelte.config.js` importa `@sveltejs/adapter-static` y define `fallback: "index.html"` para SPA.
- `vite.config.js` usa `sveltekit()`, servidor puerto 1420 y HMR 1421.
- `src-tauri/tauri.conf.json` apunta frontendDist `../build`, identifica `com.anderlabs.linuxready`, tiene ventana 800×600 y `csp: null`.
- `capabilities/default.json` habilita `core:default` y `opener:default` a la ventana `main`; revisar/reducir permisos antes de producto.
- Rust aún es scaffold `greet`, package `linux-ready-suite`, descripción genérica en manifest; README declara Tauri + SvelteKit + TypeScript.

## Compatibilidad del stack

La guía Tauri 2 confirma que usa bundle estático y no servidor SSR; para SvelteKit propone `adapter-static`, recomienda SPA cuando las cargas/prerender interfieren con API Tauri y `frontendDist` al output. El repo ya tiene esto. No es una migración pendiente: solo se debe revisar rutas/fallback y CSP durante Fase 1. Edición Rust 2024 estable desde 1.85; toolchain actual supera ese mínimo, pero no es el latest stable listado en la fecha de auditoría; CI debe fijar `rust-toolchain.toml` y MSRV de dependencias al adoptar crates.

Fuentes: [Tauri SvelteKit guide](https://v2.tauri.app/start/frontend/sveltekit/), [Tauri frontend](https://v2.tauri.app/start/frontend/), [Rust edition/releases](https://doc.rust-lang.org/releases.html), [SvelteKit releases](https://github.com/sveltejs/kit/releases).

## Resultados y Git

`pnpm check` reportó 0 errores/advertencias; `pnpm build` produjo el sitio estático; `cargo check` exitoso en 28 min 01 s. `pnpm tauri info` detectó WebKitGTK/Rust, pero obtuvo DNS failure en crates.io y se canceló durante reintentos; `pnpm tauri dev` no pudo enlazar 127.0.0.1:1420 (`EPERM` del sandbox), por lo que no inició app gráfica. Ver detalle y fechas en `scaffold-validation.md`. WSLg env y dependencies están presentes, pero WSL no valida bare metal.

La carpeta `.git` local solo contenía `.` y `..`, sin `HEAD`, `config`, `objects` ni refs; `git rev-parse/status` fallan. No se encontró un repo válido en parent paths inspeccionados. La causa de que esté vacía queda UNKNOWN; no se creó repo anidado o remoto.

`.gitignore` actual cubre `node_modules`, `/build`, `/.svelte-kit`, `/package`, `.DS_Store`, `.env`, `.env.*` con excepción `.env.example`, y timestamps de Vite. Antes de la primera edición de código, añadir exclusión `**/target/`, logs (`*.log`), temporales (`*.tmp`, `*.temp`, swap de editor), datos/sesiones locales (`/data/local/`, `/logs/`, `*.sqlite`, `*.sqlite3`, `*.db`) y reports generados, con excepción para fixtures versionados explícitos. Mantener `.env*`, claves y certificados locales ignorados. No se modificó `.gitignore`.
