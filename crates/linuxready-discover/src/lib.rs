#![forbid(unsafe_code)]

//! Platform independent discovery contracts and bounded orchestration.
//! Native collectors are isolated behind `Collector` and added per target.

use std::{collections::BTreeSet, time::Duration};

use linuxready_core::{Capability, Id, Observation};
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
    fn capability(&self) -> Capability {
        match self {
            Self::System => Capability::SystemOverview,
            Self::Cpu => Capability::Cpu,
            Self::Memory => Capability::Memory,
            Self::Graphics => Capability::Graphics,
            Self::Storage => Capability::Storage,
            _ => Capability::SystemOverview,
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
    pub observations: Vec<Observation<String>>,
    pub devices: Vec<DeviceIdentity>,
    pub warnings: Vec<DiscoveryWarning>,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareSnapshot {
    pub devices: Vec<DeviceIdentity>,
    pub observations: Vec<Observation<String>>,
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
    #[error("collector failed: {0}")]
    Collector(String),
}

pub trait Collector: Send + Sync {
    fn capabilities(&self) -> CollectorCapabilities;
    fn collect(
        &self,
        category: DiscoveryCategory,
        cancellation: Cancellation,
    ) -> impl std::future::Future<Output = Result<CollectorResult, DiscoveryError>> + Send;
}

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
    match tokio::time::timeout(timeout, collector.collect(category, cancellation)).await {
        Ok(result) => result,
        Err(_) => Err(DiscoveryError::Collector("collector.timeout".into())),
    }
}

impl DiscoveryCategory {
    pub fn capability_ref(&self) -> Capability {
        self.capability()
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
}
