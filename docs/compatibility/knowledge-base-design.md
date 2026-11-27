# Diseño de catálogo de conocimiento

Reglas/metadata separados del binario y versionados. Sin red requerida durante evaluación. Distro adapter identifica Ubuntu/Debian/Fedora/Mint/openSUSE y versiones; el núcleo trabaja con esquema normalizado de distro/channel/version/arch/kernel. No atribuir mismas políticas a derivadas salvo regla explícita.

## Esquema conceptual declarativo

`CatalogManifest`: schema version, catalog version, created/expiry, min app schema, digest, signer key ID, rule count. `HardwareKey`: namespace (PCI/USB/ACPI/modalias/OUI), vendor/product/subsystem/rev, match specificity. `Target`: distro/version range/arch/kernel semantic constraint/desktop. `Rule`: type, condition tree de operadores allowlist, outcome/dimension/severity, requirements, explanation key, evidence refs, valid window, supersedes.

La semántica debe ser estable, acotada en profundidad/tamaño; parser con límites, canonical encoding firmado y validación antes de persistir. Un catálogo no contiene Rust/WASM/shell/SQL/templates HTML ni URL que se abra automáticamente. Links solo como texto autorizado.

## Actualización y firma

V1 incluye catálogo estático empaquetado y se limita a documentación/identificación local. Actualización futura es explícita, descarga desde allowlist y verifica firma Ed25519/algoritmo seleccionado en ADR, cadena de versión anti-rollback, expiry y migración schema. La clave privada fuera del cliente y proceso de release auditado; key rotation/revocación y fallback offline se diseñan antes de habilitar. No redactar firma como certificación oficial: autentica editor y bytes, no validez factual.

## IDs y versiones

Persistir valor crudo + ID normalizado, alias y método; no colisionar por nombre comercial. Versiones Debian epoch/revision, RPM EVR y kernel release requieren normalizadores testeados y conservar string original. SemVer no siempre describe versiones de kernel/vendors: reglas usan adaptadores de comparadores por ecosistema declarados.
