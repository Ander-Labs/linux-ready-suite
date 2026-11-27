# ADR-0003: persistencia SQLite local

- Estado: **PROPOSED**
- Fecha: 2026-11-26
- Contexto: historial local, soporte offline y datos estructurados consultables.
- Propuesta: SQLite detrás del repositorio Rust; SQLx candidato, migraciones verificadas, cuotas de métricas.
- Alternativas: JSON files; plugin SQL del frontend; DB server.
- Consecuencias: transacciones/consulta e historial sin servidor; implica libsqlite3/toolchain/native notices/backup/WAL review.
- Decisión pendiente: SQLx features, bundled/system SQLite, backup/cifrado, retención y datos por defecto.
