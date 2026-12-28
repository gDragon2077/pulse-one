use crate::{
    InstanceId, MessageKind,
    lifecycle::EndpointState,
    payload::{PayloadError, ProtocolPayload},
};
use serde::{Deserialize, Serialize};

/// Heartbeat information is independent of hardware telemetry.
///
/// Runtime instance identifiers change on endpoint process restart.
/// Uptime counters are measured using monotonic clocks where available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heartbeat {
    pub instance_id: InstanceId,
    pub endpoint_state: EndpointState,

    /// Time since the endpoint process started.
    pub agent_uptime_ms: u64,

    /// Host operating-system uptime, if available.
    pub system_uptime_ms: Option<u64>,

    /// Last configuration revision successfully applied.
    /// None indicates that no revision has been applied.
    pub applied_config_revision: Option<u64>,

    /// Endpoint software version.
    pub agent_version: String,
}

impl ProtocolPayload for Heartbeat {
    const KIND: MessageKind = MessageKind::Heartbeat;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if self.agent_version.is_empty()
            || self.agent_version.len() > 64
            || self.agent_version.trim() != self.agent_version
            || self.agent_version.chars().any(char::is_control)
        {
            return Err(PayloadError::InvalidField("agent_version"));
        }

        if self.applied_config_revision == Some(0) {
            return Err(PayloadError::InvalidField("applied_config_revision"));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{
        MessageEnvelope, MessageHeader, NodeId, Participant, SequenceNumber, ServerId, SessionId,
        codec::{decode_json, encode_json},
        limits::PayloadLimit,
    };

    fn heartbeat() -> Heartbeat {
        Heartbeat {
            instance_id: InstanceId::generate(),
            endpoint_state: EndpointState::Running,
            agent_uptime_ms: 10_000,
            system_uptime_ms: Some(360_000),
            applied_config_revision: Some(1),
            agent_version: "0.1.0".to_owned(),
        }
    }

    fn header(kind: MessageKind) -> MessageHeader {
        MessageHeader::new(
            SessionId::generate(),
            Participant::Endpoint(NodeId::generate()),
            Participant::Server(ServerId::generate()),
            kind,
            SequenceNumber::INITIAL,
        )
        .unwrap()
    }

    #[test]
    fn valid_heartbeat_is_accepted() {
        assert!(heartbeat().validate_payload().is_ok());
    }

    #[test]
    fn missing_system_uptime_is_accepted() {
        let mut value = heartbeat();
        value.system_uptime_ms = None;

        assert!(value.validate_payload().is_ok());
    }

    #[test]
    fn initial_configuration_state_is_accepted() {
        let mut value = heartbeat();
        value.applied_config_revision = None;

        assert!(value.validate_payload().is_ok());
    }

    #[test]
    fn zero_configuration_revision_is_rejected() {
        let mut value = heartbeat();
        value.applied_config_revision = Some(0);

        assert_eq!(
            value.validate_payload(),
            Err(PayloadError::InvalidField("applied_config_revision"))
        );
    }

    #[test]
    fn empty_agent_version_is_rejected() {
        let mut value = heartbeat();
        value.agent_version.clear();

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn excessive_agent_version_is_rejected() {
        let mut value = heartbeat();
        value.agent_version = "x".repeat(65);

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn control_characters_are_rejected() {
        let mut value = heartbeat();
        value.agent_version = "0.1\n.0".to_owned();

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn surrounding_whitespace_is_rejected() {
        let mut value = heartbeat();
        value.agent_version = " 0.1.0 ".to_owned();

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn heartbeat_roundtrip() {
        let original = heartbeat();

        let encoded = encode_json(&original, PayloadLimit::default()).unwrap();

        let decoded: Heartbeat = decode_json(&encoded, PayloadLimit::default()).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }

    #[test]
    fn unknown_heartbeat_fields_are_rejected() {
        let mut json = serde_json::to_value(heartbeat()).unwrap();

        json["unexpected"] = serde_json::json!(true);

        assert!(serde_json::from_value::<Heartbeat>(json).is_err());
    }

    #[test]
    fn typed_heartbeat_envelope_is_accepted() {
        let envelope = MessageEnvelope::new(header(MessageKind::Heartbeat), heartbeat()).unwrap();

        assert!(envelope.validate_typed().is_ok());
    }

    #[test]
    fn mismatched_message_kind_is_rejected() {
        let envelope = MessageEnvelope::new(header(MessageKind::Telemetry), heartbeat()).unwrap();

        assert_eq!(envelope.validate_typed(), Err(PayloadError::KindMismatch));
    }

    #[test]
    fn invalid_payload_is_rejected_by_typed_validation() {
        let mut value = heartbeat();
        value.agent_version.clear();

        let envelope = MessageEnvelope::new(header(MessageKind::Heartbeat), value).unwrap();

        assert!(envelope.validate_typed().is_err());
    }

    #[test]
    fn complete_heartbeat_envelope_roundtrip() {
        let original = MessageEnvelope::new(header(MessageKind::Heartbeat), heartbeat()).unwrap();

        let limit = PayloadLimit::default();

        let encoded = encode_json(&original, limit).unwrap();

        let decoded: MessageEnvelope<Heartbeat> = decode_json(&encoded, limit).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_typed().is_ok());
    }

    #[test]
    fn new_instance_identifiers_are_distinct() {
        assert_ne!(InstanceId::generate(), InstanceId::generate());
    }
}
