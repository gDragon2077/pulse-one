use pulse_protocol::{
    DeviceId, EndpointEvent, EndpointEventKind, EventId, InstanceId, LiveStreamKind, LiveSubscribe,
    MessageEnvelope, MessageHeader, MessageKind, NodeId, Participant, ParticipantRole,
    PayloadError, SequenceNumber, ServerId, SessionId, Severity, SubscriptionId, Timestamp,
    codec::{decode_json, encode_json},
    limits::PayloadLimit,
};

#[test]
fn live_sample_routes_are_restricted() {
    use ParticipantRole::*;

    let kind = MessageKind::LiveSample;

    assert!(kind.allows_route(Endpoint, Server));
    assert!(kind.allows_route(Server, Mobile));

    assert!(!kind.allows_route(Mobile, Server));
    assert!(!kind.allows_route(Endpoint, Mobile));
    assert!(!kind.allows_route(Server, Endpoint));
}

#[test]
fn incident_notifications_are_server_authoritative() {
    use ParticipantRole::*;

    let kind = MessageKind::IncidentNotification;

    assert!(kind.allows_route(Server, Mobile));
    assert!(!kind.allows_route(Endpoint, Server));
    assert!(!kind.allows_route(Mobile, Server));
}

#[test]
fn endpoint_event_envelope_roundtrip() {
    let header = MessageHeader::new(
        SessionId::generate(),
        Participant::Endpoint(NodeId::generate()),
        Participant::Server(ServerId::generate()),
        MessageKind::EndpointEvent,
        SequenceNumber::INITIAL,
    )
    .unwrap();

    let payload = EndpointEvent {
        event_id: EventId::generate(),
        instance_id: InstanceId::generate(),
        occurred_at: Timestamp::now(),
        severity: Severity::Info,
        event: EndpointEventKind::AgentStarted,
    };

    let original = MessageEnvelope::new(header, payload).unwrap();

    let limit = PayloadLimit::default();

    let encoded = encode_json(&original, limit).unwrap();

    let decoded: MessageEnvelope<EndpointEvent> = decode_json(&encoded, limit).unwrap();

    assert_eq!(original, decoded);
    assert!(decoded.validate_typed().is_ok());
}

#[test]
fn mobile_live_subscription_roundtrip() {
    let header = MessageHeader::new(
        SessionId::generate(),
        Participant::Mobile(DeviceId::generate()),
        Participant::Server(ServerId::generate()),
        MessageKind::LiveSubscribe,
        SequenceNumber::INITIAL,
    )
    .unwrap();

    let payload = LiveSubscribe {
        subscription_id: SubscriptionId::generate(),
        node_id: NodeId::generate(),
        streams: vec![LiveStreamKind::Hardware, LiveStreamKind::Processes],
        interval_ms: 2000,
        lease_duration_ms: 60_000,
    };

    let original = MessageEnvelope::new(header, payload).unwrap();

    let limit = PayloadLimit::default();

    let encoded = encode_json(&original, limit).unwrap();

    let decoded: MessageEnvelope<LiveSubscribe> = decode_json(&encoded, limit).unwrap();

    assert_eq!(original, decoded);
    assert!(decoded.validate_typed().is_ok());
}

#[test]
fn subscription_cannot_impersonate_unsubscribe() {
    let header = MessageHeader::new(
        SessionId::generate(),
        Participant::Mobile(DeviceId::generate()),
        Participant::Server(ServerId::generate()),
        MessageKind::LiveUnsubscribe,
        SequenceNumber::INITIAL,
    )
    .unwrap();

    let payload = LiveSubscribe {
        subscription_id: SubscriptionId::generate(),
        node_id: NodeId::generate(),
        streams: vec![LiveStreamKind::Hardware],
        interval_ms: 1000,
        lease_duration_ms: 60_000,
    };

    let envelope = MessageEnvelope::new(header, payload).unwrap();

    assert_eq!(envelope.validate_typed(), Err(PayloadError::KindMismatch));
}
