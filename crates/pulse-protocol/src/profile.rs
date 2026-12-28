use crate::configuration::{
    AvailabilityConfiguration, IntervalMs, MonitoringConfiguration, MonitoringIntervals,
    NotificationConfiguration,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinProfile {
    HighFrequency,
    Standard,
    LowTraffic,
}

impl BuiltinProfile {
    pub const ALL: [Self; 3] = [Self::HighFrequency, Self::Standard, Self::LowTraffic];

    pub fn configuration(self) -> MonitoringConfiguration {
        let (heartbeat, telemetry, live, suspect, offline) = match self {
            Self::HighFrequency => (5_000, 5_000, 1_000, 10_000, 15_000),

            Self::Standard => (30_000, 30_000, 2_000, 60_000, 90_000),

            Self::LowTraffic => (120_000, 300_000, 5_000, 240_000, 360_000),
        };

        MonitoringConfiguration {
            intervals: MonitoringIntervals {
                heartbeat: preset_interval(heartbeat),
                telemetry_transmission: preset_interval(telemetry),
                live_sampling: preset_interval(live),
            },

            availability: AvailabilityConfiguration {
                suspect_after: preset_interval(suspect),
                offline_after: preset_interval(offline),
                recovery_confirmations: 2,
            },

            notifications: NotificationConfiguration {
                enabled: true,
                notify_on_incident: true,
                notify_on_recovery: true,
                reminder_interval: Some(preset_interval(3_600_000)),
            },
        }
    }
}

fn preset_interval(value: u64) -> IntervalMs {
    IntervalMs::new(value).expect("builtin profile interval must be valid")
}

impl Default for MonitoringConfiguration {
    fn default() -> Self {
        BuiltinProfile::Standard.configuration()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_profiles_are_valid() {
        for profile in BuiltinProfile::ALL {
            assert!(profile.configuration().validate().is_ok());
        }
    }

    #[test]
    fn standard_is_the_default() {
        assert_eq!(
            MonitoringConfiguration::default(),
            BuiltinProfile::Standard.configuration()
        );
    }

    #[test]
    fn high_frequency_values_are_correct() {
        let config = BuiltinProfile::HighFrequency.configuration();

        assert_eq!(config.intervals.heartbeat.value(), 5_000);
        assert_eq!(config.intervals.live_sampling.value(), 1_000);
        assert_eq!(config.availability.offline_after.value(), 15_000);
    }

    #[test]
    fn standard_values_are_correct() {
        let config = BuiltinProfile::Standard.configuration();

        assert_eq!(config.intervals.heartbeat.value(), 30_000);
        assert_eq!(config.intervals.live_sampling.value(), 2_000);
        assert_eq!(config.availability.offline_after.value(), 90_000);
    }

    #[test]
    fn low_traffic_values_are_correct() {
        let config = BuiltinProfile::LowTraffic.configuration();

        assert_eq!(config.intervals.heartbeat.value(), 120_000);

        assert_eq!(config.intervals.telemetry_transmission.value(), 300_000);

        assert_eq!(config.availability.offline_after.value(), 360_000);
    }

    #[test]
    fn builtin_configuration_can_be_customized() {
        let mut config = BuiltinProfile::Standard.configuration();

        config.intervals.heartbeat = IntervalMs::new(12_345).unwrap();

        assert!(config.validate().is_ok());

        assert_eq!(config.intervals.heartbeat.value(), 12_345);
    }

    #[test]
    fn profile_roundtrip() {
        for profile in BuiltinProfile::ALL {
            let json = serde_json::to_string(&profile).unwrap();

            let decoded: BuiltinProfile = serde_json::from_str(&json).unwrap();

            assert_eq!(profile, decoded);
        }
    }

    #[test]
    fn unknown_profile_is_rejected() {
        assert!(serde_json::from_str::<BuiltinProfile>("\"unknown\"").is_err());
    }
}
