use pulse_protocol::{
    DeviceId, InstanceId, MessageEnvelope, MessageHeader, MessageKind, Metric, MetricFailure,
    NodeId, Participant, ParticipantRole, PayloadError, ProcessSnapshot, SequenceNumber, ServerId,
    ServiceSnapshot, SessionId, Timestamp,
    codec::{decode_json, encode_json},
    limits::PayloadLimit,
};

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
fn process_envelope_roundtrip() {
    let payload = ProcessSnapshot {
        instance_id: InstanceId::generate(),
        collected_at: Timestamp::now(),
        collection_duration_ms: 10,
        processes: Metric::missing(MetricFailure::Disabled),
    };

    let original = MessageEnvelope::new(header(MessageKind::ProcessSnapshot), payload).unwrap();

    let limit = PayloadLimit::default();
    let encoded = encode_json(&original, limit).unwrap();

    let decoded: MessageEnvelope<ProcessSnapshot> = decode_json(&encoded, limit).unwrap();

    assert_eq!(original, decoded);
    assert!(decoded.validate_typed().is_ok());
}

#[test]
fn service_envelope_roundtrip() {
    let payload = ServiceSnapshot {
        instance_id: InstanceId::generate(),
        collected_at: Timestamp::now(),
        collection_duration_ms: 10,
        services: Metric::missing(MetricFailure::Unavailable),
    };

    let original = MessageEnvelope::new(header(MessageKind::ServiceSnapshot), payload).unwrap();

    let limit = PayloadLimit::default();
    let encoded = encode_json(&original, limit).unwrap();

    let decoded: MessageEnvelope<ServiceSnapshot> = decode_json(&encoded, limit).unwrap();

    assert_eq!(original, decoded);
    assert!(decoded.validate_typed().is_ok());
}

#[test]
fn process_payload_cannot_impersonate_service_payload() {
    let payload = ProcessSnapshot {
        instance_id: InstanceId::generate(),
        collected_at: Timestamp::now(),
        collection_duration_ms: 10,
        processes: Metric::missing(MetricFailure::Disabled),
    };

    let envelope = MessageEnvelope::new(header(MessageKind::ServiceSnapshot), payload).unwrap();

    assert_eq!(envelope.validate_typed(), Err(PayloadError::KindMismatch));
}

#[test]
fn monitoring_routes_are_restricted() {
    use ParticipantRole::*;

    for kind in [
        MessageKind::Inventory,
        MessageKind::ProcessSnapshot,
        MessageKind::ServiceSnapshot,
    ] {
        assert!(kind.allows_route(Endpoint, Server));
        assert!(!kind.allows_route(Mobile, Server));
        assert!(!kind.allows_route(Server, Endpoint));
        assert!(!kind.allows_route(Endpoint, Mobile));
    }
}

#[test]
fn mobile_cannot_declare_process_snapshot() {
    let result = MessageHeader::new(
        SessionId::generate(),
        Participant::Mobile(DeviceId::generate()),
        Participant::Server(ServerId::generate()),
        MessageKind::ProcessSnapshot,
        SequenceNumber::INITIAL,
    );

    assert!(result.is_err());
}
