use crate::PayloadError;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartialReason {
    LimitReached,
    PermissionDenied,
    CollectionFailed,
    Timeout,
    ConcurrentChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum SnapshotCompleteness {
    Complete,
    Partial { reason: PartialReason },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot<T> {
    pub completeness: SnapshotCompleteness,
    pub items: Vec<T>,
}

impl<T> Snapshot<T> {
    pub fn validate<K: Eq + Hash>(
        &self,
        maximum: usize,
        field: &'static str,
        identity: impl Fn(&T) -> K,
    ) -> Result<(), PayloadError> {
        if self.items.len() > maximum {
            return Err(PayloadError::InvalidField(field));
        }

        let mut identities = HashSet::new();

        for item in &self.items {
            if !identities.insert(identity(item)) {
                return Err(PayloadError::InvalidField(field));
            }
        }

        Ok(())
    }
}

pub(crate) fn valid_text(value: &str, maximum: usize) -> bool {
    !value.is_empty()
        && value.len() <= maximum
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_empty_snapshot_is_valid() {
        let snapshot = Snapshot::<u32> {
            completeness: SnapshotCompleteness::Complete,
            items: vec![],
        };

        assert!(snapshot.validate(10, "items", |v| *v).is_ok());
    }

    #[test]
    fn partial_empty_snapshot_is_valid() {
        let snapshot = Snapshot::<u32> {
            completeness: SnapshotCompleteness::Partial {
                reason: PartialReason::PermissionDenied,
            },
            items: vec![],
        };

        assert!(snapshot.validate(10, "items", |v| *v).is_ok());
    }

    #[test]
    fn duplicate_items_are_rejected() {
        let snapshot = Snapshot {
            completeness: SnapshotCompleteness::Complete,
            items: vec![1, 1],
        };

        assert!(snapshot.validate(10, "items", |v| *v).is_err());
    }

    #[test]
    fn excessive_items_are_rejected() {
        let snapshot = Snapshot {
            completeness: SnapshotCompleteness::Complete,
            items: vec![1, 2, 3],
        };

        assert!(snapshot.validate(2, "items", |v| *v).is_err());
    }

    #[test]
    fn partial_snapshot_roundtrip() {
        let original = Snapshot {
            completeness: SnapshotCompleteness::Partial {
                reason: PartialReason::Timeout,
            },
            items: vec![1_u32, 2],
        };

        let json = serde_json::to_string(&original).unwrap();
        let decoded: Snapshot<u32> = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn invalid_text_is_rejected() {
        for value in ["", " test", "test ", "test\nvalue"] {
            assert!(!valid_text(value, 256));
        }

        assert!(!valid_text("12345", 4));
    }
}
