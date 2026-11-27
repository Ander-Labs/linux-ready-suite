# Registro de evidencias y afirmaciones

**Consulta/corte:** 2026-11-26. Comandos locales reproducibles y categorías metodológicas se detallan en [`scaffold-validation.md`](scaffold-validation.md); bibliografía de competidores/capacidades en docs de research y architecture.

| Afirmación | Estado | Fuente/método | Límite |
|---|---|---|---|
| El scaffold es Tauri 2 + SvelteKit 2/Svelte 5 + adapter-static | VERIFIED | manifests, locks, `svelte.config.js`, config Tauri | Sin GUI launch exitoso aún |
| `svelte-kit sync` y `pnpm check` | VERIFIED | sync exit 0/59.9s; check exit 0/~49s, 0 errores/warnings | Ambiente WSL; typecheck no prueba runtime |
| `pnpm build` output estático | VERIFIED | exit 0/60.5s; adapter-static escribió `build/` | Sin install/GUI en output |
| `cargo check --locked` scaffold | VERIFIED | `cargo check --locked --manifest-path src-tauri/Cargo.toml`, exit 0, Cargo 28m01s | check de dev, no unit tests, release, GUI o hardware |
| `pnpm tauri info` | SUPPORTED / INCOMPLETE | output identificó Debian, WebKitGTK, librsvg y toolchain | crates.io queries fallaron DNS; manual cancellation exit130 |
| `pnpm tauri dev --verbose` abrió ventana nativa | VERIFIED (user-reported) | Confirmación explícita del usuario: Debian WSL terminal habitual, Vite 8.3.8 en 127.0.0.1:1420, `cargo run --no-default-features`, `target/debug/linux-ready-suite`, ventana con plantilla original | No reproducido por Codex; arranque del scaffold solamente; no hardware físico ni compatibilidad multiplataforma |
| npm/crates registries resolvibles por shell local | BLOCKED en esta sesión | `curl` npm registry, `cargo search serde` y Tauri metadata; DNS lookup failed | los paquetes en caché permiten construir; no instalar/actualizar |
| Tauri debe hospedar frontend estático, no servidor SSR | SUPPORTED | [Tauri frontend guide](https://v2.tauri.app/start/frontend/) | revalidar al cambiar major |
| adapter-static SPA fallback ya existe | VERIFIED | `svelte.config.js` leído + build estático exitoso | ruta alternativa de fallback requiere UI propia futura |
| Rust edition 2024 estable desde 1.85; local 1.99.1 | VERIFIED/SUPPORTED | [Rust release history](https://doc.rust-lang.org/releases.html), toolchain local | fijar/pinear toolchain en Fase 1 |
| WSL2 y sus límites físicos | VERIFIED/SUPPORTED | kernel local WSL2, [Microsoft WSL FAQ](https://learn.microsoft.com/en-us/windows/wsl/faq) | no inferir host/device exactos |
| hwmon/thermal son interfaces opcionales y dependen de driver | SUPPORTED | Linux kernel [hwmon](https://docs.kernel.org/hwmon/sysfs-interface.html), [thermal](https://docs.kernel.org/driver-api/thermal/sysfs-api.html) | no hay sensores físicos probados |
| DXGI enumera adaptadores/salidas; no significa telemetría térmica genérica | SUPPORTED/INFERENCE | DXGI docs en `native-apis.md` | vendor-specific APIs requieren revisión |
| SQLx SQLite usa libsqlite3-sys/C; bundled cambia build/provenance | SUPPORTED | [SQLx SQLite docs](https://docs.rs/sqlx/latest/sqlx/sqlite/) | feature selection/MSRV/closure al pin |
| Competidores exponen capacidades en ediciones y plataformas distintas | SUPPORTED | páginas vendor/repos citadas en `competitor-analysis.md` | investigación documental, no evaluación instrumental |
| Sensores/SMART funcionan en toda clase de controller/driver | UNKNOWN | sin test hardware; matrix clasificada | validar por capacidad/device class |
| macOS ofrece telemetría pública uniforme de sensores/temperaturas | UNKNOWN | API documentada no implica acceso uniforme | no prometer hasta probar por OS/model |
| Catálogo firmado/data-only evita ejecución arbitraria | PROPOSED | schema y threat model | requiere implementación/review, signature no garantiza veracidad |
| Tauri updater liga artefacto firmado a versión | SUPPORTED | [updater source](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs) | endpoint/release-key lifecycle por diseñar |
| Presupuestos de inicio/memoria/DB | PROPOSED | `non-functional-requirements.md` | medir después de baseline y hardware |
| `.git` es repo válido | BLOCKED BY SANDBOX | La identidad está configurada, pero `.git` está montado de solo lectura; `git init -b main` no pudo crear `.git/hooks` | No se creó rama ni commit; requiere ejecución en terminal con `.git` escribible |
| Workspace multiOS actual compila/ejecuta | UNKNOWN | solo host check; sin cross-target ni app run | matriz en `testing/platform-support-policy.md` |

Etiquetas: VERIFIED = observado directamente; SUPPORTED = documentado por fuente primaria; PROPOSED = diseño sin ejecución; UNKNOWN = falta evidencia; BLOCKED = impedimento identificado. Build, ejecución, funcionalidad y hardware físico se documentan como claims independientes por plataforma/capacidad.
