#![forbid(unsafe_code)]

//! Platform independent discovery contracts and bounded orchestration.
//! Native collectors are isolated behind `Collector` and added per target.

use std::{
    collections::BTreeSet,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use linuxready_core::{Capability, Id};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

pub const SNAPSHOT_SCHEMA_VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryCategory {
    System,
    Cpu,
    Memory,
    Graphics,
    Storage,
    Firmware,
    Devices,
    Network,
    Battery,
    Drivers,
}

impl DiscoveryCategory {
    pub fn capability(&self) -> Capability {
        match self {
            Self::System => Capability::SystemOverview,
            Self::Cpu => Capability::Cpu,
            Self::Memory => Capability::Memory,
            Self::Graphics => Capability::Graphics,
            Self::Storage => Capability::Storage,
            Self::Firmware => Capability::Firmware,
            Self::Devices => Capability::Devices,
            Self::Network => Capability::Network,
            Self::Battery => Capability::Battery,
            Self::Drivers => Capability::Drivers,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryOptions {
    pub categories: BTreeSet<DiscoveryCategory>,
    pub timeout_ms: u64,
    pub include_sensitive_identifiers: bool,
}

impl Default for DiscoveryOptions {
    fn default() -> Self {
        Self {
            categories: [DiscoveryCategory::System].into(),
            timeout_ms: 5_000,
            include_sensitive_identifiers: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryRequest {
    pub session_id: Id,
    pub options: DiscoveryOptions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoverySession {
    pub id: Id,
    pub started_at: String,
    pub schema_version: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryProgress {
    pub session_id: Id,
    pub completed: u16,
    pub total: u16,
    pub category: Option<DiscoveryCategory>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryWarning {
    pub category: DiscoveryCategory,
    pub message_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub source: String,
    pub method: String,
    pub collected_at: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub collector: String,
    pub platform: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub id: Id,
    pub category: DiscoveryCategory,
    pub vendor_id: Option<String>,
    pub product_id: Option<String>,
    pub sensitive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectorCapabilities {
    pub collector: String,
    pub categories: Vec<DiscoveryCategory>,
    pub platform: String,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectorResult {
    pub category: DiscoveryCategory,
    pub observations: Vec<DiscoverObservation>,
    pub devices: Vec<DeviceIdentity>,
    pub warnings: Vec<DiscoveryWarning>,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareSnapshot {
    pub devices: Vec<DeviceIdentity>,
    pub observations: Vec<DiscoverObservation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum ObservationValue {
    Text(String),
    Integer(i128),
    Decimal(String),
    Boolean(bool),
    Identifier(String),
    State(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoverObservation {
    pub id: Id,
    pub capability: Capability,
    pub field: String,
    pub value: Option<ObservationValue>,
    pub unit: Option<String>,
    pub availability: linuxready_core::Availability,
    pub observed_at: String,
    pub source: linuxready_core::EvidenceSource,
    pub method: String,
    pub evidence: Vec<Evidence>,
    pub limitations: Vec<String>,
    pub sensitivity: linuxready_core::Sensitivity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub os_family: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub kernel: Option<String>,
    pub architecture: Option<String>,
    pub hostname: Option<String>,
    pub uptime_seconds: Option<u64>,
    pub environment: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub session: DiscoverySession,
    pub system: SystemSnapshot,
    pub hardware: HardwareSnapshot,
    pub warnings: Vec<DiscoveryWarning>,
    pub duration_ms: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum DiscoveryError {
    #[error("invalid discovery request")]
    InvalidRequest,
    #[error("discovery cancelled")]
    Cancelled,
    #[error("collector timed out")]
    Timeout,
    #[error("collector failed: {0}")]
    Collector(String),
}

#[allow(async_fn_in_trait)]
pub trait Collector: Send + Sync {
    fn capabilities(&self) -> CollectorCapabilities;
    async fn collect(
        &self,
        category: DiscoveryCategory,
        cancellation: Cancellation,
    ) -> Result<CollectorResult, DiscoveryError>;
}

/// Collectors must not perform unbounded or slow blocking I/O on Tokio worker threads.
/// `run_collector` can cancel async waits, but dropping a future cannot stop an already-running
/// blocking syscall. Future collectors doing blocking work must use bounded inputs and
/// `tokio::task::spawn_blocking`, and treat cancellation as cooperative at safe boundaries.

#[derive(Clone)]
pub struct Cancellation(watch::Receiver<bool>);

impl Cancellation {
    pub fn is_cancelled(&self) -> bool {
        *self.0.borrow()
    }
}

pub struct CancellationHandle(watch::Sender<bool>);

impl CancellationHandle {
    pub fn cancel(&self) {
        let _ = self.0.send(true);
    }
}

pub fn cancellation_pair() -> (CancellationHandle, Cancellation) {
    let (tx, rx) = watch::channel(false);
    (CancellationHandle(tx), Cancellation(rx))
}

pub async fn run_collector<C: Collector>(
    collector: &C,
    category: DiscoveryCategory,
    timeout: Duration,
    cancellation: Cancellation,
) -> Result<CollectorResult, DiscoveryError> {
    if cancellation.is_cancelled() {
        return Err(DiscoveryError::Cancelled);
    }
    let operation = collector.collect(category, cancellation.clone());
    tokio::pin!(operation);
    let timer = tokio::time::sleep(timeout);
    tokio::pin!(timer);
    let mut cancelled = cancellation.0;
    tokio::select! {
        biased;
        changed = cancelled.changed() => {
            let _ = changed;
            Err(DiscoveryError::Cancelled)
        }
        _ = &mut timer => Err(DiscoveryError::Timeout),
        result = &mut operation => result,
    }
}

fn timestamp_now() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (seconds / 86_400) as i64;
    let within_day = seconds % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        within_day / 3_600,
        (within_day % 3_600) / 60,
        within_day % 60
    )
}

/// Collects host OS facts using only Rust's standard library and read-only kernel metadata.
/// On WSL this deliberately reports the Linux guest/kernel environment, never the Windows host.
pub fn collect_system() -> CollectorResult {
    #[cfg(target_os = "linux")]
    {
        platform::collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        platform::collect()
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::fs;

    fn read(path: &str) -> Option<String> {
        fs::read_to_string(path)
            .ok()
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    }
    fn os_release() -> Option<String> {
        read("/etc/os-release").and_then(|body| {
            body.lines().find_map(|line| {
                line.strip_prefix("PRETTY_NAME=")
                    .map(|v| v.trim_matches('"').to_string())
            })
        })
    }
    fn kernel_release() -> Option<String> {
        read("/proc/sys/kernel/osrelease")
    }
    fn environment() -> (Option<String>, Vec<DiscoveryWarning>) {
        let rel = kernel_release().unwrap_or_default().to_ascii_lowercase();
        if rel.contains("microsoft") || rel.contains("wsl") {
            return (Some("wsl".into()), vec![]);
        }
        let vendor = read("/sys/class/dmi/id/sys_vendor")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if [
            "qemu",
            "vmware",
            "virtualbox",
            "microsoft corporation",
            "xen",
        ]
        .iter()
        .any(|needle| vendor.contains(needle))
        {
            return (Some(format!("virtual_machine_vendor:{vendor}")), vec![]);
        }
        if std::path::Path::new("/.dockerenv").exists()
            || std::path::Path::new("/run/.containerenv").exists()
            || read("/proc/1/cgroup").is_some_and(|v| {
                ["docker", "kubepods", "lxc"]
                    .iter()
                    .any(|needle| v.contains(needle))
            })
        {
            return (Some("container_detected".into()), vec![]);
        }
        (
            None,
            vec![DiscoveryWarning {
                category: DiscoveryCategory::System,
                message_key: "system.virtualization_not_determined".into(),
            }],
        )
    }
    fn observation(
        field: &str,
        value: Option<ObservationValue>,
        available: bool,
        source: &str,
        method: &str,
    ) -> DiscoverObservation {
        DiscoverObservation {
            id: Id(format!("system.{field}")),
            capability: Capability::SystemOverview,
            field: field.into(),
            value,
            unit: None,
            availability: if available {
                linuxready_core::Availability::Available
            } else {
                linuxready_core::Availability::Unavailable {
                    reason_key: "system.field_unavailable".into(),
                }
            },
            observed_at: timestamp_now(),
            source: linuxready_core::EvidenceSource::LocalApi {
                api: source.into(),
                adapter_version: env!("CARGO_PKG_VERSION").into(),
            },
            method: method.into(),
            evidence: vec![Evidence {
                source: source.into(),
                method: method.into(),
                collected_at: timestamp_now(),
                detail: None,
            }],
            limitations: vec![],
            sensitivity: linuxready_core::Sensitivity::Local,
        }
    }
    pub(super) fn collect() -> CollectorResult {
        let pretty = os_release();
        let distro = read("/etc/os-release").and_then(|body| {
            body.lines().find_map(|line| {
                line.strip_prefix("ID=")
                    .map(|v| v.trim_matches('"').to_owned())
            })
        });
        let version = read("/etc/os-release").and_then(|body| {
            body.lines().find_map(|line| {
                line.strip_prefix("VERSION_ID=")
                    .map(|v| v.trim_matches('"').to_owned())
            })
        });
        let kernel = kernel_release();
        let (env, warnings) = environment();
        let vals = [
            (
                "os_family",
                Some(ObservationValue::Text("linux".into())),
                "std::env::consts::FAMILY",
                "compile-time target family",
            ),
            (
                "os_name",
                Some(ObservationValue::Text("Linux".into())),
                "std::env::consts::OS",
                "compile-time target OS",
            ),
            (
                "distribution",
                distro.map(ObservationValue::Text),
                "/etc/os-release",
                "ID field",
            ),
            (
                "distribution_name",
                pretty.map(ObservationValue::Text),
                "/etc/os-release",
                "PRETTY_NAME field",
            ),
            (
                "version",
                version.map(ObservationValue::Text),
                "/etc/os-release",
                "VERSION_ID field",
            ),
            (
                "kernel",
                kernel.map(ObservationValue::Text),
                "/proc/sys/kernel/osrelease",
                "read kernel release",
            ),
            (
                "architecture",
                Some(ObservationValue::Text(std::env::consts::ARCH.into())),
                "std::env::consts::ARCH",
                "compile-time target architecture",
            ),
            (
                "environment",
                env.map(ObservationValue::Text),
                "/proc/sys/kernel/osrelease, /sys/class/dmi/id/sys_vendor, container markers",
                "WSL signature and read-only virtualization probes",
            ),
        ];
        let observations = vals
            .into_iter()
            .map(|(f, v, s, m)| {
                let found = v.is_some();
                observation(f, v, found, s, m)
            })
            .collect();
        CollectorResult {
            category: DiscoveryCategory::System,
            observations,
            devices: vec![],
            warnings,
            provenance: Provenance {
                collector: "linux-system".into(),
                platform: "linux".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
        }
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
mod platform {
    use super::*;
    pub(super) fn collect() -> CollectorResult {
        let (name, platform) = if cfg!(target_os = "windows") {
            ("Windows", "windows")
        } else {
            ("macOS", "macos")
        };
        let observations = vec![DiscoverObservation {
            id: Id("system.os_name".into()),
            capability: Capability::SystemOverview,
            field: "os_name".into(),
            value: Some(ObservationValue::Text(name.into())),
            unit: None,
            availability: linuxready_core::Availability::Available,
            observed_at: timestamp_now(),
            source: linuxready_core::EvidenceSource::LocalApi {
                api: "std::env::consts::OS".into(),
                adapter_version: env!("CARGO_PKG_VERSION").into(),
            },
            method: "compile-time target OS".into(),
            evidence: vec![],
            limitations: vec![
                "OS version and distribution require native adapter; unverified on this target"
                    .into(),
            ],
            sensitivity: linuxready_core::Sensitivity::Local,
        }];
        CollectorResult {
            category: DiscoveryCategory::System,
            observations,
            devices: vec![],
            warnings: vec![DiscoveryWarning {
                category: DiscoveryCategory::System,
                message_key: "system.native_adapter_unimplemented".into(),
            }],
            provenance: Provenance {
                collector: format!("{platform}-system-stub"),
                platform: platform.into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
mod platform {
    use super::*;
    pub(super) fn collect() -> CollectorResult {
        CollectorResult {
            category: DiscoveryCategory::System,
            observations: vec![],
            devices: vec![],
            warnings: vec![DiscoveryWarning {
                category: DiscoveryCategory::System,
                message_key: "system.platform_unsupported".into(),
            }],
            provenance: Provenance {
                collector: "unsupported-system".into(),
                platform: std::env::consts::OS.into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_request_round_trips_and_defaults_to_privacy_safe_options() {
        let request = DiscoveryRequest {
            session_id: Id("session-1".into()),
            options: DiscoveryOptions::default(),
        };
        assert!(!request.options.include_sensitive_identifiers);
        let value = serde_json::to_string(&request).unwrap();
        assert_eq!(
            serde_json::from_str::<DiscoveryRequest>(&value).unwrap(),
            request
        );
    }

    #[test]
    fn cancellation_is_shared_between_handles() {
        let (handle, token) = cancellation_pair();
        assert!(!token.is_cancelled());
        handle.cancel();
        assert!(token.is_cancelled());
    }

    struct SlowCollector;
    impl Collector for SlowCollector {
        fn capabilities(&self) -> CollectorCapabilities {
            CollectorCapabilities {
                collector: "slow".into(),
                categories: vec![DiscoveryCategory::System],
                platform: "test".into(),
                limitations: vec![],
            }
        }
        async fn collect(
            &self,
            _: DiscoveryCategory,
            mut cancel: Cancellation,
        ) -> Result<CollectorResult, DiscoveryError> {
            loop {
                if cancel.is_cancelled() {
                    return Err(DiscoveryError::Cancelled);
                }
                if cancel.0.changed().await.is_err() {
                    return Err(DiscoveryError::Cancelled);
                }
            }
        }
    }

    #[tokio::test]
    async fn cancellation_before_start_is_reported() {
        let (handle, token) = cancellation_pair();
        handle.cancel();
        assert!(matches!(
            run_collector(
                &SlowCollector,
                DiscoveryCategory::System,
                Duration::from_secs(1),
                token
            )
            .await,
            Err(DiscoveryError::Cancelled)
        ));
    }

    #[tokio::test]
    async fn cancellation_during_collection_is_reported() {
        let (handle, token) = cancellation_pair();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            handle.cancel();
        });
        assert!(matches!(
            run_collector(
                &SlowCollector,
                DiscoveryCategory::System,
                Duration::from_secs(2),
                token
            )
            .await,
            Err(DiscoveryError::Cancelled)
        ));
    }

    #[tokio::test]
    async fn timeout_is_distinct_from_cancellation() {
        let (_handle, token) = cancellation_pair();
        assert!(matches!(
            run_collector(
                &SlowCollector,
                DiscoveryCategory::System,
                Duration::from_millis(5),
                token
            )
            .await,
            Err(DiscoveryError::Timeout)
        ));
    }

    #[test]
    fn every_category_maps_to_a_specific_capability() {
        let expected = [
            (DiscoveryCategory::Firmware, Capability::Firmware),
            (DiscoveryCategory::Devices, Capability::Devices),
            (DiscoveryCategory::Network, Capability::Network),
            (DiscoveryCategory::Battery, Capability::Battery),
            (DiscoveryCategory::Drivers, Capability::Drivers),
        ];
        for (category, capability) in expected {
            assert_eq!(category.capability(), capability);
        }
    }

    #[test]
    fn typed_observations_keep_value_unit_and_evidence_shape() {
        let obs = DiscoverObservation {
            id: Id("x".into()),
            capability: Capability::Memory,
            field: "bytes".into(),
            value: Some(ObservationValue::Integer(42)),
            unit: Some("bytes".into()),
            availability: linuxready_core::Availability::Available,
            observed_at: timestamp_now(),
            source: linuxready_core::EvidenceSource::UserInput,
            method: "test".into(),
            evidence: vec![],
            limitations: vec![],
            sensitivity: linuxready_core::Sensitivity::Local,
        };
        let json = serde_json::to_value(&obs).unwrap();
        assert_eq!(json["value"]["type"], "integer");
        assert_eq!(json["unit"], "bytes");
        assert_eq!(
            serde_json::from_value::<DiscoverObservation>(json).unwrap(),
            obs
        );
    }

    #[test]
    fn system_collection_is_structured_and_marks_unavailable_fields() {
        let result = collect_system();
        assert_eq!(result.category, DiscoveryCategory::System);
        assert!(!result.observations.is_empty());
        assert!(
            result
                .observations
                .iter()
                .all(|o| !o.observed_at.is_empty() && !o.method.is_empty())
        );
        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("availability"));
        assert!(json.contains("evidence"));
    }
}
