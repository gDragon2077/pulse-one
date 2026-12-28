use crate::{
    EventId, InstanceId, MessageKind, PayloadError, ProtocolPayload, Timestamp,
    snapshot::valid_text,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectorKind {
    Cpu,
    Memory,
    Gpu,
    Storage,
    Network,
    Sensors,
    Battery,
    Inventory,
    Processes,
    Services,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum EndpointEventKind {
    AgentStarted,
    AgentStopping,
    SystemShutdown,
    SystemSuspending,
    SystemResumed,

    CollectorFailed {
        collector: CollectorKind,
        error_code: String,
    },

    CollectorRecovered {
        collector: CollectorKind,
    },

    ConfigurationRejected {
        revision: u64,
        error_code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndpointEvent {
    pub event_id: EventId,
    pub instance_id: InstanceId,
    pub occurred_at: Timestamp,
    pub severity: Severity,
    pub event: EndpointEventKind,
}

impl ProtocolPayload for EndpointEvent {
    const KIND: MessageKind = MessageKind::EndpointEvent;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        match &self.event {
            EndpointEventKind::CollectorFailed { error_code, .. } => {
                if !valid_text(error_code, 128) {
                    return Err(PayloadError::InvalidField("event.error_code"));
                }
            }

            EndpointEventKind::ConfigurationRejected {
                revision,
                error_code,
            } => {
                if *revision == 0 {
                    return Err(PayloadError::InvalidField("event.revision"));
                }

                if !valid_text(error_code, 128) {
                    return Err(PayloadError::InvalidField("event.error_code"));
                }
            }

            _ => {}
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(kind: EndpointEventKind) -> EndpointEvent {
        EndpointEvent {
            event_id: EventId::generate(),
            instance_id: InstanceId::generate(),
            occurred_at: Timestamp::now(),
            severity: Severity::Info,
            event: kind,
        }
    }

    #[test]
    fn startup_event_is_valid() {
        assert!(
            event(EndpointEventKind::AgentStarted)
                .validate_payload()
                .is_ok()
        );
    }

    #[test]
    fn collector_failure_is_valid() {
        let value = event(EndpointEventKind::CollectorFailed {
            collector: CollectorKind::Gpu,
            error_code: "driver_unavailable".to_owned(),
        });

        assert!(value.validate_payload().is_ok());
    }

    #[test]
    fn empty_error_code_is_rejected() {
        let value = event(EndpointEventKind::CollectorFailed {
            collector: CollectorKind::Gpu,
            error_code: String::new(),
        });

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn invalid_error_code_is_rejected() {
        let value = event(EndpointEventKind::CollectorFailed {
            collector: CollectorKind::Gpu,
            error_code: "invalid\ncode".to_owned(),
        });

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn zero_configuration_revision_is_rejected() {
        let value = event(EndpointEventKind::ConfigurationRejected {
            revision: 0,
            error_code: "invalid_revision".to_owned(),
        });

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn event_roundtrip() {
        let original = event(EndpointEventKind::CollectorRecovered {
            collector: CollectorKind::Network,
        });

        let json = serde_json::to_string(&original).unwrap();

        let decoded: EndpointEvent = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }
}
