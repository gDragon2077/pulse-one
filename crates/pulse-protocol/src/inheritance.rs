use crate::configuration::{ConfigurationError, IntervalMs, MonitoringConfiguration};
use serde::{Deserialize, Serialize};

/// Explicit reminder override.
/// Inherit preserves the preceding configuration layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(
    tag = "mode",
    content = "interval",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ReminderOverride {
    #[default]
    Inherit,
    Disabled,
    Enabled(IntervalMs),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IntervalOverrides {
    pub heartbeat: Option<IntervalMs>,
    pub telemetry_transmission: Option<IntervalMs>,
    pub live_sampling: Option<IntervalMs>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AvailabilityOverrides {
    pub suspect_after: Option<IntervalMs>,
    pub offline_after: Option<IntervalMs>,
    pub recovery_confirmations: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NotificationOverrides {
    pub enabled: Option<bool>,
    pub notify_on_incident: Option<bool>,
    pub notify_on_recovery: Option<bool>,
    pub reminder_interval: ReminderOverride,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ConfigurationOverrides {
    pub intervals: IntervalOverrides,
    pub availability: AvailabilityOverrides,
    pub notifications: NotificationOverrides,
}

fn replace_if_present<T: Copy>(target: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *target = value;
    }
}

impl ConfigurationOverrides {
    /// Apply a partial configuration without validating
    /// intermediate relationships.
    fn apply_to(&self, config: &mut MonitoringConfiguration) {
        replace_if_present(&mut config.intervals.heartbeat, self.intervals.heartbeat);

        replace_if_present(
            &mut config.intervals.telemetry_transmission,
            self.intervals.telemetry_transmission,
        );

        replace_if_present(
            &mut config.intervals.live_sampling,
            self.intervals.live_sampling,
        );

        replace_if_present(
            &mut config.availability.suspect_after,
            self.availability.suspect_after,
        );

        replace_if_present(
            &mut config.availability.offline_after,
            self.availability.offline_after,
        );

        replace_if_present(
            &mut config.availability.recovery_confirmations,
            self.availability.recovery_confirmations,
        );

        replace_if_present(
            &mut config.notifications.enabled,
            self.notifications.enabled,
        );

        replace_if_present(
            &mut config.notifications.notify_on_incident,
            self.notifications.notify_on_incident,
        );

        replace_if_present(
            &mut config.notifications.notify_on_recovery,
            self.notifications.notify_on_recovery,
        );

        match self.notifications.reminder_interval {
            ReminderOverride::Inherit => {}

            ReminderOverride::Disabled => {
                config.notifications.reminder_interval = None;
            }

            ReminderOverride::Enabled(interval) => {
                config.notifications.reminder_interval = Some(interval);
            }
        }
    }

    /// Convert a complete configuration into explicit overrides.
    pub fn from_configuration(config: &MonitoringConfiguration) -> Self {
        Self {
            intervals: IntervalOverrides {
                heartbeat: Some(config.intervals.heartbeat),

                telemetry_transmission: Some(config.intervals.telemetry_transmission),

                live_sampling: Some(config.intervals.live_sampling),
            },

            availability: AvailabilityOverrides {
                suspect_after: Some(config.availability.suspect_after),

                offline_after: Some(config.availability.offline_after),

                recovery_confirmations: Some(config.availability.recovery_confirmations),
            },

            notifications: NotificationOverrides {
                enabled: Some(config.notifications.enabled),

                notify_on_incident: Some(config.notifications.notify_on_incident),

                notify_on_recovery: Some(config.notifications.notify_on_recovery),

                reminder_interval: match config.notifications.reminder_interval {
                    Some(interval) => ReminderOverride::Enabled(interval),

                    None => ReminderOverride::Disabled,
                },
            },
        }
    }
}

/// Resolve configuration precedence without mutating inputs.
///
/// Global defaults < profile overrides < node overrides.
pub fn resolve_configuration(
    global: &MonitoringConfiguration,
    profile: &ConfigurationOverrides,
    node: &ConfigurationOverrides,
) -> Result<MonitoringConfiguration, ConfigurationError> {
    global.validate()?;

    let mut effective = global.clone();

    profile.apply_to(&mut effective);
    node.apply_to(&mut effective);

    effective.validate()?;

    Ok(effective)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::BuiltinProfile;

    fn interval(ms: u64) -> IntervalMs {
        IntervalMs::new(ms).unwrap()
    }

    #[test]
    fn empty_overrides_preserve_global_defaults() {
        let global = MonitoringConfiguration::default();

        let effective = resolve_configuration(
            &global,
            &ConfigurationOverrides::default(),
            &ConfigurationOverrides::default(),
        )
        .unwrap();

        assert_eq!(effective, global);
    }

    #[test]
    fn profile_overrides_global_defaults() {
        let global = MonitoringConfiguration::default();

        let profile = ConfigurationOverrides {
            intervals: IntervalOverrides {
                heartbeat: Some(interval(10_000)),
                ..Default::default()
            },
            ..Default::default()
        };

        let effective =
            resolve_configuration(&global, &profile, &ConfigurationOverrides::default()).unwrap();

        assert_eq!(effective.intervals.heartbeat.value(), 10_000);
    }

    #[test]
    fn node_overrides_profile() {
        let global = MonitoringConfiguration::default();

        let mut profile = ConfigurationOverrides::default();
        profile.intervals.heartbeat = Some(interval(10_000));

        let mut node = ConfigurationOverrides::default();
        node.intervals.heartbeat = Some(interval(20_000));

        let effective = resolve_configuration(&global, &profile, &node).unwrap();

        assert_eq!(effective.intervals.heartbeat.value(), 20_000);
    }

    #[test]
    fn unrelated_fields_are_preserved() {
        let global = MonitoringConfiguration::default();

        let mut node = ConfigurationOverrides::default();

        node.intervals.telemetry_transmission = Some(interval(123_456));

        let effective =
            resolve_configuration(&global, &ConfigurationOverrides::default(), &node).unwrap();

        assert_eq!(effective.intervals.heartbeat, global.intervals.heartbeat);

        assert_eq!(effective.availability, global.availability);

        assert_eq!(effective.notifications, global.notifications);
    }

    #[test]
    fn builtin_profiles_can_be_applied_as_overrides() {
        let global = MonitoringConfiguration::default();

        for builtin in BuiltinProfile::ALL {
            let expected = builtin.configuration();

            let profile = ConfigurationOverrides::from_configuration(&expected);

            let effective =
                resolve_configuration(&global, &profile, &ConfigurationOverrides::default())
                    .unwrap();

            assert_eq!(effective, expected);
        }
    }

    #[test]
    fn invalid_effective_configuration_is_rejected() {
        let global = MonitoringConfiguration::default();

        let mut node = ConfigurationOverrides::default();

        node.intervals.heartbeat = Some(interval(120_000));

        assert!(
            resolve_configuration(&global, &ConfigurationOverrides::default(), &node,).is_err()
        );
    }

    #[test]
    fn invalid_global_configuration_is_rejected() {
        let mut global = MonitoringConfiguration::default();

        global.availability.recovery_confirmations = 0;

        assert!(
            resolve_configuration(
                &global,
                &ConfigurationOverrides::default(),
                &ConfigurationOverrides::default(),
            )
            .is_err()
        );
    }

    #[test]
    fn final_layer_can_repair_intermediate_relationship() {
        let global = MonitoringConfiguration::default();

        let mut profile = ConfigurationOverrides::default();
        profile.intervals.heartbeat = Some(interval(120_000));

        let mut node = ConfigurationOverrides::default();

        node.availability.suspect_after = Some(interval(240_000));

        node.availability.offline_after = Some(interval(360_000));

        assert!(resolve_configuration(&global, &profile, &node).is_ok());
    }

    #[test]
    fn resolution_does_not_mutate_global_configuration() {
        let global = MonitoringConfiguration::default();
        let original = global.clone();

        let mut node = ConfigurationOverrides::default();
        node.intervals.heartbeat = Some(interval(10_000));

        resolve_configuration(&global, &ConfigurationOverrides::default(), &node).unwrap();

        assert_eq!(global, original);
    }

    #[test]
    fn explicit_false_disables_notifications() {
        let global = MonitoringConfiguration::default();

        let mut node = ConfigurationOverrides::default();
        node.notifications.enabled = Some(false);

        let effective =
            resolve_configuration(&global, &ConfigurationOverrides::default(), &node).unwrap();

        assert!(!effective.notifications.enabled);
    }

    #[test]
    fn node_can_reenable_notifications() {
        let global = MonitoringConfiguration::default();

        let mut profile = ConfigurationOverrides::default();
        profile.notifications.enabled = Some(false);

        let mut node = ConfigurationOverrides::default();
        node.notifications.enabled = Some(true);

        let effective = resolve_configuration(&global, &profile, &node).unwrap();

        assert!(effective.notifications.enabled);
    }

    #[test]
    fn reminders_can_be_explicitly_disabled() {
        let global = MonitoringConfiguration::default();

        let mut node = ConfigurationOverrides::default();

        node.notifications.reminder_interval = ReminderOverride::Disabled;

        let effective =
            resolve_configuration(&global, &ConfigurationOverrides::default(), &node).unwrap();

        assert_eq!(effective.notifications.reminder_interval, None);
    }

    #[test]
    fn reminders_can_be_reenabled_by_node() {
        let global = MonitoringConfiguration::default();

        let mut profile = ConfigurationOverrides::default();

        profile.notifications.reminder_interval = ReminderOverride::Disabled;

        let mut node = ConfigurationOverrides::default();

        node.notifications.reminder_interval = ReminderOverride::Enabled(interval(60_000));

        let effective = resolve_configuration(&global, &profile, &node).unwrap();

        assert_eq!(
            effective.notifications.reminder_interval,
            Some(interval(60_000))
        );
    }

    #[test]
    fn inherited_reminder_preserves_profile_value() {
        let global = MonitoringConfiguration::default();

        let mut profile = ConfigurationOverrides::default();

        profile.notifications.reminder_interval = ReminderOverride::Disabled;

        let effective =
            resolve_configuration(&global, &profile, &ConfigurationOverrides::default()).unwrap();

        assert_eq!(effective.notifications.reminder_interval, None);
    }

    #[test]
    fn empty_json_means_inherit_all() {
        let decoded: ConfigurationOverrides = serde_json::from_str("{}").unwrap();

        assert_eq!(decoded, ConfigurationOverrides::default());
    }

    #[test]
    fn partial_json_configuration_is_supported() {
        let decoded: ConfigurationOverrides =
            serde_json::from_str(r#"{"intervals":{"heartbeat":5000}}"#).unwrap();

        assert_eq!(decoded.intervals.heartbeat, Some(interval(5000)));

        assert_eq!(decoded.intervals.telemetry_transmission, None);
    }

    #[test]
    fn unknown_override_fields_are_rejected() {
        assert!(serde_json::from_str::<ConfigurationOverrides>(r#"{"unknown":true}"#).is_err());
    }

    #[test]
    fn unknown_nested_fields_are_rejected() {
        assert!(
            serde_json::from_str::<ConfigurationOverrides>(r#"{"intervals":{"unknown":1000}}"#)
                .is_err()
        );
    }

    #[test]
    fn invalid_wire_interval_is_rejected() {
        assert!(
            serde_json::from_str::<ConfigurationOverrides>(r#"{"intervals":{"heartbeat":0}}"#)
                .is_err()
        );
    }

    #[test]
    fn overrides_roundtrip() {
        let mut original = ConfigurationOverrides::default();

        original.intervals.heartbeat = Some(interval(5000));
        original.notifications.enabled = Some(false);

        original.notifications.reminder_interval = ReminderOverride::Disabled;

        let json = serde_json::to_string(&original).unwrap();

        let decoded: ConfigurationOverrides = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn reminder_modes_roundtrip() {
        for original in [
            ReminderOverride::Inherit,
            ReminderOverride::Disabled,
            ReminderOverride::Enabled(interval(5000)),
        ] {
            let json = serde_json::to_string(&original).unwrap();

            let decoded: ReminderOverride = serde_json::from_str(&json).unwrap();

            assert_eq!(original, decoded);
        }
    }

    #[test]
    fn invalid_recovery_override_is_rejected() {
        let global = MonitoringConfiguration::default();

        let mut node = ConfigurationOverrides::default();

        node.availability.recovery_confirmations = Some(0);

        assert!(
            resolve_configuration(&global, &ConfigurationOverrides::default(), &node,).is_err()
        );
    }
}
