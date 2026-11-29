# Contratos IPC y modelo de disponibilidad

**Estado:** Implementado para metadatos y preferencia de idioma. El dominio define DTO versionados; Tauri es la frontera de transporte. El frontend conserva tipos TypeScript alineados con serde snake_case.

`app_metadata` devuelve `ResultEnvelope<AppMetadata>`. El comando async `set_locale` devuelve `Result<ResultEnvelope<()>, PublicError>` para cumplir el contrato de comandos async de Tauri: el éxito usa el envelope; los errores serializan directamente `PublicError` para evitar envolver dos veces el fallo. Locale se limita a `en`/`es`; no se aceptan rutas, shell, SQL ni archivos del cliente. SQL usa bind parameters.

```rust
struct Envelope<T> { schema_version: u16, request_id: String, payload: T }
struct Observation<T> {
  id: String, subject: SubjectRef, capability: Capability,
  value: Option<T>, availability: Availability,
  time: TimeProvenance, source: EvidenceSource,
  freshness: Freshness, limitations: Vec<Limitation>, sensitivity: Sensitivity
}
enum Availability { Available, Partial, Unsupported, Unavailable, PermissionDenied, Failed }
enum Freshness { Current, Stale { age_seconds: u64 }, Unknown }
enum TimeProvenance {
  ObservedAt { observed_at: DateTime<Utc> },
  ImportedAt { source_observed_at: DateTime<Utc>, imported_at: DateTime<Utc> },
  ImportedTimeUnknown { imported_at: DateTime<Utc>, reason: String },
  Derived { derived_at: DateTime<Utc>, input_observation_ids: Vec<String> },
}
```

`value: None` siempre se acompaña de estado/razón; no se usa cero, cadena vacía ni null implícito como semántica. Valores medidos incluyen unidad SI y escala/enum; origen guarda método/API/versión adapter, nunca credenciales. `EvidenceSource` discriminado: `LocalApi`, `OfficialCatalog`, `CommunityReport`, `UserInput`, `Derived { rule_id, inputs }`, `ImportedArtifact { digest, origin_claim }`.

```ts
type Result<T> = {
  schemaVersion: number; requestId: string;
  status: 'complete' | 'partial' | 'cancelled' | 'failed';
  data?: T; errors: Array<{ code: string; messageKey: string; retryable: boolean; capability?: string }>;
};
type TaskEvent =
  | { schemaVersion: 1; taskId: string; sequence: number; kind: 'progress'; at: string; payload: { completed: number; total?: number; unitKey: string } }
  | { schemaVersion: 1; taskId: string; sequence: number; kind: 'observation'; at: string; payload: ObservationDto }
  | { schemaVersion: 1; taskId: string; sequence: number; kind: 'warning'; at: string; payload: { code: string; messageKey: string; capability?: string } }
  | { schemaVersion: 1; taskId: string; sequence: number; kind: 'completed'; at: string; payload: { status: 'complete'|'partial'|'cancelled'|'failed'; resultId?: string } };
```

The conceptual `Observation` requires collection time for locally performed readings. Imported records with absent source time use `ImportedTimeUnknown` and a non-empty reason; import time is always present. This sum type prevents an invalid absent-timestamp/no-reason state. Preserve observation time, import time, and catalog publication/expiry separately. Certification evidence and local functional test evidence are separate tagged source variants even if both can produce a scoped `VERIFIED` dimension.

Fallo parcial es por capacidad y resultado; error no incluye stack/PII en UI. Códigos estables versionados, mensajes localizables aparte. IPC limita payload y rates, valida enums/rangos, deriva `taskId` aleatorio, evita path de FS controlado sin selector/allowlist. Importar archivos va a API de selección explícita + validación aislada; límites por bytes, profundidad y registros.

No pasar SQL, comando shell, ruta arbitraria, regex ilimitada ni archivo grande como command arg. La importación usa selección explícita + validación aislada con límites de bytes, profundidad y registros. Cancel request es idempotente. Eventos pueden repetirse/reordenarse: secuencia y snapshot permiten reconciliar; la UI reconecta consultando estado.
