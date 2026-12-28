use crate::ProtocolError;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "i64", into = "i64")]
pub struct Timestamp(i64);

impl Timestamp {
    pub fn now() -> Self {
        Self(OffsetDateTime::now_utc().unix_timestamp())
    }

    pub fn from_unix_seconds(value: i64) -> Result<Self, ProtocolError> {
        OffsetDateTime::from_unix_timestamp(value).map_err(|_| ProtocolError::InvalidTimestamp)?;

        Ok(Self(value))
    }

    pub const fn unix_seconds(self) -> i64 {
        self.0
    }

    pub fn to_rfc3339(self) -> Result<String, ProtocolError> {
        OffsetDateTime::from_unix_timestamp(self.0)
            .map_err(|_| ProtocolError::InvalidTimestamp)?
            .format(&Rfc3339)
            .map_err(|_| ProtocolError::InvalidTimestamp)
    }
}

impl TryFrom<i64> for Timestamp {
    type Error = ProtocolError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Self::from_unix_seconds(value)
    }
}

impl From<Timestamp> for i64 {
    fn from(value: Timestamp) -> Self {
        value.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_epoch_is_valid() {
        let timestamp = Timestamp::from_unix_seconds(0).unwrap();

        assert_eq!(timestamp.to_rfc3339().unwrap(), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn extreme_timestamp_is_rejected() {
        assert!(Timestamp::from_unix_seconds(i64::MAX).is_err());
    }

    #[test]
    fn invalid_wire_timestamp_is_rejected() {
        let json = i64::MAX.to_string();

        assert!(serde_json::from_str::<Timestamp>(&json).is_err());
    }

    #[test]
    fn timestamp_roundtrip() {
        let timestamp = Timestamp::now();
        let json = serde_json::to_string(&timestamp).unwrap();
        let decoded: Timestamp = serde_json::from_str(&json).unwrap();

        assert_eq!(timestamp, decoded);
    }
}
