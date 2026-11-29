use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    SystemOverview,
    Cpu,
    Memory,
    Storage,
    Graphics,
    Network,
    Sensor,
    Firmware,
    Devices,
    Battery,
    Drivers,
    Virtualization,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Availability {
    Available,
    Partial { reason_key: String },
    Unsupported { reason_key: String },
    Unavailable { reason_key: String },
    PermissionDenied { reason_key: String },
    Failed { error: crate::PublicError },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TimeProvenance {
    Observed {
        observed_at: String,
    },
    Imported {
        source_observed_at: Option<String>,
        imported_at: String,
        unknown_reason: Option<String>,
    },
    Derived {
        derived_at: String,
        input_observation_ids: Vec<Id>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EvidenceSource {
    LocalApi {
        api: String,
        adapter_version: String,
    },
    OfficialCatalog {
        catalog_id: String,
        digest: String,
    },
    CommunityReport {
        report_id: String,
    },
    UserInput,
    Derived {
        rule_id: String,
        inputs: Vec<Id>,
    },
    ImportedArtifact {
        digest: String,
        origin_claim: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    Current,
    Stale { age_seconds: u64 },
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    Public,
    Local,
    Sensitive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation<T> {
    pub id: Id,
    pub capability: Capability,
    pub value: Option<T>,
    pub availability: Availability,
    pub time: TimeProvenance,
    pub source: EvidenceSource,
    pub freshness: Freshness,
    pub limitations: Vec<String>,
    pub sensitivity: Sensitivity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionEnvironment {
    Native,
    VirtualMachine,
    Wsl,
    Live,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionContext {
    pub environment: ExecutionEnvironment,
    pub operating_system: Option<String>,
    pub architecture: Option<String>,
    pub app_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultStatus {
    Complete,
    Partial,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultEnvelope<T> {
    pub schema_version: u16,
    pub request_id: Id,
    pub status: ResultStatus,
    pub data: Option<T>,
    pub errors: Vec<crate::PublicError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskEvent {
    Progress {
        schema_version: u16,
        task_id: Id,
        sequence: u64,
        completed: u64,
        total: Option<u64>,
    },
    Warning {
        schema_version: u16,
        task_id: Id,
        sequence: u64,
        error: crate::PublicError,
    },
    Completed {
        schema_version: u16,
        task_id: Id,
        sequence: u64,
        status: ResultStatus,
    },
}

pub trait Cancellation: Send + Sync {
    fn is_cancelled(&self) -> bool;
}

pub trait CapabilityProvider: Send + Sync {
    fn capabilities(&self) -> &'static [Capability];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observation_contract_round_trips_discriminated_values() {
        let observation = Observation {
            id: Id("obs-1".into()),
            capability: Capability::Cpu,
            value: None::<String>,
            availability: Availability::Unsupported {
                reason_key: "sensor.unsupported".into(),
            },
            time: TimeProvenance::Observed {
                observed_at: "2026-11-28T12:00:00Z".into(),
            },
            source: EvidenceSource::LocalApi {
                api: "sysfs".into(),
                adapter_version: "0.1".into(),
            },
            freshness: Freshness::Current,
            limitations: vec!["not_collected".into()],
            sensitivity: Sensitivity::Local,
        };
        let json = serde_json::to_string(&observation).unwrap();
        let restored: Observation<String> = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, observation);
        assert!(json.contains("unsupported"));
    }

    #[test]
    fn task_events_are_tagged_and_versioned() {
        let event = TaskEvent::Completed {
            schema_version: SCHEMA_VERSION,
            task_id: Id("task-1".into()),
            sequence: 2,
            status: ResultStatus::Partial,
        };
        let json = serde_json::to_value(event).unwrap();
        assert_eq!(json["kind"], "completed");
        assert_eq!(json["status"], "partial");
        assert_eq!(json["schema_version"], SCHEMA_VERSION);
    }

    proptest::proptest! {
        #[test]
        fn identifier_json_round_trip(value in "[a-zA-Z0-9_-]{1,80}") {
            let id = Id(value);
            let encoded = serde_json::to_string(&id).unwrap();
            let decoded: Id = serde_json::from_str(&encoded).unwrap();
            proptest::prop_assert_eq!(decoded, id);
        }
    }
}
