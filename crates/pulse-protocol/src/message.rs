use crate::participant::ParticipantRole;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    Heartbeat,
    Telemetry,
    Inventory,
    ProcessSnapshot,
    ServiceSnapshot,
    EndpointEvent,
    ConfigurationRequest,
    ConfigurationSnapshot,
    ConfigurationApplied,
    ConfigurationUpdate,
    LiveSubscribe,
    LiveUnsubscribe,
    LiveSample,
    NodeListRequest,
    NodeListResponse,
    IncidentNotification,
    Acknowledgement,
    Error,
}

impl MessageKind {
    /// Structural routing policy only.
    ///
    /// Authentication and authorization remain mandatory
    /// at the transport and application boundaries.
    pub fn allows_route(self, sender: ParticipantRole, recipient: ParticipantRole) -> bool {
        use ParticipantRole::{Endpoint, Mobile, Server};

        match self {
            Self::Heartbeat
            | Self::Telemetry
            | Self::Inventory
            | Self::ProcessSnapshot
            | Self::ServiceSnapshot
            | Self::EndpointEvent
            | Self::ConfigurationApplied => sender == Endpoint && recipient == Server,

            Self::LiveSample => {
                matches!((sender, recipient), (Endpoint, Server) | (Server, Mobile))
            }

            Self::ConfigurationRequest => {
                matches!(sender, Endpoint | Mobile) && recipient == Server
            }

            Self::ConfigurationSnapshot => {
                sender == Server && matches!(recipient, Endpoint | Mobile)
            }

            Self::ConfigurationUpdate | Self::NodeListRequest => {
                sender == Mobile && recipient == Server
            }

            Self::LiveSubscribe | Self::LiveUnsubscribe => {
                matches!((sender, recipient), (Mobile, Server) | (Server, Endpoint))
            }

            Self::NodeListResponse | Self::IncidentNotification => {
                sender == Server && recipient == Mobile
            }

            Self::Acknowledgement | Self::Error => {
                matches!(
                    (sender, recipient),
                    (Server, Endpoint) | (Endpoint, Server) | (Server, Mobile) | (Mobile, Server)
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ParticipantRole::*;

    #[test]
    fn endpoint_can_send_telemetry() {
        assert!(MessageKind::Telemetry.allows_route(Endpoint, Server));
    }

    #[test]
    fn mobile_cannot_impersonate_telemetry_source() {
        assert!(!MessageKind::Telemetry.allows_route(Mobile, Server));
    }

    #[test]
    fn direct_mobile_endpoint_route_is_rejected() {
        assert!(!MessageKind::LiveSubscribe.allows_route(Mobile, Endpoint));
    }

    #[test]
    fn server_can_request_live_monitoring() {
        assert!(MessageKind::LiveSubscribe.allows_route(Server, Endpoint));
    }

    #[test]
    fn mobile_can_request_live_monitoring() {
        assert!(MessageKind::LiveSubscribe.allows_route(Mobile, Server));
    }

    #[test]
    fn endpoint_cannot_update_server_configuration() {
        assert!(!MessageKind::ConfigurationUpdate.allows_route(Endpoint, Server));
    }

    #[test]
    fn unknown_message_kind_is_rejected() {
        assert!(serde_json::from_str::<MessageKind>("\"execute_shell\"").is_err());
    }
}
