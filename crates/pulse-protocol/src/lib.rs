#![forbid(unsafe_code)]

//! Shared transport-independent Pulse One protocol contracts.

pub mod codec;
pub mod collector_config;
pub mod config_sync;
pub mod configuration;
pub mod envelope;
pub mod error;
pub mod event;
pub mod heartbeat;
pub mod identity;
pub mod incident;
pub mod inheritance;
pub mod inventory;
pub mod lifecycle;
pub mod limits;
pub mod live;
pub mod live_config;
pub mod message;
pub mod metric;
pub mod monitoring_policy;
pub mod participant;
pub mod payload;
pub mod process;
pub mod profile;
pub mod retention;
pub mod sequence;
pub mod service;
pub mod snapshot;
pub mod telemetry;
pub mod timestamp;
pub mod unified_config;
pub mod version;

pub use envelope::{EnvelopeError, MessageEnvelope, MessageHeader};
pub use error::ProtocolError;
pub use heartbeat::Heartbeat;
pub use identity::{DeviceId, InstanceId, MessageId, NodeId, ServerId, SessionId};
pub use inventory::HardwareInventory;
pub use lifecycle::{AvailabilityState, EndpointState, MonitoringPolicy};
pub use message::MessageKind;
pub use metric::{Metric, MetricError, MetricFailure, Percentage};
pub use participant::{Participant, ParticipantRole};
pub use payload::{PayloadError, ProtocolPayload};
pub use process::ProcessSnapshot;
pub use sequence::{SequenceError, SequenceNumber};
pub use service::ServiceSnapshot;
pub use snapshot::{PartialReason, Snapshot, SnapshotCompleteness};
pub use telemetry::HardwareTelemetry;
pub use timestamp::Timestamp;
pub use version::ProtocolVersion;

pub const PROTOCOL_VERSION: u16 = 1;
pub const PRODUCT_NAME: &str = "Pulse One";

pub use event::{CollectorKind, EndpointEvent, EndpointEventKind, Severity};
pub use identity::{EventId, IncidentId, SubscriptionId};
pub use incident::{
    Incident, IncidentKind, IncidentNotification, IncidentNotificationKind, IncidentStatus,
};
pub use live::{LiveData, LiveSample, LiveStreamKind, LiveSubscribe, LiveUnsubscribe};

pub use configuration::{
    AvailabilityConfiguration, ConfigurationError, IntervalMs, MonitoringConfiguration,
    MonitoringIntervals, NotificationConfiguration,
};
pub use profile::BuiltinProfile;

pub use inheritance::{
    AvailabilityOverrides, ConfigurationOverrides, IntervalOverrides, NotificationOverrides,
    ReminderOverride, resolve_configuration,
};

pub use collector_config::{
    ALL_COLLECTORS, CollectorConfiguration, CollectorConfigurations, CollectorOverride,
    CollectorOverrides, EffectiveNodeConfiguration, builtin_collector_configurations,
    resolve_collector_configurations, resolve_node_configuration,
};

pub use live_config::LiveResourceLimits;
pub use monitoring_policy::{MonitoringPolicyConfiguration, MonitoringWindow};
pub use retention::{RetentionPolicy, RetentionSeconds};

pub use unified_config::{
    ConfigurationWarning, EndpointConfiguration, EndpointConfigurationOverrides,
    ResourceWarningThresholds, ServerConfiguration, resolve_endpoint_configuration,
};

pub use config_sync::{
    ConfigurationApplied, ConfigurationApplyResult, ConfigurationRejectionReason,
    ConfigurationRequest, ConfigurationRevision, ConfigurationSnapshot, ConfigurationSyncState,
    ConfigurationUpdate, RevisionError, configuration_sync_state,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_version_is_valid() {
        assert_eq!(PROTOCOL_VERSION, 1);
    }
}
