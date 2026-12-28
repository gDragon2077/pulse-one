use crate::{ConfigurationError, MonitoringPolicy, Timestamp};
use serde::{Deserialize, Serialize};

pub const MAX_SCHEDULE_WINDOWS: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonitoringWindow {
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

impl MonitoringWindow {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.ends_at <= self.starts_at {
            return Err(ConfigurationError::InvalidRelationship(
                "monitoring window must have positive duration",
            ));
        }

        Ok(())
    }

    pub fn contains(&self, timestamp: Timestamp) -> bool {
        timestamp >= self.starts_at && timestamp < self.ends_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonitoringPolicyConfiguration {
    pub policy: MonitoringPolicy,
    pub windows: Vec<MonitoringWindow>,
}

impl Default for MonitoringPolicyConfiguration {
    fn default() -> Self {
        Self {
            policy: MonitoringPolicy::AlwaysOn,
            windows: Vec::new(),
        }
    }
}

impl MonitoringPolicyConfiguration {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.windows.len() > MAX_SCHEDULE_WINDOWS {
            return Err(ConfigurationError::InvalidField(
                "monitoring schedule window count",
            ));
        }

        match self.policy {
            MonitoringPolicy::AlwaysOn | MonitoringPolicy::OnDemand => {
                if !self.windows.is_empty() {
                    return Err(ConfigurationError::InvalidField(
                        "unexpected monitoring schedule",
                    ));
                }
            }

            MonitoringPolicy::Scheduled => {
                if self.windows.is_empty() {
                    return Err(ConfigurationError::InvalidField(
                        "empty monitoring schedule",
                    ));
                }
            }
        }

        for window in &self.windows {
            window.validate()?;
        }

        let mut windows: Vec<_> = self.windows.iter().collect();
        windows.sort_unstable_by_key(|window| window.starts_at);

        for pair in windows.windows(2) {
            if pair[0].ends_at > pair[1].starts_at {
                return Err(ConfigurationError::InvalidRelationship(
                    "overlapping monitoring windows",
                ));
            }
        }

        Ok(())
    }

    /// Determines whether monitoring is currently expected.
    /// Does not disable authentication or control connectivity.
    pub fn monitoring_expected(
        &self,
        now: Timestamp,
        on_demand_active: bool,
    ) -> Result<bool, ConfigurationError> {
        self.validate()?;

        Ok(match self.policy {
            MonitoringPolicy::AlwaysOn => true,
            MonitoringPolicy::OnDemand => on_demand_active,
            MonitoringPolicy::Scheduled => self.windows.iter().any(|window| window.contains(now)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timestamp(value: i64) -> Timestamp {
        Timestamp::from_unix_seconds(value).unwrap()
    }

    fn window(start: i64, end: i64) -> MonitoringWindow {
        MonitoringWindow {
            starts_at: timestamp(start),
            ends_at: timestamp(end),
        }
    }

    fn scheduled(windows: Vec<MonitoringWindow>) -> MonitoringPolicyConfiguration {
        MonitoringPolicyConfiguration {
            policy: MonitoringPolicy::Scheduled,
            windows,
        }
    }

    #[test]
    fn always_on_is_default() {
        let config = MonitoringPolicyConfiguration::default();

        assert_eq!(config.policy, MonitoringPolicy::AlwaysOn);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn always_on_expects_monitoring() {
        assert!(
            MonitoringPolicyConfiguration::default()
                .monitoring_expected(timestamp(100), false)
                .unwrap()
        );
    }

    #[test]
    fn on_demand_respects_activation() {
        let config = MonitoringPolicyConfiguration {
            policy: MonitoringPolicy::OnDemand,
            windows: Vec::new(),
        };

        assert!(!config.monitoring_expected(timestamp(100), false).unwrap());

        assert!(config.monitoring_expected(timestamp(100), true).unwrap());
    }

    #[test]
    fn scheduled_requires_windows() {
        assert!(scheduled(Vec::new()).validate().is_err());
    }

    #[test]
    fn reversed_window_is_rejected() {
        assert!(window(200, 100).validate().is_err());
    }

    #[test]
    fn empty_window_is_rejected() {
        assert!(window(100, 100).validate().is_err());
    }

    #[test]
    fn overlapping_windows_are_rejected() {
        assert!(
            scheduled(vec![window(100, 200), window(150, 300)])
                .validate()
                .is_err()
        );
    }

    #[test]
    fn adjacent_windows_are_accepted() {
        assert!(
            scheduled(vec![window(100, 200), window(200, 300)])
                .validate()
                .is_ok()
        );
    }

    #[test]
    fn unordered_windows_are_supported() {
        assert!(
            scheduled(vec![window(300, 400), window(100, 200)])
                .validate()
                .is_ok()
        );
    }

    #[test]
    fn window_start_is_inclusive() {
        assert!(
            scheduled(vec![window(100, 200)])
                .monitoring_expected(timestamp(100), false)
                .unwrap()
        );
    }

    #[test]
    fn window_end_is_exclusive() {
        assert!(
            !scheduled(vec![window(100, 200)])
                .monitoring_expected(timestamp(200), false)
                .unwrap()
        );
    }

    #[test]
    fn monitoring_outside_schedule_is_not_expected() {
        assert!(
            !scheduled(vec![window(100, 200)])
                .monitoring_expected(timestamp(50), false)
                .unwrap()
        );
    }

    #[test]
    fn unexpected_windows_are_rejected() {
        let config = MonitoringPolicyConfiguration {
            policy: MonitoringPolicy::AlwaysOn,
            windows: vec![window(100, 200)],
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn excessive_window_count_is_rejected() {
        assert!(
            scheduled(vec![window(100, 200); MAX_SCHEDULE_WINDOWS + 1])
                .validate()
                .is_err()
        );
    }

    #[test]
    fn monitoring_policy_roundtrip() {
        let original = scheduled(vec![window(100, 200)]);
        let json = serde_json::to_string(&original).unwrap();

        let decoded: MonitoringPolicyConfiguration = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }
}
