use crate::{
    HardwareTelemetry, InstanceId, MessageKind, NodeId, PayloadError, ProcessSnapshot,
    ProtocolPayload, SequenceNumber, ServiceSnapshot, SubscriptionId, Timestamp,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Defensive protocol ceilings, not runtime defaults.
pub const MIN_LIVE_INTERVAL_MS: u64 = 100;
pub const MAX_LIVE_INTERVAL_MS: u64 = 3_600_000;
pub const MAX_LIVE_LEASE_MS: u64 = 86_400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveStreamKind {
    Hardware,
    Processes,
    Services,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveSubscribe {
    pub subscription_id: SubscriptionId,
    pub node_id: NodeId,
    pub streams: Vec<LiveStreamKind>,
    pub interval_ms: u64,
    pub lease_duration_ms: u64,
}

impl ProtocolPayload for LiveSubscribe {
    const KIND: MessageKind = MessageKind::LiveSubscribe;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if !(MIN_LIVE_INTERVAL_MS..=MAX_LIVE_INTERVAL_MS).contains(&self.interval_ms) {
            return Err(PayloadError::InvalidField("live.interval_ms"));
        }

        if self.lease_duration_ms < self.interval_ms || self.lease_duration_ms > MAX_LIVE_LEASE_MS {
            return Err(PayloadError::InvalidField("live.lease_duration_ms"));
        }

        if self.streams.is_empty() || self.streams.len() > 3 {
            return Err(PayloadError::InvalidField("live.streams"));
        }

        let unique: HashSet<_> = self.streams.iter().copied().collect();

        if unique.len() != self.streams.len() {
            return Err(PayloadError::InvalidField("live.streams"));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveUnsubscribe {
    pub subscription_id: SubscriptionId,
    pub node_id: NodeId,
}

impl ProtocolPayload for LiveUnsubscribe {
    const KIND: MessageKind = MessageKind::LiveUnsubscribe;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "stream",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum LiveData {
    Hardware(Box<HardwareTelemetry>),
    Processes(Box<ProcessSnapshot>),
    Services(Box<ServiceSnapshot>),
}

impl LiveData {
    pub const fn stream_kind(&self) -> LiveStreamKind {
        match self {
            Self::Hardware(_) => LiveStreamKind::Hardware,
            Self::Processes(_) => LiveStreamKind::Processes,
            Self::Services(_) => LiveStreamKind::Services,
        }
    }

    pub fn instance_id(&self) -> InstanceId {
        match self {
            Self::Hardware(value) => value.instance_id,
            Self::Processes(value) => value.instance_id,
            Self::Services(value) => value.instance_id,
        }
    }

    pub fn validate(&self) -> Result<(), PayloadError> {
        match self {
            Self::Hardware(value) => value.validate_payload(),
            Self::Processes(value) => value.validate_payload(),
            Self::Services(value) => value.validate_payload(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveSample {
    pub subscription_id: SubscriptionId,
    pub node_id: NodeId,
    pub instance_id: InstanceId,
    pub sample_sequence: SequenceNumber,
    pub sampled_at: Timestamp,
    pub data: LiveData,
}

impl ProtocolPayload for LiveSample {
    const KIND: MessageKind = MessageKind::LiveSample;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if self.instance_id != self.data.instance_id() {
            return Err(PayloadError::InvalidField("live.instance_id"));
        }

        self.data.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Metric, MetricFailure};

    fn subscription() -> LiveSubscribe {
        LiveSubscribe {
            subscription_id: SubscriptionId::generate(),
            node_id: NodeId::generate(),
            streams: vec![LiveStreamKind::Hardware],
            interval_ms: 1000,
            lease_duration_ms: 60_000,
        }
    }

    fn sample() -> LiveSample {
        let instance_id = InstanceId::generate();

        LiveSample {
            subscription_id: SubscriptionId::generate(),
            node_id: NodeId::generate(),
            instance_id,
            sample_sequence: SequenceNumber::INITIAL,
            sampled_at: Timestamp::now(),
            data: LiveData::Processes(Box::new(ProcessSnapshot {
                instance_id,
                collected_at: Timestamp::now(),
                collection_duration_ms: 10,
                processes: Metric::missing(MetricFailure::Unavailable),
            })),
        }
    }

    #[test]
    fn valid_subscription_is_accepted() {
        assert!(subscription().validate_payload().is_ok());
    }

    #[test]
    fn zero_interval_is_rejected() {
        let mut value = subscription();
        value.interval_ms = 0;

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn excessive_interval_is_rejected() {
        let mut value = subscription();
        value.interval_ms = MAX_LIVE_INTERVAL_MS + 1;

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn lease_shorter_than_interval_is_rejected() {
        let mut value = subscription();
        value.lease_duration_ms = value.interval_ms - 1;

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn excessive_lease_is_rejected() {
        let mut value = subscription();
        value.lease_duration_ms = MAX_LIVE_LEASE_MS + 1;

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn empty_stream_list_is_rejected() {
        let mut value = subscription();
        value.streams.clear();

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn duplicate_streams_are_rejected() {
        let mut value = subscription();

        value.streams = vec![LiveStreamKind::Hardware, LiveStreamKind::Hardware];

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn subscription_roundtrip() {
        let original = subscription();

        let json = serde_json::to_string(&original).unwrap();

        let decoded: LiveSubscribe = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn valid_live_sample() {
        assert!(sample().validate_payload().is_ok());
    }

    #[test]
    fn mismatched_instance_is_rejected() {
        let mut value = sample();
        value.instance_id = InstanceId::generate();

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn live_sample_roundtrip() {
        let original = sample();

        let json = serde_json::to_string(&original).unwrap();

        let decoded: LiveSample = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }
}
