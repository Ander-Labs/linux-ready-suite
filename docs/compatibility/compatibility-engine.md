# Motor de compatibilidad

**ADR-0002 PROPOSED.** Motor determinista, explicable, offline-first; no score único. Entrada = inventario/evidencias + objetivo (`distro_id`, versión, arquitectura, kernel target, desktop, tareas/preferencias). Salida separa seis dimensiones y estados `VERIFIED`, `LIKELY_COMPATIBLE`, `AT_RISK`, `INCOMPATIBLE`, `UNKNOWN`.

## Flujo de decisión

1. Normalizar IDs PCI/USB (domain, bus, vendor/device/subsystem/revision), ACPI/modalias, GPU/firmware/driver y alias sin borrar valor bruto.
2. Seleccionar reglas válidas por rango de versión, arquitectura, distribución, kernel, fecha y hardware.
3. Validar evidencia: fuente/tier, alcance exacto, antigüedad, contradicción y digest/firma.
4. Evaluar condiciones declarativas sin código (predicados cerrados: ID match, version range, capability present/absent, evidence tier, boolean all/any/not, bounded numeric range).
5. Resolver primero bloqueantes: una incompatibilidad confirmada crítica no se compensa. `INCOMPATIBLE` requiere regla bloqueante con evidencia suficiente; conflicto/ausencia devuelve `UNKNOWN` o `AT_RISK`, no falsa certeza.
6. Emitir dimensiones, estado global por lógica de precedencia, explicación con rule IDs y links de evidencia, versión exacta de catálogo y decisiones reproducibles.

## Lógica sin puntaje arbitrario

- **VERIFIED:** certificación oficial o prueba local funcional bien definida y fechada dentro de alcance exacto; reportar quién verificó, sistema y versión. No extrapolar de SKU vecino.
- **LIKELY_COMPATIBLE:** evidencia de soporte técnico fuerte (driver upstream/firmware documentado) pero falta prueba de combinación exacta.
- **AT_RISK:** funciona con limitación, workaround, feature degradada, estado EOL o evidencia conflictiva.
- **INCOMPATIBLE:** impedimento reproducible/confirmado para la capacidad objetivo dentro de versión y alcance declarados.
- **UNKNOWN:** evidencia insuficiente o demasiado antigua/no identificable.

Resolución global: si alguna dimensión tiene bloqueante `INCOMPATIBLE`, global es incompatible para ese perfil. En otro caso, si desconocido sobre una capacidad requisito crítica, global UNKNOWN. Después prevalece AT_RISK. Solo VERIFIER/LIKELY según evidencia de todas las capacidades críticas; preferencias de usuario se reportan como adecuación, no compatibilidad de hardware. `LIKELY` no equivale a certificado.

## Evidencia y caducidad

Cada regla tiene `rule_id`, schema version, author, created/modified, distro/kernel/arch range, component selectors, scope, conclusion, severity, confidence rationale, evidence IDs, expires/valid interval, supersedes, signature. Drivers cambian y evidencia de comunidad caduca; periodos por tipo configurables mediante policy. Una fuente no oficial nunca se presenta como certificación. Ver `evidence-policy.md`.

Contradicciones se conservan, no se borran: comparar fechas/alcance/fuente, mostrar discrepancia, rebajar salida a unknown/risk. Catálogo offline local firmado; actualización futura de paquetes data-only firmados, rollback counter/version, hash y expiración. No almacenar scripts/expresiones evaluables arbitrarias.
