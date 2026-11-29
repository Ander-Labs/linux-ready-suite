# ADR-0003: persistencia SQLite local

- Estado: **ACCEPTED for Phase 1 preferences metadata**
- Fecha: 2026-11-26
- Contexto: historial local, soporte offline y datos estructurados consultables.
- Propuesta: SQLite detrás del shell Rust; SQLx 0.8.6, SQLite feature única, migraciones versionadas. La base de datos se crea bajo AppData, su pool se inicializa async al primer uso y las preferencias usan consultas parametrizadas.
- Alternativas: JSON files; plugin SQL del frontend; DB server.
- Consecuencias: transacciones/consulta e historial sin servidor; implica libsqlite3/toolchain/native notices/backup/WAL review.
- Decisión: sin `bundled`; usa `libsqlite3-sys` según resolver/target. Fase 1 almacena solo metadata/preferencia locale; no hay tablas de inventario/sensores. Backup, cifrado y retención de datos futuros permanecen fuera de alcance.
- Preferencias de ventana: Window State administra solo geometría/estado del shell en su archivo propio. No sustituye SQLite/SQLx ni se convierte en fuente de preferencias de producto. No se adopta Tauri SQL porque SQLx permanece detrás de Rust.
