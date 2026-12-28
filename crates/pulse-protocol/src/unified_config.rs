use crate::{
    ALL_COLLECTORS, BuiltinProfile, CollectorKind, CollectorOverrides, ConfigurationError,
    ConfigurationOverrides, EffectiveNodeConfiguration, LiveResourceLimits,
    MonitoringPolicyConfiguration, RetentionPolicy, builtin_collector_configurations,
    resolve_node_configuration,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndpointConfiguration {
    pub effective: EffectiveNodeConfiguration,
    pub monitoring_policy: MonitoringPolicyConfiguration,
    pub live_limits: LiveResourceLimits,
}

impl EndpointConfiguration {
    pub fn from_profile(profile: BuiltinProfile) -> Self {
        Self {
            effective: EffectiveNodeConfiguration {
                monitoring: profile.configuration(),
                collectors: builtin_collector_configurations(profile),
            },
            monitoring_policy: MonitoringPolicyConfiguration::default(),
            live_limits: LiveResourceLimits::default(),
        }
    }

    pub fn validate(&self) -> Result<(), ConfigurationError> {
        self.effective.validate()?;
        self.monitoring_policy.validate()?;
        self.live_limits.validate()?;

        if self.live_limits.enabled
            && self.effective.monitoring.intervals.live_sampling
                < self.live_limits.minimum_sampling_interval
        {
            return Err(ConfigurationError::InvalidRelationship(
                "default live interval below permitted minimum",
            ));
        }

        Ok(())
    }

    pub fn warnings(
        &self,
        thresholds: &ResourceWarningThresholds,
    ) -> Result<Vec<ConfigurationWarning>, ConfigurationError> {
        self.validate()?;
        thresholds.validate()?;

        let mut warnings = Vec::new();

        let monitoring = &self.effective.monitoring;

        if monitoring.intervals.heartbeat.value() < thresholds.fast_heartbeat_ms {
            warnings.push(ConfigurationWarning::FastHeartbeat);
        }

        if monitoring.availability.suspect_after.value()
            < monitoring.intervals.heartbeat.value().saturating_mul(2)
        {
            warnings.push(ConfigurationWarning::NarrowSuspectMargin);
        }

        if self.effective.collectors.enabled_count() == 0 {
            warnings.push(ConfigurationWarning::AllCollectorsDisabled);
        }

        for kind in ALL_COLLECTORS {
            let config = self
                .effective
                .collectors
                .get(kind)
                .ok_or(ConfigurationError::InvalidField("missing collector"))?;

            if !config.enabled {
                continue;
            }

            if config.collection_interval.value() < thresholds.fast_collection_ms {
                warnings.push(ConfigurationWarning::FastCollection { collector: kind });
            }

            if config.transmission_interval < config.collection_interval {
                warnings
                    .push(ConfigurationWarning::TransmissionBeforeCollection { collector: kind });
            }

            let timeout = config.timeout.value();
            let interval = config.collection_interval.value();

            if timeout.saturating_mul(100)
                >= interval.saturating_mul(u64::from(thresholds.timeout_ratio_percent))
            {
                warnings.push(ConfigurationWarning::HighTimeoutRatio { collector: kind });
            }
        }

        if self.live_limits.enabled
            && self.live_limits.max_subscriptions_per_node > thresholds.high_subscription_count
        {
            warnings.push(ConfigurationWarning::HighLiveConcurrency);
        }

        Ok(warnings)
    }
}

impl Default for EndpointConfiguration {
    fn default() -> Self {
        Self::from_profile(BuiltinProfile::Standard)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EndpointConfigurationOverrides {
    pub monitoring: ConfigurationOverrides,
    pub collectors: CollectorOverrides,

    /// Replace the complete monitoring policy when specified.
    pub monitoring_policy: Option<MonitoringPolicyConfiguration>,

    /// Replace the complete live resource policy when specified.
    pub live_limits: Option<LiveResourceLimits>,
}

pub fn resolve_endpoint_configuration(
    global: &EndpointConfiguration,
    profile: &EndpointConfigurationOverrides,
    node: &EndpointConfigurationOverrides,
) -> Result<EndpointConfiguration, ConfigurationError> {
    global.validate()?;

    let effective = resolve_node_configuration(
        &global.effective,
        &profile.monitoring,
        &profile.collectors,
        &node.monitoring,
        &node.collectors,
    )?;

    let monitoring_policy = node
        .monitoring_policy
        .clone()
        .or_else(|| profile.monitoring_policy.clone())
        .unwrap_or_else(|| global.monitoring_policy.clone());

    let live_limits = node
        .live_limits
        .clone()
        .or_else(|| profile.live_limits.clone())
        .unwrap_or_else(|| global.live_limits.clone());

    let result = EndpointConfiguration {
        effective,
        monitoring_policy,
        live_limits,
    };

    result.validate()?;

    Ok(result)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceWarningThresholds {
    pub fast_heartbeat_ms: u64,
    pub fast_collection_ms: u64,
    pub timeout_ratio_percent: u8,
    pub high_subscription_count: u32,
}

impl ResourceWarningThresholds {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        crate::IntervalMs::new(self.fast_heartbeat_ms)?;
        crate::IntervalMs::new(self.fast_collection_ms)?;

        if !(1..=100).contains(&self.timeout_ratio_percent) {
            return Err(ConfigurationError::InvalidField("timeout warning ratio"));
        }

        if !(1..=crate::live_config::HARD_MAX_SUBSCRIPTIONS).contains(&self.high_subscription_count)
        {
            return Err(ConfigurationError::InvalidField(
                "subscription warning threshold",
            ));
        }

        Ok(())
    }
}

impl Default for ResourceWarningThresholds {
    fn default() -> Self {
        Self {
            fast_heartbeat_ms: 5_000,
            fast_collection_ms: 1_000,
            timeout_ratio_percent: 80,
            high_subscription_count: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ConfigurationWarning {
    FastHeartbeat,
    NarrowSuspectMargin,
    AllCollectorsDisabled,
    FastCollection { collector: CollectorKind },
    TransmissionBeforeCollection { collector: CollectorKind },
    HighTimeoutRatio { collector: CollectorKind },
    HighLiveConcurrency,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfiguration {
    pub retention: RetentionPolicy,
    pub resource_warning_thresholds: ResourceWarningThresholds,
    pub endpoint_defaults: EndpointConfiguration,
}

impl ServerConfiguration {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        self.retention.validate()?;
        self.resource_warning_thresholds.validate()?;
        self.endpoint_defaults.validate()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CollectorOverride, IntervalMs, MonitoringPolicy};

    fn interval(ms: u64) -> IntervalMs {
        IntervalMs::new(ms).unwrap()
    }

    fn warnings(config: &EndpointConfiguration) -> Vec<ConfigurationWarning> {
        config
            .warnings(&ResourceWarningThresholds::default())
            .unwrap()
    }

    #[test]
    fn all_builtin_endpoint_profiles_are_valid() {
        for profile in BuiltinProfile::ALL {
            assert!(
                EndpointConfiguration::from_profile(profile)
                    .validate()
                    .is_ok()
            );
        }
    }

    #[test]
    fn default_server_configuration_is_valid() {
        assert!(ServerConfiguration::default().validate().is_ok());
    }

    #[test]
    fn default_standard_has_no_resource_warnings() {
        assert!(warnings(&EndpointConfiguration::default()).is_empty());
    }

    #[test]
    fn live_interval_below_policy_minimum_is_rejected() {
        let mut config = EndpointConfiguration::default();

        config.live_limits.minimum_sampling_interval = interval(3000);

        assert!(config.validate().is_err());
    }

    #[test]
    fn disabled_live_does_not_require_sampling_relationship() {
        let mut config = EndpointConfiguration::default();

        config.live_limits.enabled = false;
        config.live_limits.minimum_sampling_interval = interval(3000);

        assert!(config.validate().is_ok());
    }

    #[test]
    fn empty_overrides_preserve_endpoint_defaults() {
        let global = EndpointConfiguration::default();

        let result = resolve_endpoint_configuration(
            &global,
            &EndpointConfigurationOverrides::default(),
            &EndpointConfigurationOverrides::default(),
        )
        .unwrap();

        assert_eq!(global, result);
    }

    #[test]
    fn node_monitoring_policy_overrides_profile() {
        let profile = EndpointConfigurationOverrides {
            monitoring_policy: Some(MonitoringPolicyConfiguration {
                policy: MonitoringPolicy::OnDemand,
                windows: Vec::new(),
            }),
            ..Default::default()
        };

        let node = EndpointConfigurationOverrides {
            monitoring_policy: Some(MonitoringPolicyConfiguration::default()),
            ..Default::default()
        };

        let result =
            resolve_endpoint_configuration(&EndpointConfiguration::default(), &profile, &node)
                .unwrap();

        assert_eq!(result.monitoring_policy.policy, MonitoringPolicy::AlwaysOn);
    }

    #[test]
    fn profile_monitoring_policy_is_inherited() {
        let profile = EndpointConfigurationOverrides {
            monitoring_policy: Some(MonitoringPolicyConfiguration {
                policy: MonitoringPolicy::OnDemand,
                windows: Vec::new(),
            }),
            ..Default::default()
        };

        let result = resolve_endpoint_configuration(
            &EndpointConfiguration::default(),
            &profile,
            &EndpointConfigurationOverrides::default(),
        )
        .unwrap();

        assert_eq!(result.monitoring_policy.policy, MonitoringPolicy::OnDemand);
    }

    #[test]
    fn node_live_policy_overrides_profile() {
        let profile = EndpointConfigurationOverrides {
            live_limits: Some(LiveResourceLimits {
                enabled: false,
                ..Default::default()
            }),
            ..Default::default()
        };

        let node = EndpointConfigurationOverrides {
            live_limits: Some(LiveResourceLimits::default()),
            ..Default::default()
        };

        let result =
            resolve_endpoint_configuration(&EndpointConfiguration::default(), &profile, &node)
                .unwrap();

        assert!(result.live_limits.enabled);
    }

    #[test]
    fn cross_layer_live_conflict_is_rejected() {
        let mut node = EndpointConfigurationOverrides::default();

        node.monitoring.intervals.live_sampling = Some(interval(100));

        assert!(
            resolve_endpoint_configuration(
                &EndpointConfiguration::default(),
                &EndpointConfigurationOverrides::default(),
                &node,
            )
            .is_err()
        );
    }

    #[test]
    fn collector_overrides_remain_supported() {
        let mut node = EndpointConfigurationOverrides::default();

        node.collectors.insert(
            CollectorKind::Gpu,
            CollectorOverride {
                enabled: Some(false),
                ..Default::default()
            },
        );

        let result = resolve_endpoint_configuration(
            &EndpointConfiguration::default(),
            &EndpointConfigurationOverrides::default(),
            &node,
        )
        .unwrap();

        assert_eq!(result.effective.collectors.enabled_count(), 9);
    }

    #[test]
    fn fast_heartbeat_generates_warning() {
        let mut config = EndpointConfiguration::default();

        config.effective.monitoring.intervals.heartbeat = interval(1000);

        assert!(warnings(&config).contains(&ConfigurationWarning::FastHeartbeat));
    }

    #[test]
    fn narrow_suspect_margin_generates_warning() {
        let mut config = EndpointConfiguration::default();

        config.effective.monitoring.availability.suspect_after = interval(35_000);

        assert!(warnings(&config).contains(&ConfigurationWarning::NarrowSuspectMargin));
    }

    #[test]
    fn all_collectors_disabled_generates_warning() {
        let mut config = EndpointConfiguration::default();

        for collector in config.effective.collectors.collectors.values_mut() {
            collector.enabled = false;
        }

        assert!(warnings(&config).contains(&ConfigurationWarning::AllCollectorsDisabled));
    }

    #[test]
    fn fast_collection_generates_warning() {
        let mut config = EndpointConfiguration::default();

        let cpu = config
            .effective
            .collectors
            .collectors
            .get_mut(&CollectorKind::Cpu)
            .unwrap();

        cpu.collection_interval = interval(500);
        cpu.timeout = interval(100);

        assert!(
            warnings(&config).contains(&ConfigurationWarning::FastCollection {
                collector: CollectorKind::Cpu,
            })
        );
    }

    #[test]
    fn fast_transmission_generates_warning() {
        let mut config = EndpointConfiguration::default();

        config
            .effective
            .collectors
            .collectors
            .get_mut(&CollectorKind::Cpu)
            .unwrap()
            .transmission_interval = interval(1000);

        assert!(
            warnings(&config).contains(&ConfigurationWarning::TransmissionBeforeCollection {
                collector: CollectorKind::Cpu,
            })
        );
    }

    #[test]
    fn high_timeout_ratio_generates_warning() {
        let mut config = EndpointConfiguration::default();

        config
            .effective
            .collectors
            .collectors
            .get_mut(&CollectorKind::Cpu)
            .unwrap()
            .timeout = interval(4500);

        assert!(
            warnings(&config).contains(&ConfigurationWarning::HighTimeoutRatio {
                collector: CollectorKind::Cpu,
            })
        );
    }

    #[test]
    fn high_live_concurrency_generates_warning() {
        let mut config = EndpointConfiguration::default();

        config.live_limits.max_subscriptions_per_node = 16;

        assert!(warnings(&config).contains(&ConfigurationWarning::HighLiveConcurrency));
    }

    #[test]
    fn disabled_collector_does_not_generate_load_warnings() {
        let mut config = EndpointConfiguration::default();

        let cpu = config
            .effective
            .collectors
            .collectors
            .get_mut(&CollectorKind::Cpu)
            .unwrap();

        cpu.enabled = false;
        cpu.collection_interval = interval(500);
        cpu.timeout = interval(500);

        assert!(warnings(&config).is_empty());
    }

    #[test]
    fn warning_thresholds_are_configurable() {
        let config = EndpointConfiguration::default();

        let thresholds = ResourceWarningThresholds {
            fast_heartbeat_ms: 60_000,
            ..Default::default()
        };

        assert!(
            config
                .warnings(&thresholds)
                .unwrap()
                .contains(&ConfigurationWarning::FastHeartbeat)
        );
    }

    #[test]
    fn invalid_warning_thresholds_are_rejected() {
        let thresholds = ResourceWarningThresholds {
            timeout_ratio_percent: 101,
            ..Default::default()
        };

        assert!(thresholds.validate().is_err());
    }

    #[test]
    fn endpoint_configuration_roundtrip() {
        let original = EndpointConfiguration::default();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: EndpointConfiguration = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }

    #[test]
    fn server_configuration_roundtrip() {
        let original = ServerConfiguration::default();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: ServerConfiguration = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }

    #[test]
    fn endpoint_does_not_receive_retention_policy() {
        let config = EndpointConfiguration::default();
        let json = serde_json::to_value(config).unwrap();

        assert!(json.get("retention").is_none());
    }

    #[test]
    fn unknown_endpoint_override_is_rejected() {
        assert!(
            serde_json::from_str::<EndpointConfigurationOverrides>(r#"{"unexpected":true}"#)
                .is_err()
        );
    }

    #[test]
    fn empty_endpoint_override_is_supported() {
        let decoded: EndpointConfigurationOverrides = serde_json::from_str("{}").unwrap();

        assert_eq!(decoded, EndpointConfigurationOverrides::default());
    }
}
