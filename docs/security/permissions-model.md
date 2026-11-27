# Modelo de permisos

| Acción | Permiso por defecto | Comportamiento |
|---|---|---|
| Inventario básico API user-space | sin elevación | errores parciales visibles |
| Enumerar PCI/USB sysfs/SetupAPI/IOKit | acceso usuario permitido por OS | leer solamente; campos bloqueados quedan permission denied |
| Leer sensores hwmon/temperatura | no escribir; solo rutas/documented attrs | muestreo acotado; no cambiar umbrales/fan/governor |
| SMART/NVMe pass-through / logs privilegiados | no permitido por defecto | explicar límite; helper futuro requiere ADR/consent y auditoría |
| cámara/mic/audio | sin abrir stream en inventario | test activado por usuario, indicador OS y consentimiento específico; detener al cancelar |
| benchmark | consentimiento por suite y carga | límite tiempo/tamaño; cancelar; no test destructivo ni saturación prolongada |
| archivo import/export | picker o ruta solicitada por usuario | validar tipo/tamaño, destino explicit, no autoscan |
| Tauri commands/events | capabilities más estrechas necesarias | IPC solo al webview local; CSP definida; comandos typed y allowlist |
| actualización catálogo | no network en baseline | futura descarga explícita, firma y rollback protection |

No se lanza aplicación como administrador/root. UI nunca pide que se pegue comando `sudo` generado. Si se aprueba helper mínimo posteriormente: proceso pequeño separado, interface RPC limitada por mensajes estructurados, acciones read-only predefinidas, usuario acepta por acción, ACL/socket permisos, binario y protocolos versionados y revisión de código independiente. Si no puede existir una frontera de seguridad clara, dejar campo no disponible.
