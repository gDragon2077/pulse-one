use serde::{Deserialize, Serialize};

/// Runtime state declared by an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndpointState {
    Starting,
    Running,
    Degraded,
    Stopping,
    Suspending,
}

/// Availability state determined by the server.
///
/// This is distinct from the state reported by an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvailabilityState {
    Unknown,
    Online,
    Degraded,
    Suspect,
    Offline,
    Recovering,
    Shutdown,
    Suspended,
    Maintenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitoringPolicy {
    AlwaysOn,
    OnDemand,
    Scheduled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_state_roundtrip() {
        let state = EndpointState::Running;

        let json = serde_json::to_string(&state).unwrap();

        assert_eq!(json, "\"running\"");

        let decoded: EndpointState = serde_json::from_str(&json).unwrap();

        assert_eq!(state, decoded);
    }

    #[test]
    fn endpoint_cannot_declare_offline_state() {
        assert!(serde_json::from_str::<EndpointState>("\"offline\"").is_err());
    }

    #[test]
    fn availability_state_roundtrip() {
        let states = [
            AvailabilityState::Unknown,
            AvailabilityState::Online,
            AvailabilityState::Degraded,
            AvailabilityState::Suspect,
            AvailabilityState::Offline,
            AvailabilityState::Recovering,
            AvailabilityState::Shutdown,
            AvailabilityState::Suspended,
            AvailabilityState::Maintenance,
        ];

        for state in states {
            let json = serde_json::to_string(&state).unwrap();

            let decoded: AvailabilityState = serde_json::from_str(&json).unwrap();

            assert_eq!(state, decoded);
        }
    }

    #[test]
    fn monitoring_policy_roundtrip() {
        let policies = [
            MonitoringPolicy::AlwaysOn,
            MonitoringPolicy::OnDemand,
            MonitoringPolicy::Scheduled,
        ];

        for policy in policies {
            let json = serde_json::to_string(&policy).unwrap();

            let decoded: MonitoringPolicy = serde_json::from_str(&json).unwrap();

            assert_eq!(policy, decoded);
        }
    }
}
