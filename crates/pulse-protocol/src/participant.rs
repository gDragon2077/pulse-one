use crate::{DeviceId, NodeId, ServerId};
use serde::{Deserialize, Serialize};

/// A declared protocol identity, not proof of authentication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(
    tag = "role",
    content = "id",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Participant {
    Server(ServerId),
    Endpoint(NodeId),
    Mobile(DeviceId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Server,
    Endpoint,
    Mobile,
}

impl Participant {
    pub const fn role(self) -> ParticipantRole {
        match self {
            Self::Server(_) => ParticipantRole::Server,
            Self::Endpoint(_) => ParticipantRole::Endpoint,
            Self::Mobile(_) => ParticipantRole::Mobile,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn participant_roundtrip() {
        let original = Participant::Endpoint(NodeId::generate());
        let json = serde_json::to_string(&original).unwrap();
        let decoded: Participant = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn roles_are_distinct() {
        assert_eq!(
            Participant::Server(ServerId::generate()).role(),
            ParticipantRole::Server
        );

        assert_eq!(
            Participant::Endpoint(NodeId::generate()).role(),
            ParticipantRole::Endpoint
        );

        assert_eq!(
            Participant::Mobile(DeviceId::generate()).role(),
            ParticipantRole::Mobile
        );
    }

    #[test]
    fn unknown_role_is_rejected() {
        let json = r#"{
            "role":"administrator",
            "id":"550e8400-e29b-41d4-a716-446655440000"
        }"#;

        assert!(serde_json::from_str::<Participant>(json).is_err());
    }

    #[test]
    fn nil_participant_id_is_rejected() {
        let json = r#"{
            "role":"endpoint",
            "id":"00000000-0000-0000-0000-000000000000"
        }"#;

        assert!(serde_json::from_str::<Participant>(json).is_err());
    }
}
