use crate::{
    MessageId, ProtocolVersion, SessionId, Timestamp, message::MessageKind,
    participant::Participant, sequence::SequenceNumber,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EnvelopeError {
    #[error("message route is not permitted")]
    InvalidRoute,

    #[error("sender and recipient are identical")]
    IdenticalParticipants,

    #[error("message cannot correlate with itself")]
    SelfCorrelation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageHeader {
    pub version: ProtocolVersion,
    pub message_id: MessageId,
    pub session_id: SessionId,
    pub correlation_id: Option<MessageId>,
    pub sender: Participant,
    pub recipient: Participant,
    pub kind: MessageKind,
    pub sequence: SequenceNumber,
    pub sent_at: Timestamp,
}

impl MessageHeader {
    pub fn new(
        session_id: SessionId,
        sender: Participant,
        recipient: Participant,
        kind: MessageKind,
        sequence: SequenceNumber,
    ) -> Result<Self, EnvelopeError> {
        let header = Self {
            version: ProtocolVersion::CURRENT,
            message_id: MessageId::generate(),
            session_id,
            correlation_id: None,
            sender,
            recipient,
            kind,
            sequence,
            sent_at: Timestamp::now(),
        };

        header.validate()?;

        Ok(header)
    }

    pub fn validate(&self) -> Result<(), EnvelopeError> {
        if self.sender == self.recipient {
            return Err(EnvelopeError::IdenticalParticipants);
        }

        if !self
            .kind
            .allows_route(self.sender.role(), self.recipient.role())
        {
            return Err(EnvelopeError::InvalidRoute);
        }

        if self.correlation_id == Some(self.message_id) {
            return Err(EnvelopeError::SelfCorrelation);
        }

        Ok(())
    }
}

/// Transport-independent message container.
///
/// Payload-specific validation and authenticated session
/// binding must be performed before processing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageEnvelope<T> {
    pub header: MessageHeader,
    pub payload: T,
}

impl<T> MessageEnvelope<T> {
    pub fn new(header: MessageHeader, payload: T) -> Result<Self, EnvelopeError> {
        header.validate()?;

        Ok(Self { header, payload })
    }

    pub fn validate(&self) -> Result<(), EnvelopeError> {
        self.header.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DeviceId, NodeId, ServerId};

    fn heartbeat_header() -> MessageHeader {
        MessageHeader::new(
            SessionId::generate(),
            Participant::Endpoint(NodeId::generate()),
            Participant::Server(ServerId::generate()),
            MessageKind::Heartbeat,
            SequenceNumber::INITIAL,
        )
        .unwrap()
    }

    #[test]
    fn valid_header_is_accepted() {
        assert!(heartbeat_header().validate().is_ok());
    }

    #[test]
    fn invalid_route_is_rejected() {
        let mut header = heartbeat_header();

        header.sender = Participant::Mobile(DeviceId::generate());

        assert_eq!(header.validate(), Err(EnvelopeError::InvalidRoute));
    }

    #[test]
    fn identical_participants_are_rejected() {
        let mut header = heartbeat_header();
        header.recipient = header.sender;

        assert_eq!(header.validate(), Err(EnvelopeError::IdenticalParticipants));
    }

    #[test]
    fn self_correlation_is_rejected() {
        let mut header = heartbeat_header();
        header.correlation_id = Some(header.message_id);

        assert_eq!(header.validate(), Err(EnvelopeError::SelfCorrelation));
    }

    #[test]
    fn envelope_roundtrip() {
        let original = MessageEnvelope::new(heartbeat_header(), 42_u32).unwrap();

        let json = serde_json::to_string(&original).unwrap();

        let decoded: MessageEnvelope<u32> = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }

    #[test]
    fn unsupported_envelope_version_is_rejected() {
        let envelope = MessageEnvelope::new(heartbeat_header(), 42_u32).unwrap();

        let mut json = serde_json::to_value(envelope).unwrap();

        json["header"]["version"] = serde_json::json!(999);

        assert!(serde_json::from_value::<MessageEnvelope<u32>>(json).is_err());
    }

    #[test]
    fn decoded_route_requires_validation() {
        let mut header = heartbeat_header();

        header.sender = Participant::Mobile(DeviceId::generate());

        let json = serde_json::to_string(&header).unwrap();

        let decoded: MessageHeader = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded.validate(), Err(EnvelopeError::InvalidRoute));
    }

    #[test]
    fn unknown_header_field_is_rejected() {
        let mut json = serde_json::to_value(heartbeat_header()).unwrap();

        json["unexpected"] = serde_json::json!(true);

        assert!(serde_json::from_value::<MessageHeader>(json).is_err());
    }
}
