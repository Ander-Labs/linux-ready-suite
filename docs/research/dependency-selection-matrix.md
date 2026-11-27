# Selección progresiva de dependencias

**Estado:** propuestas, no aprobadas. Las versiones exactas y licencias por crate/transitivos se deben reevaluar cuando cada incremento tenga un consumidor real. Ver detalles, fuentes y límites en [`rust-libraries.md`](rust-libraries.md). No se añadió ninguna dependencia en Fase 0.1.

| Fase / categoría | Biblioteca candidata | Decisión progresiva | Motivo y condición |
|---|---|---|---|
| Fase 1 — contratos/errores | `serde`, `serde_json` | Mantener los ya incluidos por el scaffold; no duplicar | Serialización de DTO IPC/import/export; JSON externo requiere cuotas y validación semántica. |
| Fase 1 — errores | `thiserror` | Candidata, pin durante Fase 1 | Errores tipados por capa; UI recibe códigos estables y claves de mensaje, no texto/stack interno. |
| Fase 1 — concurrencia | `tokio` | Candidata solo si casos async justifican runtime común | Tauri ya trae runtime; evitar dos runtimes. El core puede definir abstracciones; CLI/Probe eligen executor en composición. Primera decisión técnica Fase 1. |
| Fase 1 — observabilidad | `tracing` | Candidata | Instrumentación local estructurada; requiere subscriber, redacción y política sin PII. |
| Fase 1 — SQLite | `sqlx` | Candidata para migraciones/repositorio inicial | Aprobado por el stack; `libsqlite3-sys`/SQLite C, modos bundled/system, compile-time macros y MSRV deben revisarse antes de pin. Persistencia inicial mínima, no todo el modelo futuro. |
| Fase 1 — IPC | IPC integrado de Tauri | Usar la API ya instalada; no sumar plugin SQL | Command/request-response para DTO y events limitados para progreso; validación/versionado en dominio/application. |
| Discover | `sysinfo` | Candidata de alto valor, no fuente universal | SO/procesos/memoria; no reemplaza APIs específicas, SMART, sensores ni detección real/virtual. |
| Discover | `raw-cpuid` | Optativa por arquitectura | Solo x86/x64 CPUID; API OS para topología; no candidata ARM. |
| Discover | `windows`/`windows-sys`, `wmi` | Opciones por adapter Windows | Elegir bindings/features mínimos; WMI solo clases documentadas y consultas de lectura. |
| Discover | `udev` | Opción Linux si eventos/propiedades lo justifican | Requiere libudev/pkg-config; alternativamente sysfs/procfs directo evita dependencia dinámica. |
| Discover | `rusb` | Diferir | Solo si enumeración no puede resolverse con udev/SetupAPI/IOKit; libusb y permisos añaden costo. Sin transferencias USB iniciales. |
| Discover/Diagnose | `battery` | Diferir hasta adapter comparativo | Unifica lecturas básicas pero release/mantenimiento deben reevaluarse; APIs nativas pueden ser más transparentes. |
| Diagnose | SMART/NVMe crate o subprocess | No preseleccionar | Evaluar protocolo/API/privilegios y amenazas por plataforma; sin `smartctl` shell implícito. Un helper/exec requiere ADR. |
| Diagnose GPU | `nvml-wrapper` | Opcional, NVIDIA-only | Runtime NVML y subset read-only; fallback desconocido en AMD/Intel. |
| Compatibility | `ed25519-dalek` | Candidata solo cuando exista firma de catálogo | Elegir algoritmo, canonicalización, key rotation/anti-rollback y lifecycle de claves antes de implementación. |
| Migration | Ninguna exclusiva prevista | Reutilizar core, formatos JSON/versionados y parser seguro | ISO, evidencias y alternativas no requieren servicio; verificación criptográfica requiere diseño de trust para hashes firmados. |
| Benchmark Lab | `proptest` (dev) | Introducir cuando existan reglas/parsers/harness | Propiedades de límites, determinismo y cancelación; no runtime de producto. |
| Benchmark Lab | `wgpu` | Diferir a módulo opcional | GPU test agrega backends/driver/size; primero CPU/mem/storage sin escribir data destructiva. |
| Technician | `clap` | Candidata al introducir CLI | Dependencia de binario únicamente; schema JSON/CSV compartido y CLI no filtra secretos. |
| UI/localización | `fluent-bundle` | No agregar sin caso compartido | Preferir catálogos UI para frontend y `messageKey` en IPC. Añadir Rust locale solo si CLI/UI offline lo exige. |
| Informes | `printpdf` | Diferir/PDF no comprometido | HTML/JSON primero; evaluar licencias, fonts/layout, bundle, accesibilidad y reproducibilidad. |
| Actualizaciones | Tauri updater | Diferir | Offline-first no requiere updater en baseline; incluir solo con releases firmadas, endpoint, key ops y política de rollback. |
| Auditoría calidad | `cargo-deny`, `cargo-audit`, `cargo about`/CycloneDX | Herramientas CI propuestas para Fase 1/8 | `cargo-deny`: deny licenses/sources/bans/advisories. `cargo-audit`: RustSec advisory DB. SBOM CycloneDX/SPDX: generar por artefacto y archivar. Fijar versiones y política de excepciones; estas herramientas no prueban ausencia de vulnerabilidades. |

## Política transversal

1. Añadir una crate cuando exista consumidor/puerto y comparar al menos una alternativa nativa/sin crate.
2. Por cada pin guardar versión, upstream/release, licencia del package, licencia transitiva y de assets, MSRV, targets, features, dependencias nativas, build scripts/proc-macros, permisos, `unsafe`/FFI, advisories y fecha de revisión.
3. Mantener `Cargo.lock`; builds CI `--locked`; features mínimos y separar por target/optional feature cuando proceda.
4. Revisar excepciones `cargo-deny` una por una, con componente/versión/razón/propietario/expiry; no aceptar `allow` globales.
5. Generar SBOM de Rust y frontend por cada release target, relacionarlo con checksums de artefacto y conservar notices/LICENSES. La versión final de generador y formato se elige durante CI design.
6. El código actual y crates existentes de Tauri no se interpretan como selección de dependencias futuras. Las tablas de este documento tampoco son permiso para añadirlas.
