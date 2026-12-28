use crate::{
    InstanceId, MessageKind, Metric, PayloadError, ProtocolPayload, Timestamp,
    snapshot::{Snapshot, valid_text},
};
use serde::{Deserialize, Serialize};

pub const MAX_SERVICES: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceState {
    Running,
    Stopped,
    Starting,
    Stopping,
    Paused,
    Failed,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStartupPolicy {
    Automatic,
    AutomaticDelayed,
    Manual,
    Disabled,
    Triggered,
    Static,
    Masked,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceEntry {
    pub service_id: String,
    pub display_name: String,
    pub state: Metric<ServiceState>,
    pub startup_policy: Metric<ServiceStartupPolicy>,
    pub process_id: Metric<u32>,
    pub exit_code: Metric<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceSnapshot {
    pub instance_id: InstanceId,
    pub collected_at: Timestamp,
    pub collection_duration_ms: u64,
    pub services: Metric<Snapshot<ServiceEntry>>,
}

impl ProtocolPayload for ServiceSnapshot {
    const KIND: MessageKind = MessageKind::ServiceSnapshot;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if let Some(services) = self.services.value() {
            services.validate(MAX_SERVICES, "services", |item| item.service_id.clone())?;

            for service in &services.items {
                if !valid_text(&service.service_id, 512) {
                    return Err(PayloadError::InvalidField("service.service_id"));
                }

                if !valid_text(&service.display_name, 512) {
                    return Err(PayloadError::InvalidField("service.display_name"));
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MetricFailure, SnapshotCompleteness};

    fn service(id: &str) -> ServiceEntry {
        ServiceEntry {
            service_id: id.to_owned(),
            display_name: "Test Service".to_owned(),
            state: Metric::available(ServiceState::Running, Timestamp::now()),
            startup_policy: Metric::available(ServiceStartupPolicy::Automatic, Timestamp::now()),
            process_id: Metric::missing(MetricFailure::Unavailable),
            exit_code: Metric::missing(MetricFailure::Unavailable),
        }
    }

    fn snapshot(items: Vec<ServiceEntry>) -> ServiceSnapshot {
        ServiceSnapshot {
            instance_id: InstanceId::generate(),
            collected_at: Timestamp::now(),
            collection_duration_ms: 10,
            services: Metric::available(
                Snapshot {
                    completeness: SnapshotCompleteness::Complete,
                    items,
                },
                Timestamp::now(),
            ),
        }
    }

    #[test]
    fn valid_service_snapshot() {
        assert!(
            snapshot(vec![service("test.service")])
                .validate_payload()
                .is_ok()
        );
    }

    #[test]
    fn duplicate_services_are_rejected() {
        assert!(
            snapshot(vec![service("a"), service("a")])
                .validate_payload()
                .is_err()
        );
    }

    #[test]
    fn empty_service_id_is_rejected() {
        assert!(snapshot(vec![service("")]).validate_payload().is_err());
    }

    #[test]
    fn invalid_display_name_is_rejected() {
        let mut value = service("test");
        value.display_name = "test\nservice".to_owned();

        assert!(snapshot(vec![value]).validate_payload().is_err());
    }

    #[test]
    fn service_snapshot_roundtrip() {
        let original = snapshot(vec![service("test.service")]);
        let json = serde_json::to_string(&original).unwrap();

        let decoded: ServiceSnapshot = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }
}
