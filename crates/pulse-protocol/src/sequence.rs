use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SequenceError {
    #[error("sequence number exhausted")]
    Exhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SequenceNumber(u64);

impl SequenceNumber {
    pub const INITIAL: Self = Self(0);

    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }

    pub fn next(self) -> Result<Self, SequenceError> {
        self.0
            .checked_add(1)
            .map(Self)
            .ok_or(SequenceError::Exhausted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_increments() {
        assert_eq!(SequenceNumber::INITIAL.next().unwrap().value(), 1);
    }

    #[test]
    fn sequence_overflow_is_rejected() {
        assert_eq!(
            SequenceNumber::new(u64::MAX).next(),
            Err(SequenceError::Exhausted)
        );
    }

    #[test]
    fn negative_sequence_is_rejected() {
        assert!(serde_json::from_str::<SequenceNumber>("-1").is_err());
    }

    #[test]
    fn sequence_roundtrip() {
        let original = SequenceNumber::new(42);
        let json = serde_json::to_string(&original).unwrap();
        let decoded: SequenceNumber = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }
}
