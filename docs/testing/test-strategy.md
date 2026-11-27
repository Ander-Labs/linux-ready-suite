# Estrategia de pruebas

La estrategia es diseño; nada se ha ejecutado. CI compile/check no prueba hardware.

| Tipo | Objetivo | Ubicación futura |
|---|---|---|
| unit | unidades, normalizers, parsers, priorities, cancellation tokens | domain/application |
| integration | adapter ports, SQLite migrations/transactions, import/export roundtrip | fixtures SQLite temporary |
| property (`proptest`) | arbitrary malformed IDs/JSON/ranges, invariants no zero-for-unknown, evaluation stable | domain/parser |
| golden | normalized output/evaluation explanation/rule traces | fixtures scrubbed and schema versioned |
| rules | every rule includes scoped evidence, precedence/blocker, expiration, conflict cases | catalog snapshots |
| hardware simulation | fake adapters + partial/unsupported/permission errors, time/temperature | deterministic trait implementations |
| concurrency/cancel | task limits, event ordering, idempotent cancel, lock contention, shutdown | deterministic scheduler/barriers |
| security | fuzz import parsers, archive/path traversal, size/depth/rate abuse, SQL parameterization, no shell | sanitizer/fuzz when adopted |
| frontend | Vitest components/stores/contracts/i18n/accessibility | mocked invoke/event bus |
| E2E | Playwright browser web UI with mocked native bridge; Tauri native launch strategy pending | CI VM where feasible |
| VM | install, no sensors/permissions, app startup, packaging/update/migration | Win/Linux/mac target runners |
| hardware | inventory/sensors/radio/suspend/audio/camera/storage on real supported models | controlled lab, user consent |

## Capas de evidencia

1. **Compilación:** target/build command pasa; demuestra compilación en ese toolchain.
2. **Ejecución:** aplicación arranca en ambiente target; demuestra runtime básico.
3. **Detección funcional:** caso conocido devuelve resultado y disponibilidad esperada con versión/fixture/driver identificado.
4. **Hardware real:** matriz modelo+firmware+kernel/driver probada; se repite tras cambios relevantes.

No se puede promover build to “supports platform”. En V1 Tauri E2E Playwright strategy must be validated: browser-mode with IPC shim plus smoke native Tauri automation per OS; avoid treating WebDriver browser as native WebView parity.

## Fixture privacy and acceptance

Fixtures anonimizados eliminan serial, MAC, username, UUID/SSID/path; conservar hardware IDs necesarios y sintaxis real. Golden changes require reason/reviewer and catalog/schema version. Data synthetic separate from real. Cross-OS tests record uname/SDK/build number. Negative tests for command, cancel, permissions, missing dependencies. Hardware test instructions use non-destructive scenarios.
