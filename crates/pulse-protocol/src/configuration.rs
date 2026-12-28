use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Defensive protocol bounds, not operational defaults.
pub const MIN_INTERVAL_MS: u64 = 100;
pub const MAX_INTERVAL_MS: u64 = 604_800_000;

pub const MAX_RECOVERY_CONFIRMATIONS: u32 = 1024;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigurationError {
    #[error("invalid interval: {0} ms")]
    InvalidInterval(u64),

    #[error("invalid configuration field: {0}")]
    InvalidField(&'static str),

    #[error("invalid configuration relationship: {0}")]
    InvalidRelationship(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "u64")]
pub struct IntervalMs(u64);

impl IntervalMs {
    pub fn new(value: u64) -> Result<Self, ConfigurationError> {
        Self::try_from(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }

    pub const fn duration(self) -> Duration {
        Duration::from_millis(self.0)
    }
}

impl TryFrom<u64> for IntervalMs {
    type Error = ConfigurationError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if !(MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(&value) {
            return Err(ConfigurationError::InvalidInterval(value));
        }

        Ok(Self(value))
    }
}

impl From<IntervalMs> for u64 {
    fn from(value: IntervalMs) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonitoringIntervals {
    pub heartbeat: IntervalMs,
    pub telemetry_transmission: IntervalMs,
    pub live_sampling: IntervalMs,
}

impl MonitoringIntervals {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        use crate::live::{MAX_LIVE_INTERVAL_MS, MIN_LIVE_INTERVAL_MS};

        if !(MIN_LIVE_INTERVAL_MS..=MAX_LIVE_INTERVAL_MS).contains(&self.live_sampling.value()) {
            return Err(ConfigurationError::InvalidField("live_sampling"));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AvailabilityConfiguration {
    pub suspect_after: IntervalMs,
    pub offline_after: IntervalMs,
    pub recovery_confirmations: u32,
}

impl AvailabilityConfiguration {
    pub fn validate(&self, heartbeat: IntervalMs) -> Result<(), ConfigurationError> {
        if self.suspect_after <= heartbeat {
            return Err(ConfigurationError::InvalidRelationship(
                "suspect_after must exceed heartbeat",
            ));
        }

        if self.offline_after <= self.suspect_after {
            return Err(ConfigurationError::InvalidRelationship(
                "offline_after must exceed suspect_after",
            ));
        }

        if !(1..=MAX_RECOVERY_CONFIRMATIONS).contains(&self.recovery_confirmations) {
            return Err(ConfigurationError::InvalidField("recovery_confirmations"));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotificationConfiguration {
    pub enabled: bool,
    pub notify_on_incident: bool,
    pub notify_on_recovery: bool,

    /// None disables repeated incident reminders.
    pub reminder_interval: Option<IntervalMs>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonitoringConfiguration {
    pub intervals: MonitoringIntervals,
    pub availability: AvailabilityConfiguration,
    pub notifications: NotificationConfiguration,
}

impl MonitoringConfiguration {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        self.intervals.validate()?;

        self.availability.validate(self.intervals.heartbeat)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::BuiltinProfile;

    #[test]
    fn zero_interval_is_rejected() {
        assert!(IntervalMs::new(0).is_err());
    }

    #[test]
    fn interval_below_minimum_is_rejected() {
        assert!(IntervalMs::new(MIN_INTERVAL_MS - 1).is_err());
    }

    #[test]
    fn excessive_interval_is_rejected() {
        assert!(IntervalMs::new(MAX_INTERVAL_MS + 1).is_err());
    }

    #[test]
    fn minimum_interval_is_accepted() {
        assert!(IntervalMs::new(MIN_INTERVAL_MS).is_ok());
    }

    #[test]
    fn maximum_interval_is_accepted() {
        assert!(IntervalMs::new(MAX_INTERVAL_MS).is_ok());
    }

    #[test]
    fn interval_converts_to_duration() {
        let value = IntervalMs::new(1500).unwrap();

        assert_eq!(value.duration(), Duration::from_millis(1500));
    }

    #[test]
    fn invalid_wire_interval_is_rejected() {
        assert!(serde_json::from_str::<IntervalMs>("0").is_err());
    }

    #[test]
    fn interval_roundtrip() {
        let original = IntervalMs::new(1234).unwrap();

        let json = serde_json::to_string(&original).unwrap();

        let decoded: IntervalMs = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn suspect_must_exceed_heartbeat() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.availability.suspect_after = config.intervals.heartbeat;

        assert!(config.validate().is_err());
    }

    #[test]
    fn offline_must_exceed_suspect() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.availability.offline_after = config.availability.suspect_after;

        assert!(config.validate().is_err());
    }

    #[test]
    fn zero_recovery_confirmations_are_rejected() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.availability.recovery_confirmations = 0;

        assert!(config.validate().is_err());
    }

    #[test]
    fn excessive_recovery_confirmations_are_rejected() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.availability.recovery_confirmations = MAX_RECOVERY_CONFIRMATIONS + 1;

        assert!(config.validate().is_err());
    }

    #[test]
    fn excessive_live_interval_is_rejected() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.intervals.live_sampling =
            IntervalMs::new(crate::live::MAX_LIVE_INTERVAL_MS + 1).unwrap();

        assert!(config.validate().is_err());
    }

    #[test]
    fn reminders_can_be_disabled() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.notifications.reminder_interval = None;

        assert!(config.validate().is_ok());
    }

    #[test]
    fn notifications_can_be_disabled() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.notifications.enabled = false;

        assert!(config.validate().is_ok());
    }

    #[test]
    fn telemetry_and_heartbeat_are_independent() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.intervals.telemetry_transmission = IntervalMs::new(123_456).unwrap();

        assert!(config.validate().is_ok());
        assert_eq!(config.intervals.heartbeat.value(), 30_000);
    }

    #[test]
    fn configuration_roundtrip() {
        let original = BuiltinProfile::Standard.configuration();

        let json = serde_json::to_string(&original).unwrap();

        let decoded: MonitoringConfiguration = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }

    #[test]
    fn unknown_configuration_fields_are_rejected() {
        let config = BuiltinProfile::Standard.configuration();

        let mut json = serde_json::to_value(config).unwrap();

        json["unexpected"] = serde_json::json!(true);

        assert!(serde_json::from_value::<MonitoringConfiguration>(json).is_err());
    }
}
