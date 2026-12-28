use crate::ProtocolError;
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            pub fn generate() -> Self {
                Self(Uuid::new_v4())
            }

            pub fn from_uuid(value: Uuid) -> Result<Self, ProtocolError> {
                if value.is_nil() {
                    return Err(ProtocolError::InvalidIdentifier);
                }

                Ok(Self(value))
            }

            pub fn parse(value: &str) -> Result<Self, ProtocolError> {
                let uuid = Uuid::parse_str(value).map_err(|_| ProtocolError::InvalidIdentifier)?;

                Self::from_uuid(uuid)
            }

            pub const fn as_uuid(self) -> Uuid {
                self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let uuid = Uuid::deserialize(deserializer)?;

                Self::from_uuid(uuid).map_err(serde::de::Error::custom)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

define_id!(ServerId);
define_id!(NodeId);
define_id!(DeviceId);
define_id!(MessageId);
define_id!(SessionId);
define_id!(InstanceId);
define_id!(EventId);
define_id!(IncidentId);
define_id!(SubscriptionId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_identifiers_are_non_nil() {
        assert!(!ServerId::generate().as_uuid().is_nil());
        assert!(!NodeId::generate().as_uuid().is_nil());
        assert!(!DeviceId::generate().as_uuid().is_nil());
        assert!(!MessageId::generate().as_uuid().is_nil());
    }

    #[test]
    fn identifiers_roundtrip() {
        let original = NodeId::generate();
        let json = serde_json::to_string(&original).unwrap();
        let decoded: NodeId = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn malformed_identifiers_are_rejected() {
        assert!(NodeId::parse("invalid").is_err());
    }

    #[test]
    fn nil_identifiers_are_rejected() {
        assert!(NodeId::from_uuid(Uuid::nil()).is_err());
    }

    #[test]
    fn nil_identifiers_cannot_be_deserialized() {
        let json = "\"00000000-0000-0000-0000-000000000000\"";

        assert!(serde_json::from_str::<NodeId>(json).is_err());
    }
}
