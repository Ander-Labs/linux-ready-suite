# Catálogo funcional de módulos

| Módulo | Datos/acciones | Primera entrega | Riesgos y límites |
|---|---|---|---|
| Discover | CPU, topología, ISA, GPU, RAM/SPD, placa/chipset, BIOS/UEFI/SMBIOS, discos, PCI/USB, radio, red, audio, pantallas, cámara, micrófono, batería, periféricos, drivers, SO/apps, VM, capacidades gráficas | inventario por capacidad con procedencia | SPD/seriales sensibles; datos dependen de permisos/driver; virtualización |
| Diagnose | CPU/memoria/disco, temps/frecuencias/potencia cuando existe, SMART/NVMe, logs filtrados, presión/paging, throttling, procesos, storage, historia/alertas | snapshots; monitorización cancelable | no diagnosticar salud absoluta de valores sin fabricante/umbral/modelo confiable |
| Compatibility | distro/kernel/arch/de, driver/firmware/GPU/Wi-Fi/Bluetooth/audio, Secure Boot, apps/gaming/anticheat, portátiles/Apple | reglas con UNKNOWN y evidencia | matriz por SKU/modelo muy fragmentada; certificación solo por fuente oficial |
| Migration | alternativas, app/web/compatibility, GPU/gaming, laptop, storage/boot, explorador distro/desktop, planner/checklist/respaldo, ISO hash/firma, passport/report, Live Probe y comparación | plan y prueba guiada | no escribir particiones/EFI/firmware; ISO checksum no verifica seguridad si hash no autenticado |
| Benchmark Lab | CPU single/multi, memoria BW/latencia, almacenamiento secuencial/aleatorio acotado, compresión/hash, GPU opcional, energía condicional, historia y comparación | diseños CPU/mem/storage; resultados reproducibles | throttling, SSD writes, seguridad térmica, diferencias de SO; jamás prueba destructiva |
| Technician | CLI, lotes, perfiles, reportes JSON/CSV/HTML/PDF condicional, sesiones, comparador, evidencias, anonimizador | CLI y JSON primero | PII/device IDs; parsing hostil; consistencia de perfiles |
| Futuro | AI local/remoto opt-in, fleet/refurbishment, knowledge base, plugins sandbox, multi-device y economía | fuera del baseline | nuevas superficies de red/datos/ejecución aislada |

Campos de cada observación y estados canónicos están en `../architecture/ipc-contracts.md`.

### Evaluación de reportes

- JSON versionado: formato principal reproducible/intercambiable, schema explícito y source references.
- CSV: conveniente para filas de inventario/mediciones, pero pierde relaciones, tipos/nulos/evidencias; exportar columnas documentadas con unidades y estado de disponibilidad.
- HTML: informe autónomo imprimible y navegable; datos escapados, sin scripts remotos, sin rutas ni PII no consentida.
- PDF: postergar como “previa evaluación”. Printing desde WebView es parte de una UX guiada pero automatización y salida varían por OS; renderer embebido/headless añade tamaño, licencia y superficies de parser. Seleccionar solo tras prototipo y a11y/multiplataforma review. Mantener HTML/JSON como fuente canónica.
