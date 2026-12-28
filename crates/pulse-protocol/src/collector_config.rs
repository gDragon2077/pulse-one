use crate::{
    BuiltinProfile, CollectorKind, ConfigurationError, ConfigurationOverrides, IntervalMs,
    MonitoringConfiguration, resolve_configuration,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const ALL_COLLECTORS: [CollectorKind; 10] = [
    CollectorKind::Cpu,
    CollectorKind::Memory,
    CollectorKind::Gpu,
    CollectorKind::Storage,
    CollectorKind::Network,
    CollectorKind::Sensors,
    CollectorKind::Battery,
    CollectorKind::Inventory,
    CollectorKind::Processes,
    CollectorKind::Services,
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectorConfiguration {
    pub enabled: bool,
    pub collection_interval: IntervalMs,
    pub transmission_interval: IntervalMs,
    pub timeout: IntervalMs,
}

impl CollectorConfiguration {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.timeout > self.collection_interval {
            return Err(ConfigurationError::InvalidRelationship(
                "collector timeout must not exceed collection interval",
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CollectorOverride {
    pub enabled: Option<bool>,
    pub collection_interval: Option<IntervalMs>,
    pub transmission_interval: Option<IntervalMs>,
    pub timeout: Option<IntervalMs>,
}

impl CollectorOverride {
    fn apply_to(&self, config: &mut CollectorConfiguration) {
        if let Some(value) = self.enabled {
            config.enabled = value;
        }

        if let Some(value) = self.collection_interval {
            config.collection_interval = value;
        }

        if let Some(value) = self.transmission_interval {
            config.transmission_interval = value;
        }

        if let Some(value) = self.timeout {
            config.timeout = value;
        }
    }
}

pub type CollectorOverrides = HashMap<CollectorKind, CollectorOverride>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectorConfigurations {
    pub collectors: HashMap<CollectorKind, CollectorConfiguration>,
}

impl CollectorConfigurations {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.collectors.len() != ALL_COLLECTORS.len() {
            return Err(ConfigurationError::InvalidField("collectors"));
        }

        for kind in ALL_COLLECTORS {
            self.collectors
                .get(&kind)
                .ok_or(ConfigurationError::InvalidField("missing collector"))?
                .validate()?;
        }

        Ok(())
    }

    pub fn get(&self, kind: CollectorKind) -> Option<&CollectorConfiguration> {
        self.collectors.get(&kind)
    }

    pub fn enabled_count(&self) -> usize {
        self.collectors
            .values()
            .filter(|config| config.enabled)
            .count()
    }
}

fn interval(value: u64) -> IntervalMs {
    IntervalMs::new(value).expect("builtin collector interval must be valid")
}

pub fn builtin_collector_configurations(profile: BuiltinProfile) -> CollectorConfigurations {
    let mut collectors = HashMap::new();

    let transmission = profile.configuration().intervals.telemetry_transmission;

    for kind in ALL_COLLECTORS {
        let collection_ms = match profile {
            BuiltinProfile::HighFrequency => match kind {
                CollectorKind::Cpu
                | CollectorKind::Memory
                | CollectorKind::Gpu
                | CollectorKind::Network => 1_000,

                CollectorKind::Storage
                | CollectorKind::Sensors
                | CollectorKind::Battery
                | CollectorKind::Processes => 5_000,

                CollectorKind::Services => 10_000,
                CollectorKind::Inventory => 300_000,
            },

            BuiltinProfile::Standard => match kind {
                CollectorKind::Cpu
                | CollectorKind::Memory
                | CollectorKind::Gpu
                | CollectorKind::Network => 5_000,

                CollectorKind::Storage
                | CollectorKind::Sensors
                | CollectorKind::Battery
                | CollectorKind::Processes => 15_000,

                CollectorKind::Services => 30_000,
                CollectorKind::Inventory => 900_000,
            },

            BuiltinProfile::LowTraffic => match kind {
                CollectorKind::Cpu
                | CollectorKind::Memory
                | CollectorKind::Gpu
                | CollectorKind::Network => 30_000,

                CollectorKind::Storage
                | CollectorKind::Sensors
                | CollectorKind::Battery
                | CollectorKind::Processes
                | CollectorKind::Services => 120_000,

                CollectorKind::Inventory => 3_600_000,
            },
        };

        let timeout_ms = (collection_ms / 2).clamp(100, 10_000);

        let transmission_interval = match kind {
            CollectorKind::Inventory | CollectorKind::Services | CollectorKind::Processes => {
                interval(collection_ms.max(transmission.value()))
            }

            _ => transmission,
        };

        collectors.insert(
            kind,
            CollectorConfiguration {
                enabled: true,
                collection_interval: interval(collection_ms),
                transmission_interval,
                timeout: interval(timeout_ms),
            },
        );
    }

    CollectorConfigurations { collectors }
}

pub fn resolve_collector_configurations(
    global: &CollectorConfigurations,
    profile: &CollectorOverrides,
    node: &CollectorOverrides,
) -> Result<CollectorConfigurations, ConfigurationError> {
    global.validate()?;

    let mut effective = global.clone();

    for layer in [profile, node] {
        for (kind, overrides) in layer {
            let config = effective
                .collectors
                .get_mut(kind)
                .ok_or(ConfigurationError::InvalidField("collector override"))?;

            overrides.apply_to(config);
        }
    }

    effective.validate()?;

    Ok(effective)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectiveNodeConfiguration {
    pub monitoring: MonitoringConfiguration,
    pub collectors: CollectorConfigurations,
}

impl EffectiveNodeConfiguration {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        self.monitoring.validate()?;
        self.collectors.validate()?;

        Ok(())
    }
}

pub fn resolve_node_configuration(
    global: &EffectiveNodeConfiguration,
    profile_monitoring: &ConfigurationOverrides,
    profile_collectors: &CollectorOverrides,
    node_monitoring: &ConfigurationOverrides,
    node_collectors: &CollectorOverrides,
) -> Result<EffectiveNodeConfiguration, ConfigurationError> {
    global.validate()?;

    let effective = EffectiveNodeConfiguration {
        monitoring: resolve_configuration(&global.monitoring, profile_monitoring, node_monitoring)?,

        collectors: resolve_collector_configurations(
            &global.collectors,
            profile_collectors,
            node_collectors,
        )?,
    };

    effective.validate()?;

    Ok(effective)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standard() -> CollectorConfigurations {
        builtin_collector_configurations(BuiltinProfile::Standard)
    }

    fn cpu(config: &CollectorConfigurations) -> &CollectorConfiguration {
        config.get(CollectorKind::Cpu).unwrap()
    }

    #[test]
    fn all_profiles_are_valid() {
        for profile in BuiltinProfile::ALL {
            assert!(builtin_collector_configurations(profile).validate().is_ok());
        }
    }

    #[test]
    fn all_collectors_are_present() {
        let config = standard();

        assert_eq!(config.collectors.len(), 10);

        for kind in ALL_COLLECTORS {
            assert!(config.get(kind).is_some());
        }
    }

    #[test]
    fn all_collectors_are_enabled_by_default() {
        assert_eq!(standard().enabled_count(), 10);
    }

    #[test]
    fn collection_and_transmission_are_independent() {
        let config = standard();

        assert_eq!(cpu(&config).collection_interval.value(), 5_000);

        assert_eq!(cpu(&config).transmission_interval.value(), 30_000);
    }

    #[test]
    fn missing_collector_is_rejected() {
        let mut config = standard();

        config.collectors.remove(&CollectorKind::Gpu);

        assert!(config.validate().is_err());
    }

    #[test]
    fn excessive_timeout_is_rejected() {
        let mut config = standard();

        config
            .collectors
            .get_mut(&CollectorKind::Cpu)
            .unwrap()
            .timeout = interval(10_000);

        assert!(config.validate().is_err());
    }

    #[test]
    fn timeout_equal_to_interval_is_accepted() {
        let mut config = standard();

        let cpu = config.collectors.get_mut(&CollectorKind::Cpu).unwrap();

        cpu.timeout = cpu.collection_interval;

        assert!(config.validate().is_ok());
    }

    #[test]
    fn empty_overrides_preserve_defaults() {
        let global = standard();

        let result = resolve_collector_configurations(
            &global,
            &CollectorOverrides::new(),
            &CollectorOverrides::new(),
        )
        .unwrap();

        assert_eq!(result, global);
    }

    #[test]
    fn collector_can_be_disabled() {
        let global = standard();

        let node = CollectorOverrides::from([(
            CollectorKind::Gpu,
            CollectorOverride {
                enabled: Some(false),
                ..Default::default()
            },
        )]);

        let result =
            resolve_collector_configurations(&global, &CollectorOverrides::new(), &node).unwrap();

        assert_eq!(result.enabled_count(), 9);
        assert!(!result.get(CollectorKind::Gpu).unwrap().enabled);
    }

    #[test]
    fn node_can_reenable_collector() {
        let global = standard();

        let profile = CollectorOverrides::from([(
            CollectorKind::Gpu,
            CollectorOverride {
                enabled: Some(false),
                ..Default::default()
            },
        )]);

        let node = CollectorOverrides::from([(
            CollectorKind::Gpu,
            CollectorOverride {
                enabled: Some(true),
                ..Default::default()
            },
        )]);

        let result = resolve_collector_configurations(&global, &profile, &node).unwrap();

        assert!(result.get(CollectorKind::Gpu).unwrap().enabled);
    }

    #[test]
    fn profile_interval_overrides_global() {
        let profile = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                collection_interval: Some(interval(10_000)),
                ..Default::default()
            },
        )]);

        let result =
            resolve_collector_configurations(&standard(), &profile, &CollectorOverrides::new())
                .unwrap();

        assert_eq!(cpu(&result).collection_interval.value(), 10_000);
    }

    #[test]
    fn node_interval_overrides_profile() {
        let profile = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                collection_interval: Some(interval(10_000)),
                ..Default::default()
            },
        )]);

        let node = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                collection_interval: Some(interval(20_000)),
                ..Default::default()
            },
        )]);

        let result = resolve_collector_configurations(&standard(), &profile, &node).unwrap();

        assert_eq!(cpu(&result).collection_interval.value(), 20_000);
    }

    #[test]
    fn unrelated_collectors_are_preserved() {
        let global = standard();

        let node = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                transmission_interval: Some(interval(60_000)),
                ..Default::default()
            },
        )]);

        let result =
            resolve_collector_configurations(&global, &CollectorOverrides::new(), &node).unwrap();

        assert_eq!(
            result.get(CollectorKind::Memory),
            global.get(CollectorKind::Memory)
        );

        assert_eq!(
            cpu(&result).collection_interval,
            cpu(&global).collection_interval
        );
    }

    #[test]
    fn invalid_effective_timeout_is_rejected() {
        let node = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                collection_interval: Some(interval(500)),
                ..Default::default()
            },
        )]);

        assert!(
            resolve_collector_configurations(&standard(), &CollectorOverrides::new(), &node,)
                .is_err()
        );
    }

    #[test]
    fn node_can_repair_intermediate_timeout() {
        let profile = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                collection_interval: Some(interval(500)),
                ..Default::default()
            },
        )]);

        let node = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                timeout: Some(interval(250)),
                ..Default::default()
            },
        )]);

        assert!(resolve_collector_configurations(&standard(), &profile, &node).is_ok());
    }

    #[test]
    fn transmission_can_be_faster_than_collection() {
        let node = CollectorOverrides::from([(
            CollectorKind::Cpu,
            CollectorOverride {
                transmission_interval: Some(interval(1000)),
                ..Default::default()
            },
        )]);

        assert!(
            resolve_collector_configurations(&standard(), &CollectorOverrides::new(), &node,)
                .is_ok()
        );
    }

    #[test]
    fn collector_configuration_roundtrip() {
        let original = standard();

        let json = serde_json::to_string(&original).unwrap();

        let decoded: CollectorConfigurations = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }

    #[test]
    fn partial_override_roundtrip() {
        let original = CollectorOverride {
            enabled: Some(false),
            collection_interval: Some(interval(5000)),
            ..Default::default()
        };

        let json = serde_json::to_string(&original).unwrap();

        let decoded: CollectorOverride = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_collector_is_rejected() {
        assert!(
            serde_json::from_str::<CollectorOverrides>(r#"{"unknown":{"enabled":false}}"#).is_err()
        );
    }

    #[test]
    fn unknown_override_field_is_rejected() {
        assert!(serde_json::from_str::<CollectorOverride>(r#"{"unknown":true}"#).is_err());
    }

    #[test]
    fn zero_interval_is_rejected() {
        assert!(serde_json::from_str::<CollectorOverride>(r#"{"collection_interval":0}"#).is_err());
    }

    #[test]
    fn complete_node_configuration_resolves() {
        let global = EffectiveNodeConfiguration {
            monitoring: MonitoringConfiguration::default(),
            collectors: standard(),
        };

        let mut monitoring = ConfigurationOverrides::default();

        monitoring.intervals.heartbeat = Some(interval(10_000));

        let collectors = CollectorOverrides::from([(
            CollectorKind::Gpu,
            CollectorOverride {
                enabled: Some(false),
                ..Default::default()
            },
        )]);

        let result = resolve_node_configuration(
            &global,
            &ConfigurationOverrides::default(),
            &CollectorOverrides::new(),
            &monitoring,
            &collectors,
        )
        .unwrap();

        assert_eq!(result.monitoring.intervals.heartbeat.value(), 10_000);

        assert_eq!(result.collectors.enabled_count(), 9);
        assert!(result.validate().is_ok());

        assert_eq!(global.collectors.enabled_count(), 10);
    }

    #[test]
    fn invalid_node_monitoring_is_rejected() {
        let global = EffectiveNodeConfiguration {
            monitoring: MonitoringConfiguration::default(),
            collectors: standard(),
        };

        let mut monitoring = ConfigurationOverrides::default();

        monitoring.availability.recovery_confirmations = Some(0);

        assert!(
            resolve_node_configuration(
                &global,
                &ConfigurationOverrides::default(),
                &CollectorOverrides::new(),
                &monitoring,
                &CollectorOverrides::new(),
            )
            .is_err()
        );
    }

    #[test]
    fn effective_node_configuration_roundtrip() {
        let original = EffectiveNodeConfiguration {
            monitoring: MonitoringConfiguration::default(),
            collectors: standard(),
        };

        let json = serde_json::to_string(&original).unwrap();

        let decoded: EffectiveNodeConfiguration = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate().is_ok());
    }
}
