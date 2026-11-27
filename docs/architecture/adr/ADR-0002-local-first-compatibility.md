# ADR-0002: compatibilidad local, explicable y basada en evidencia

- Estado: **PROPOSED**
- Fecha: 2026-11-26
- Contexto: datos de hardware/driver varían y el producto debe evitar certeza falsa; offline-first y no telemetría.
- Propuesta: reglas declarativas/data-only, versionadas, firmadas cuando se descarguen; outputs por dimensión con blockers precedence y UNKNOWN.
- Alternativas: score total opaco; reglas en código no versionadas; catálogo/servicio remoto obligatorio.
- Consecuencias: explica conclusiones y funciona offline, pero catálogo requiere curación/expiry y las firmas solo autentican bytes.
- Decisión pendiente: schema, publisher, cadence, cryptographic key lifecycle, license/source rights.
