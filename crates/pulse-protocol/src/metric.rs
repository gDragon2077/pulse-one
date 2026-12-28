use crate::Timestamp;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MetricError {
    #[error("percentage outside the valid range")]
    InvalidPercentage,

    #[error("invalid numeric measurement")]
    InvalidNumber,
}

/// Percentage expressed in basis points.
///
/// 10000 = 100.00%, 1 = 0.01%.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct Percentage(u16);

impl Percentage {
    pub const ZERO: Self = Self(0);
    pub const FULL: Self = Self(10_000);

    pub fn from_basis_points(value: u16) -> Result<Self, MetricError> {
        if value > 10_000 {
            return Err(MetricError::InvalidPercentage);
        }

        Ok(Self(value))
    }

    pub fn from_percent(value: f64) -> Result<Self, MetricError> {
        if !value.is_finite() {
            return Err(MetricError::InvalidNumber);
        }

        if !(0.0..=100.0).contains(&value) {
            return Err(MetricError::InvalidPercentage);
        }

        Self::from_basis_points((value * 100.0).round() as u16)
    }

    pub const fn basis_points(self) -> u16 {
        self.0
    }

    pub fn as_percent(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

impl TryFrom<u16> for Percentage {
    type Error = MetricError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::from_basis_points(value)
    }
}

impl From<Percentage> for u16 {
    fn from(value: Percentage) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricFailure {
    Unsupported,
    Unavailable,
    Disabled,
    PermissionDenied,
    CollectionFailed,
    Timeout,
}

/// A measurement or an explicit explanation of its absence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Metric<T> {
    Available { value: T, observed_at: Timestamp },
    Missing { reason: MetricFailure },
}

impl<T> Metric<T> {
    pub fn available(value: T, observed_at: Timestamp) -> Self {
        Self::Available { value, observed_at }
    }

    pub const fn missing(reason: MetricFailure) -> Self {
        Self::Missing { reason }
    }

    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Available { value, .. } => Some(value),
            Self::Missing { .. } => None,
        }
    }

    pub const fn is_available(&self) -> bool {
        matches!(self, Self::Available { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_boundaries() {
        assert_eq!(Percentage::from_percent(0.0).unwrap(), Percentage::ZERO);

        assert_eq!(Percentage::from_percent(100.0).unwrap(), Percentage::FULL);
    }

    #[test]
    fn percentage_precision() {
        let value = Percentage::from_percent(42.25).unwrap();

        assert_eq!(value.basis_points(), 4225);
        assert_eq!(value.as_percent(), 42.25);
    }

    #[test]
    fn invalid_percentages_are_rejected() {
        for value in [-1.0, 100.01, f64::NAN, f64::INFINITY] {
            assert!(Percentage::from_percent(value).is_err());
        }
    }

    #[test]
    fn invalid_wire_percentage_is_rejected() {
        assert!(serde_json::from_str::<Percentage>("10001").is_err());
    }

    #[test]
    fn available_zero_is_not_missing() {
        let metric = Metric::available(0_u64, Timestamp::now());

        assert!(metric.is_available());
        assert_eq!(metric.value(), Some(&0));
    }

    #[test]
    fn missing_metric_has_no_value() {
        let metric = Metric::<u64>::missing(MetricFailure::Unsupported);

        assert!(!metric.is_available());
        assert_eq!(metric.value(), None);
    }

    #[test]
    fn metric_roundtrip() {
        let original = Metric::available(Percentage::from_percent(75.0).unwrap(), Timestamp::now());

        let json = serde_json::to_string(&original).unwrap();

        let decoded: Metric<Percentage> = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn missing_metric_roundtrip() {
        let original = Metric::<u64>::missing(MetricFailure::Disabled);

        let json = serde_json::to_string(&original).unwrap();

        let decoded: Metric<u64> = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }
}
