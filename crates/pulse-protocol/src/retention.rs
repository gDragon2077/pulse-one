use crate::ConfigurationError;
use serde::{Deserialize, Serialize};

pub const SECONDS_PER_DAY: u64 = 86_400;
pub const MAX_RETENTION_SECONDS: u64 = 3650 * SECONDS_PER_DAY;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "u64")]
pub struct RetentionSeconds(u64);

impl RetentionSeconds {
    pub fn new(value: u64) -> Result<Self, ConfigurationError> {
        Self::try_from(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }

    pub fn from_days(days: u64) -> Result<Self, ConfigurationError> {
        let seconds = days
            .checked_mul(SECONDS_PER_DAY)
            .ok_or(ConfigurationError::InvalidField("retention overflow"))?;

        Self::new(seconds)
    }
}

impl TryFrom<u64> for RetentionSeconds {
    type Error = ConfigurationError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if !(1..=MAX_RETENTION_SECONDS).contains(&value) {
            return Err(ConfigurationError::InvalidField("retention duration"));
        }

        Ok(Self(value))
    }
}

impl From<RetentionSeconds> for u64 {
    fn from(value: RetentionSeconds) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetentionPolicy {
    pub raw_telemetry: RetentionSeconds,
    pub minute_aggregates: RetentionSeconds,
    pub quarter_hour_aggregates: RetentionSeconds,
    pub hourly_aggregates: RetentionSeconds,
    pub endpoint_events: RetentionSeconds,

    /// Retention begins after incident resolution.
    pub resolved_incidents: RetentionSeconds,
}

impl RetentionPolicy {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.raw_telemetry > self.minute_aggregates
            || self.minute_aggregates > self.quarter_hour_aggregates
            || self.quarter_hour_aggregates > self.hourly_aggregates
        {
            return Err(ConfigurationError::InvalidRelationship(
                "telemetry retention tiers must be nondecreasing",
            ));
        }

        for (retention, bucket_seconds) in [
            (self.minute_aggregates, 60),
            (self.quarter_hour_aggregates, 900),
            (self.hourly_aggregates, 3600),
        ] {
            if retention.value() < bucket_seconds {
                return Err(ConfigurationError::InvalidRelationship(
                    "aggregate retention must cover its bucket",
                ));
            }
        }

        Ok(())
    }
}

impl Default for RetentionPolicy {
    fn default() -> Self {
        Self {
            raw_telemetry: RetentionSeconds(SECONDS_PER_DAY),
            minute_aggregates: RetentionSeconds(7 * SECONDS_PER_DAY),
            quarter_hour_aggregates: RetentionSeconds(30 * SECONDS_PER_DAY),
            hourly_aggregates: RetentionSeconds(365 * SECONDS_PER_DAY),
            endpoint_events: RetentionSeconds(90 * SECONDS_PER_DAY),
            resolved_incidents: RetentionSeconds(365 * SECONDS_PER_DAY),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_is_valid() {
        assert!(RetentionPolicy::default().validate().is_ok());
    }

    #[test]
    fn default_raw_retention_is_one_day() {
        assert_eq!(RetentionPolicy::default().raw_telemetry.value(), 86_400);
    }

    #[test]
    fn zero_retention_is_rejected() {
        assert!(RetentionSeconds::new(0).is_err());
    }

    #[test]
    fn maximum_retention_is_accepted() {
        assert!(RetentionSeconds::new(MAX_RETENTION_SECONDS).is_ok());
    }

    #[test]
    fn excessive_retention_is_rejected() {
        assert!(RetentionSeconds::new(MAX_RETENTION_SECONDS + 1).is_err());
    }

    #[test]
    fn day_conversion_overflow_is_rejected() {
        assert!(RetentionSeconds::from_days(u64::MAX).is_err());
    }

    #[test]
    fn day_conversion_is_correct() {
        assert_eq!(RetentionSeconds::from_days(7).unwrap().value(), 604_800);
    }

    #[test]
    fn invalid_tier_order_is_rejected() {
        let policy = RetentionPolicy {
            raw_telemetry: RetentionSeconds::from_days(8).unwrap(),
            ..Default::default()
        };

        assert!(policy.validate().is_err());
    }

    #[test]
    fn insufficient_aggregate_retention_is_rejected() {
        let policy = RetentionPolicy {
            raw_telemetry: RetentionSeconds::new(1).unwrap(),
            minute_aggregates: RetentionSeconds::new(30).unwrap(),
            ..Default::default()
        };

        assert!(policy.validate().is_err());
    }

    #[test]
    fn custom_event_retention_is_supported() {
        let policy = RetentionPolicy {
            endpoint_events: RetentionSeconds::from_days(14).unwrap(),
            ..Default::default()
        };

        assert!(policy.validate().is_ok());
    }

    #[test]
    fn invalid_wire_retention_is_rejected() {
        assert!(serde_json::from_str::<RetentionSeconds>("0").is_err());
    }

    #[test]
    fn retention_policy_roundtrip() {
        let original = RetentionPolicy::default();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: RetentionPolicy = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }
}
