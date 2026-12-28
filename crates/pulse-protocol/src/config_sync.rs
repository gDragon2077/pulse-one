use crate::{
    EndpointConfiguration, EndpointConfigurationOverrides, MessageKind, NodeId, PayloadError,
    ProtocolPayload, Timestamp,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum revision representable exactly by common JSON clients.
pub const MAX_CONFIGURATION_REVISION: u64 = 9_007_199_254_740_991;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RevisionError {
    #[error("invalid configuration revision")]
    InvalidRevision,

    #[error("configuration revision exhausted")]
    Exhausted,

    #[error("configuration revision conflict")]
    Conflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "u64")]
pub struct ConfigurationRevision(u64);

impl ConfigurationRevision {
    pub const INITIAL: Self = Self(1);

    pub fn new(value: u64) -> Result<Self, RevisionError> {
        Self::try_from(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }

    pub fn next(self) -> Result<Self, RevisionError> {
        if self.0 == MAX_CONFIGURATION_REVISION {
            return Err(RevisionError::Exhausted);
        }

        Ok(Self(self.0 + 1))
    }

    pub fn verify_expected(self, expected: Self) -> Result<(), RevisionError> {
        if self != expected {
            return Err(RevisionError::Conflict);
        }

        Ok(())
    }
}

impl TryFrom<u64> for ConfigurationRevision {
    type Error = RevisionError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if !(1..=MAX_CONFIGURATION_REVISION).contains(&value) {
            return Err(RevisionError::InvalidRevision);
        }

        Ok(Self(value))
    }
}

impl From<ConfigurationRevision> for u64 {
    fn from(value: ConfigurationRevision) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationRequest {
    pub node_id: NodeId,
    pub known_revision: Option<ConfigurationRevision>,
}

impl ProtocolPayload for ConfigurationRequest {
    const KIND: MessageKind = MessageKind::ConfigurationRequest;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationSnapshot {
    pub node_id: NodeId,
    pub revision: ConfigurationRevision,
    pub issued_at: Timestamp,
    pub configuration: EndpointConfiguration,
}

impl ProtocolPayload for ConfigurationSnapshot {
    const KIND: MessageKind = MessageKind::ConfigurationSnapshot;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        self.configuration
            .validate()
            .map_err(|_| PayloadError::InvalidField("endpoint configuration"))
    }
}

/// Replaces the complete node override document.
/// Omitted override fields inherit from preceding layers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationUpdate {
    pub node_id: NodeId,
    pub expected_revision: ConfigurationRevision,
    pub overrides: EndpointConfigurationOverrides,
}

impl ProtocolPayload for ConfigurationUpdate {
    const KIND: MessageKind = MessageKind::ConfigurationUpdate;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        // Effective validation requires authoritative server defaults
        // and the selected profile.
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigurationRejectionReason {
    InvalidConfiguration,
    UnsupportedConfiguration,
    ResourceConstraint,
    PersistenceFailure,
    RuntimeFailure,
    StaleRevision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum ConfigurationApplyResult {
    Applied,

    Rejected {
        reason: ConfigurationRejectionReason,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationApplied {
    pub node_id: NodeId,
    pub attempted_revision: ConfigurationRevision,
    pub active_revision: Option<ConfigurationRevision>,
    pub reported_at: Timestamp,
    pub result: ConfigurationApplyResult,
}

impl ProtocolPayload for ConfigurationApplied {
    const KIND: MessageKind = MessageKind::ConfigurationApplied;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        match self.result {
            ConfigurationApplyResult::Applied => {
                if self.active_revision != Some(self.attempted_revision) {
                    return Err(PayloadError::InvalidField("applied revision mismatch"));
                }
            }

            ConfigurationApplyResult::Rejected { reason } => {
                if self.active_revision == Some(self.attempted_revision) {
                    return Err(PayloadError::InvalidField(
                        "rejected revision reported as active",
                    ));
                }

                if reason == ConfigurationRejectionReason::StaleRevision {
                    if !self
                        .active_revision
                        .is_some_and(|active| active > self.attempted_revision)
                    {
                        return Err(PayloadError::InvalidField(
                            "stale revision requires newer active revision",
                        ));
                    }
                } else if self
                    .active_revision
                    .is_some_and(|active| active > self.attempted_revision)
                {
                    return Err(PayloadError::InvalidField(
                        "active revision exceeds attempted revision",
                    ));
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigurationSyncState {
    NotApplied,
    Synchronized,
    UpdateRequired,
    RevisionConflict,
}

pub fn configuration_sync_state(
    desired: ConfigurationRevision,
    applied: Option<ConfigurationRevision>,
) -> ConfigurationSyncState {
    match applied {
        None => ConfigurationSyncState::NotApplied,

        Some(active) if active == desired => ConfigurationSyncState::Synchronized,

        Some(active) if active < desired => ConfigurationSyncState::UpdateRequired,

        Some(_) => ConfigurationSyncState::RevisionConflict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IntervalMs;

    fn revision(value: u64) -> ConfigurationRevision {
        ConfigurationRevision::new(value).unwrap()
    }

    fn snapshot() -> ConfigurationSnapshot {
        ConfigurationSnapshot {
            node_id: NodeId::generate(),
            revision: ConfigurationRevision::INITIAL,
            issued_at: Timestamp::now(),
            configuration: EndpointConfiguration::default(),
        }
    }

    fn report() -> ConfigurationApplied {
        ConfigurationApplied {
            node_id: NodeId::generate(),
            attempted_revision: revision(2),
            active_revision: Some(revision(2)),
            reported_at: Timestamp::now(),
            result: ConfigurationApplyResult::Applied,
        }
    }

    #[test]
    fn initial_revision_is_one() {
        assert_eq!(ConfigurationRevision::INITIAL.value(), 1);
    }

    #[test]
    fn zero_revision_is_rejected() {
        assert!(ConfigurationRevision::new(0).is_err());
    }

    #[test]
    fn excessive_revision_is_rejected() {
        assert!(ConfigurationRevision::new(MAX_CONFIGURATION_REVISION + 1).is_err());
    }

    #[test]
    fn revision_advances_monotonically() {
        assert_eq!(revision(1).next().unwrap(), revision(2));
    }

    #[test]
    fn revision_exhaustion_does_not_wrap() {
        assert_eq!(
            revision(MAX_CONFIGURATION_REVISION).next(),
            Err(RevisionError::Exhausted)
        );
    }

    #[test]
    fn expected_revision_matches() {
        assert!(revision(5).verify_expected(revision(5)).is_ok());
    }

    #[test]
    fn concurrent_revision_conflict_is_detected() {
        assert_eq!(
            revision(5).verify_expected(revision(4)),
            Err(RevisionError::Conflict)
        );
    }

    #[test]
    fn invalid_wire_revision_is_rejected() {
        assert!(serde_json::from_str::<ConfigurationRevision>("0").is_err());
    }

    #[test]
    fn revision_roundtrip() {
        let original = revision(MAX_CONFIGURATION_REVISION);
        let json = serde_json::to_string(&original).unwrap();

        let decoded: ConfigurationRevision = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn first_configuration_request_is_valid() {
        let request = ConfigurationRequest {
            node_id: NodeId::generate(),
            known_revision: None,
        };

        assert!(request.validate_payload().is_ok());
    }

    #[test]
    fn known_revision_request_is_valid() {
        let request = ConfigurationRequest {
            node_id: NodeId::generate(),
            known_revision: Some(revision(3)),
        };

        assert!(request.validate_payload().is_ok());
    }

    #[test]
    fn default_snapshot_is_valid() {
        assert!(snapshot().validate_payload().is_ok());
    }

    #[test]
    fn invalid_snapshot_is_rejected() {
        let mut snapshot = snapshot();

        snapshot
            .configuration
            .effective
            .monitoring
            .availability
            .recovery_confirmations = 0;

        assert!(snapshot.validate_payload().is_err());
    }

    #[test]
    fn snapshot_roundtrip() {
        let original = snapshot();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: ConfigurationSnapshot = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }

    #[test]
    fn update_roundtrip() {
        let mut overrides = EndpointConfigurationOverrides::default();

        overrides.monitoring.intervals.heartbeat = Some(IntervalMs::new(10_000).unwrap());

        let original = ConfigurationUpdate {
            node_id: NodeId::generate(),
            expected_revision: revision(3),
            overrides,
        };

        let json = serde_json::to_string(&original).unwrap();

        let decoded: ConfigurationUpdate = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn successful_application_is_valid() {
        assert!(report().validate_payload().is_ok());
    }

    #[test]
    fn successful_application_requires_matching_revision() {
        let mut report = report();
        report.active_revision = Some(revision(1));

        assert!(report.validate_payload().is_err());
    }

    #[test]
    fn successful_application_requires_active_revision() {
        let mut report = report();
        report.active_revision = None;

        assert!(report.validate_payload().is_err());
    }

    #[test]
    fn rejection_preserves_previous_revision() {
        let mut report = report();

        report.active_revision = Some(revision(1));

        report.result = ConfigurationApplyResult::Rejected {
            reason: ConfigurationRejectionReason::RuntimeFailure,
        };

        assert!(report.validate_payload().is_ok());
    }

    #[test]
    fn first_configuration_can_be_rejected() {
        let mut report = report();

        report.attempted_revision = revision(1);
        report.active_revision = None;

        report.result = ConfigurationApplyResult::Rejected {
            reason: ConfigurationRejectionReason::PersistenceFailure,
        };

        assert!(report.validate_payload().is_ok());
    }

    #[test]
    fn rejected_revision_cannot_be_active() {
        let mut report = report();

        report.result = ConfigurationApplyResult::Rejected {
            reason: ConfigurationRejectionReason::RuntimeFailure,
        };

        assert!(report.validate_payload().is_err());
    }

    #[test]
    fn stale_snapshot_preserves_newer_revision() {
        let mut report = report();

        report.active_revision = Some(revision(3));

        report.result = ConfigurationApplyResult::Rejected {
            reason: ConfigurationRejectionReason::StaleRevision,
        };

        assert!(report.validate_payload().is_ok());
    }

    #[test]
    fn stale_rejection_requires_newer_revision() {
        let mut report = report();

        report.active_revision = Some(revision(1));

        report.result = ConfigurationApplyResult::Rejected {
            reason: ConfigurationRejectionReason::StaleRevision,
        };

        assert!(report.validate_payload().is_err());
    }

    #[test]
    fn unexplained_newer_revision_is_rejected() {
        let mut report = report();

        report.active_revision = Some(revision(3));

        report.result = ConfigurationApplyResult::Rejected {
            reason: ConfigurationRejectionReason::RuntimeFailure,
        };

        assert!(report.validate_payload().is_err());
    }

    #[test]
    fn application_report_roundtrip() {
        let original = report();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: ConfigurationApplied = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }

    #[test]
    fn unapplied_configuration_is_detected() {
        assert_eq!(
            configuration_sync_state(revision(1), None),
            ConfigurationSyncState::NotApplied
        );
    }

    #[test]
    fn synchronized_configuration_is_detected() {
        assert_eq!(
            configuration_sync_state(revision(2), Some(revision(2))),
            ConfigurationSyncState::Synchronized
        );
    }

    #[test]
    fn outdated_configuration_is_detected() {
        assert_eq!(
            configuration_sync_state(revision(2), Some(revision(1))),
            ConfigurationSyncState::UpdateRequired
        );
    }

    #[test]
    fn newer_endpoint_revision_is_conflict() {
        assert_eq!(
            configuration_sync_state(revision(2), Some(revision(3))),
            ConfigurationSyncState::RevisionConflict
        );
    }

    #[test]
    fn configuration_message_kinds_are_distinct() {
        assert_eq!(
            ConfigurationRequest::KIND,
            MessageKind::ConfigurationRequest
        );

        assert_eq!(
            ConfigurationSnapshot::KIND,
            MessageKind::ConfigurationSnapshot
        );

        assert_eq!(ConfigurationUpdate::KIND, MessageKind::ConfigurationUpdate);

        assert_eq!(
            ConfigurationApplied::KIND,
            MessageKind::ConfigurationApplied
        );
    }
}
