use crate::{PROTOCOL_VERSION, ProtocolError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct ProtocolVersion(u16);

impl ProtocolVersion {
    pub const CURRENT: Self = Self(PROTOCOL_VERSION);

    pub fn new(value: u16) -> Result<Self, ProtocolError> {
        if value != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(value));
        }

        Ok(Self(value))
    }

    pub const fn value(self) -> u16 {
        self.0
    }

    pub fn validate(self) -> Result<(), ProtocolError> {
        Self::new(self.0).map(|_| ())
    }
}

impl TryFrom<u16> for ProtocolVersion {
    type Error = ProtocolError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<ProtocolVersion> for u16 {
    fn from(value: ProtocolVersion) -> Self {
        value.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_version_is_supported() {
        assert!(ProtocolVersion::CURRENT.validate().is_ok());
    }

    #[test]
    fn unsupported_versions_are_rejected() {
        for value in [0, 2, u16::MAX] {
            assert!(ProtocolVersion::new(value).is_err());
        }
    }

    #[test]
    fn unsupported_wire_version_is_rejected() {
        assert!(serde_json::from_str::<ProtocolVersion>("999").is_err());
    }

    #[test]
    fn version_roundtrip() {
        let json = serde_json::to_string(&ProtocolVersion::CURRENT).unwrap();

        assert_eq!(json, "1");

        let decoded: ProtocolVersion = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded, ProtocolVersion::CURRENT);
    }
}
