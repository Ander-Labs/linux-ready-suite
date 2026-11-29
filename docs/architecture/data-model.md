# Modelo de datos SQLite

**Conceptual, fases futuras.** Fase 1 solo implementa `app_metadata(key,value,updated_at)` para preferencias locales. Las tablas funcionales de abajo siguen siendo propuestas futuras y no se crean en esta fase. Invariantes centrales: UUID/ULID stable IDs; UTC timestamps; normalización explícita/unidades; migraciones numeradas transaccionales; FK con `ON DELETE` definido; sin raw JSON como única representación de campos consultables. Reservar `schema_version`/`rule_version`.

| Tabla | Campos clave / propósito | Índices y relaciones |
|---|---|---|
| `device` | id, display_name local, device_fingerprint nullable/redactable, platform_family | fingerprint único solo si usuario permite; sin serial como clave pública |
| `session` | id, device_id, kind(discover/diagnose/live/benchmark), started/ended, os_context, app_version, status | `(device_id, started_at DESC)`, FK cascade sujeto a export/retención |
| `component` | id, session_id, class, normalized_id, vendor/device/subsystem/revision, label | `(session_id,class)`, `(class,normalized_id)` |
| `observation` | id, session_id, component_id nullable, capability, typed `value_*` o canonical value+unit, availability, observed_at, source_id, freshness, sensitivity | `(session_id,capability,observed_at DESC)`, availability |
| `evidence_source` | kind, provider, api/version, URI/catalog id, digest, method, confidence tier, collected_at, expires_at | `(kind, provider)`, hash |
| `driver` | session/component, name, version, vendor, device binding, status, signature/trust where exposed | session+device key |
| `sensor_series` | session, sensor/capability, unit, sample_at, value, status | `(session_id,sensor_id,sample_at)`; bulk inserts |
| `diagnostic` | session, rule_id/version, severity, state observation/hypothesis/confirmed, claims, input observation IDs, explanation key, created_at | `(session_id,severity)`; link rows `diagnostic_input` |
| `benchmark_run` | session, suite/test/version, parameters, environment, duration, consent, cancelled, variance, result and status | `(device_id,test_id,created_at)` |
| `distribution`, `distro_version`, `rule`, `rule_evidence` | distro family, version/channel/arch, kernel constraints, rule payload, digest, signature key, validity window and evidence | unique distro tuple; rule index by target and catalog version |
| `compatibility_evaluation` | session, target distro/version/arch/profile, overall status, blockers/risks, rule set hash | `(session_id,created_at)` |
| `migration_plan`, `plan_item` | plan state/preferences/checklist/evidence refs; no actions | `(device_id,updated_at)` |
| `live_probe_import` | session, file digest, schema/version, claims, verification result | digest unique per import (not proof of authenticity) |
| `report` | session, format, path/managed blob, hash, created, redaction profile | retention/deletion |
| `preference` | key/version, JSON bounded, scope/user | unique scope+key |

## Series y crecimiento

Guardar intervalos solicitados, marcar huecos/overruns; no alta frecuencia indiscriminada. Para V1 mantener SQLite particionado lógicamente por sesión; agregación por minuto/hora y retención configurable; borrar series crudas dejando benchmark/report explícitamente si el usuario elige. Estimar `N sensors × Hz × seconds × row bytes` antes de iniciar tarea; cuota por sesión/día y limpieza transaccional. WAL sujeto a pruebas de comportamiento/copia: SQLite backup API o checkpoint coordinado, no copiar DB activa sin garantías. Índices en muestras escriben costo: medir; analizar `EXPLAIN QUERY PLAN` con datasets grandes.

## Migraciones, integridad y privacidad

Migraciones SQL embebidas checksum/verificadas en startup con backup antes de cambio incompatible. FK habilitadas; `quick_check` bajo comando explícito/arranque conservador; escritura mediante transacciones y parámetros SQL. Backup local a ruta elegida, export cifrado opcional solo con diseño criptográfico aprobado; no guardar claves de firmware/red. Separar PII sensible en campos/redaction map, minimizar identificadores; borrado de device cascada o borrado criptográfico futuro si se introduce cifrado.

## Versionado histórico

Sesiones registran app build, adapter versions, OS kernel/release, catálogo/hash, reglas y esquema de export. No reescribir resultados antiguos al actualizar reglas; reevaluación crea nueva fila ligada a la original.
