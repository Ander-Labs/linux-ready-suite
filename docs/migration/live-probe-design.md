# Linux Live Probe — diseño

Binario Rust separado `lrs-live-probe`; no daemon ni root persistente. Consume el mismo core/application/platform de Discover y tests guiados. Paquete portable debe ser por ABI/arch (glibc minimum target y posiblemente musl separado), compilado estático donde las dependencias/libc/driver lo permitan. No prometer un único universal binary; declarar dependencias dinámicas y runtime mínimos con `ldd`/VM validation en fase posterior.

## Flujo

1. Usuario inicia Probe desde sesión Live; detecta distro, kernel, desktop, Live status (overlay/root FS/media flags) y virtualización como afirmaciones con confidence.
2. Identifica session start, device context y fingerprint redacted; no escribe a persistent disk automáticamente.
3. Descubre hardware/driver con APIs read-only, permission result y observación por capacidad.
4. Pruebas guiadas con consentimiento: Wi-Fi (escaneo solo si usuario inicia, no guardar SSID/keys); Bluetooth (encender/pairing no automático); audio (playback/mic stream explícitos); cámara preview solo al tocar botón; display/resolution/refresh a partir de API; suspend/resume aviso puede cerrar Live session; touchpad events y gestos; impresora/periférico manual.
5. Exporta un bundle `.lrsprobe` de manifest JSON + evidence JSON/CSV and optional safe artifacts, deterministic schema/version, bounded count/bytes, checksum. Recomendado primero un archivo JSON comprimido solo tras zip bomb test; no include binary drivers/log dumps.
6. Desktop importa con picker, validación de firmas/hash/schema/time/size, parser con cuotas y quarantines; reporta “integridad de bytes, no certificación independiente”.
7. Compara con inventario local y actualiza evaluation como nueva revisión, conservando baseline.

## Formato y confianza

`schemaVersion`, probe binary version, target OS/kernel/distro claims, sessionId, timestamp clock reliability, source/method per observation, consent trail, redaction version, artifacts digest/algorithm. Import no confía en claimed hardware identity ni code-signed Probe por verdad del sensor. Optional signature future only identifies build origin; key lifecycle ADR. No shell scripts/plugins in archive.

## Permisos/portabilidad

Sin sudo por defecto. Devices inaccessible => `PermissionDenied`; no recomendar cambiar udev/system group automáticamente. Confine imported/export files to bounded APIs. Output path selection user supplied. Build per x86_64/arm64; test Debian/Fedora/Ubuntu/Mint/openSUSE Live. GUI Linux session and console mode no GUI dependency. Live USB read-only boot remains recommended; no partitions/firmware/driver writes. Linux probe only; detecting WSL/VM makes evidence “virtualized” and the UX says Live test on actual machine needed.
