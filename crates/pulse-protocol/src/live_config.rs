use crate::{
    ConfigurationError, IntervalMs, LiveSubscribe, ProtocolPayload,
    limits::{DEFAULT_MAX_PAYLOAD_BYTES, HARD_MAX_PAYLOAD_BYTES},
    live::{MAX_LIVE_INTERVAL_MS, MAX_LIVE_LEASE_MS, MIN_LIVE_INTERVAL_MS},
};
use serde::{Deserialize, Serialize};

pub const HARD_MAX_SUBSCRIPTIONS: u32 = 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveResourceLimits {
    pub enabled: bool,
    pub max_subscriptions_per_node: u32,
    pub max_subscriptions_per_device: u32,
    pub minimum_sampling_interval: IntervalMs,
    pub maximum_lease_duration: IntervalMs,
    pub maximum_sample_bytes: usize,
}

impl LiveResourceLimits {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        for count in [
            self.max_subscriptions_per_node,
            self.max_subscriptions_per_device,
        ] {
            if !(1..=HARD_MAX_SUBSCRIPTIONS).contains(&count) {
                return Err(ConfigurationError::InvalidField("live subscription limit"));
            }
        }

        let minimum = self.minimum_sampling_interval.value();
        let lease = self.maximum_lease_duration.value();

        if !(MIN_LIVE_INTERVAL_MS..=MAX_LIVE_INTERVAL_MS).contains(&minimum) {
            return Err(ConfigurationError::InvalidField(
                "minimum live sampling interval",
            ));
        }

        if lease < minimum || lease > MAX_LIVE_LEASE_MS {
            return Err(ConfigurationError::InvalidRelationship(
                "invalid live lease duration",
            ));
        }

        if !(1..=HARD_MAX_PAYLOAD_BYTES).contains(&self.maximum_sample_bytes) {
            return Err(ConfigurationError::InvalidField(
                "maximum live sample bytes",
            ));
        }

        Ok(())
    }

    /// Structural and resource-policy checks only.
    /// Authentication and atomic admission are runtime duties.
    pub fn validate_request(
        &self,
        request: &LiveSubscribe,
        active_node_subscriptions: u32,
        active_device_subscriptions: u32,
    ) -> Result<(), ConfigurationError> {
        self.validate()?;

        if !self.enabled {
            return Err(ConfigurationError::InvalidField("live monitoring disabled"));
        }

        request
            .validate_payload()
            .map_err(|_| ConfigurationError::InvalidField("invalid live subscription"))?;

        if active_node_subscriptions >= self.max_subscriptions_per_node {
            return Err(ConfigurationError::InvalidField(
                "node subscription limit reached",
            ));
        }

        if active_device_subscriptions >= self.max_subscriptions_per_device {
            return Err(ConfigurationError::InvalidField(
                "device subscription limit reached",
            ));
        }

        if request.interval_ms < self.minimum_sampling_interval.value() {
            return Err(ConfigurationError::InvalidField(
                "requested sampling interval too short",
            ));
        }

        if request.lease_duration_ms > self.maximum_lease_duration.value() {
            return Err(ConfigurationError::InvalidField("requested lease too long"));
        }

        Ok(())
    }

    pub fn validate_sample_size(&self, encoded_bytes: usize) -> Result<(), ConfigurationError> {
        self.validate()?;

        if encoded_bytes == 0 || encoded_bytes > self.maximum_sample_bytes {
            return Err(ConfigurationError::InvalidField("live sample size"));
        }

        Ok(())
    }
}

impl Default for LiveResourceLimits {
    fn default() -> Self {
        Self {
            enabled: true,
            max_subscriptions_per_node: 4,
            max_subscriptions_per_device: 8,
            minimum_sampling_interval: IntervalMs::new(500).expect("valid default interval"),
            maximum_lease_duration: IntervalMs::new(300_000).expect("valid default lease"),
            maximum_sample_bytes: DEFAULT_MAX_PAYLOAD_BYTES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LiveStreamKind, NodeId, SubscriptionId};

    fn request() -> LiveSubscribe {
        LiveSubscribe {
            subscription_id: SubscriptionId::generate(),
            node_id: NodeId::generate(),
            streams: vec![LiveStreamKind::Hardware],
            interval_ms: 1000,
            lease_duration_ms: 60_000,
        }
    }

    #[test]
    fn default_limits_are_valid() {
        assert!(LiveResourceLimits::default().validate().is_ok());
    }

    #[test]
    fn valid_request_is_accepted() {
        assert!(
            LiveResourceLimits::default()
                .validate_request(&request(), 0, 0)
                .is_ok()
        );
    }

    #[test]
    fn disabled_live_monitoring_rejects_requests() {
        let limits = LiveResourceLimits {
            enabled: false,
            ..Default::default()
        };

        assert!(limits.validate_request(&request(), 0, 0).is_err());
    }

    #[test]
    fn zero_subscription_limit_is_rejected() {
        let limits = LiveResourceLimits {
            max_subscriptions_per_node: 0,
            ..Default::default()
        };

        assert!(limits.validate().is_err());
    }

    #[test]
    fn excessive_subscription_limit_is_rejected() {
        let limits = LiveResourceLimits {
            max_subscriptions_per_device: HARD_MAX_SUBSCRIPTIONS + 1,
            ..Default::default()
        };

        assert!(limits.validate().is_err());
    }

    #[test]
    fn node_subscription_limit_is_enforced() {
        let limits = LiveResourceLimits::default();

        assert!(
            limits
                .validate_request(&request(), limits.max_subscriptions_per_node, 0,)
                .is_err()
        );
    }

    #[test]
    fn device_subscription_limit_is_enforced() {
        let limits = LiveResourceLimits::default();

        assert!(
            limits
                .validate_request(&request(), 0, limits.max_subscriptions_per_device,)
                .is_err()
        );
    }

    #[test]
    fn sampling_policy_is_enforced() {
        let mut request = request();
        request.interval_ms = 100;

        assert!(
            LiveResourceLimits::default()
                .validate_request(&request, 0, 0)
                .is_err()
        );
    }

    #[test]
    fn lease_policy_is_enforced() {
        let mut request = request();
        request.lease_duration_ms = 600_000;

        assert!(
            LiveResourceLimits::default()
                .validate_request(&request, 0, 0)
                .is_err()
        );
    }

    #[test]
    fn invalid_request_is_rejected() {
        let mut request = request();
        request.streams.clear();

        assert!(
            LiveResourceLimits::default()
                .validate_request(&request, 0, 0)
                .is_err()
        );
    }

    #[test]
    fn excessive_sample_limit_is_rejected() {
        let limits = LiveResourceLimits {
            maximum_sample_bytes: HARD_MAX_PAYLOAD_BYTES + 1,
            ..Default::default()
        };

        assert!(limits.validate().is_err());
    }

    #[test]
    fn exact_sample_size_limit_is_accepted() {
        let limits = LiveResourceLimits::default();

        assert!(
            limits
                .validate_sample_size(limits.maximum_sample_bytes)
                .is_ok()
        );
    }

    #[test]
    fn oversized_sample_is_rejected() {
        let limits = LiveResourceLimits::default();

        assert!(
            limits
                .validate_sample_size(limits.maximum_sample_bytes + 1)
                .is_err()
        );
    }

    #[test]
    fn live_limits_roundtrip() {
        let original = LiveResourceLimits::default();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: LiveResourceLimits = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
    }
}
