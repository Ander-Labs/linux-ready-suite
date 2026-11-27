# Modelo de amenazas

**Estado:** propuesta inicial, método STRIDE por fronteras. Activos: estabilidad del host, información identificable, integridad de DB/reports/catalog, firma de actualización, confianza de compatibilidad, disponibilidad del UI y resultados.

| Amenaza | Superficie | Mitigación propuesta |
|---|---|---|
| IPC invocado por UI comprometida | comandos Tauri | capabilities least privilege, command allowlist, validación, límites, CSP strict, no remote origins |
| inyección shell | nombres/valores de hardware y archivos | no shell para discovery; API nativa; si CLI externa se justifica, args estáticos, nunca interpolar, revisión específica |
| path traversal/symlink | reportes/import/backup | selector/dialog, rutas app sandbox, canonicalización, O_NOFOLLOW/equivalente, cuota y nombre generado |
| archivo malicioso / zip bomb / parser bug | import Live Probe/JSON | formatos simple con límites, parser seguro, max bytes/records/depth/strings, parse en worker y sin ejecutar contenido |
| catálogo malicioso/rollback | updates | firma sobre canonical bytes, key pinning, anti-rollback, expiración, allowlist, data-only, revalidar schemas |
| falsificación de Live Probe | artifact | hash/digest + procedencia declarada; mensaje explícito no-certificado; firma futura de transporte no avala verdad del sensor |
| abuso disponibilidad | sensores, SMBIOS/IOCTL, benchmark | concurrente acotada, timeout, cancel token, rate limit, resource budget, fallback parcial |
| fuga PII | logs, DB, reportes | local only, redacción, consent granular, default exclude serial/SSID/MAC/user/paths, log allowlist |
| escalamiento privilegiado | helper/root/admin | no helper en V1; ninguna ejecución elevada automática; helper eventual minimal IPC allowlist, root-owned config, firma binario, no shell |
| cadena de suministro | crates/npm, build/release | lockfiles, CI `--locked`/frozen, auditoría de licenses/advisories, SBOM, pinned actions, provenance, firmas |
| privacidad por side channel | errores/crashes | sin dumps automáticos, logs limitados, export explícito y revisión previa |
| sensores maliciosos/driver | API kernel/vendor | parse defensivo, rangos/tamaños, errores como datos no confiables, no escribir sysfs/registry/device config |

## Límites de confianza

Usuario/UI; Tauri IPC; kernel/driver y firmware; DB; catálogo; archivo importado; red de actualización futura; firmas/llaves; reportes. Hardware/driver puede mentir o devolver datos corruptos. Ninguna lectura pasiva garantiza integridad del host.

Revisar amenazas tras añadir APIs de cámaras/mic, privileged helper, plugins, networking, AI/fleet o telemetría. No hay acceso a host Windows desde WSL autorizado.
