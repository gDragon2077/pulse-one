use crate::{
    IncidentId, MessageKind, NodeId, PayloadError, ProtocolPayload, Timestamp,
    event::{CollectorKind, Severity},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum IncidentKind {
    NodeUnavailable,
    NodeDegraded,
    CollectorUnavailable { collector: CollectorKind },
    ConfigurationFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncidentStatus {
    Open,
    Acknowledged,
    Recovering,
    Resolved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incident {
    pub incident_id: IncidentId,
    pub node_id: NodeId,
    pub kind: IncidentKind,
    pub severity: Severity,
    pub status: IncidentStatus,

    /// Assigned and maintained by the server.
    pub opened_at: Timestamp,
    pub updated_at: Timestamp,
    pub acknowledged_at: Option<Timestamp>,
    pub resolved_at: Option<Timestamp>,

    /// Incremented by the server for every accepted update.
    pub revision: u64,
}

impl Incident {
    pub fn validate(&self) -> Result<(), PayloadError> {
        if self.revision == 0 {
            return Err(PayloadError::InvalidField("incident.revision"));
        }

        if self.updated_at < self.opened_at {
            return Err(PayloadError::InvalidField("incident.updated_at"));
        }

        for timestamp in [self.acknowledged_at, self.resolved_at]
            .into_iter()
            .flatten()
        {
            if timestamp < self.opened_at || timestamp > self.updated_at {
                return Err(PayloadError::InvalidField("incident.timestamp"));
            }
        }

        if self.status == IncidentStatus::Acknowledged && self.acknowledged_at.is_none() {
            return Err(PayloadError::InvalidField("incident.acknowledged_at"));
        }

        if self.status == IncidentStatus::Open && self.acknowledged_at.is_some() {
            return Err(PayloadError::InvalidField("incident.acknowledged_at"));
        }

        if (self.status == IncidentStatus::Resolved) != self.resolved_at.is_some() {
            return Err(PayloadError::InvalidField("incident.resolved_at"));
        }

        if let (Some(ack), Some(resolved)) = (self.acknowledged_at, self.resolved_at)
            && ack > resolved
        {
            return Err(PayloadError::InvalidField("incident.timestamp_order"));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncidentNotificationKind {
    Opened,
    Updated,
    Reminder,
    RecoveryStarted,
    Resolved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncidentNotification {
    pub incident: Incident,
    pub notification_kind: IncidentNotificationKind,
}

impl ProtocolPayload for IncidentNotification {
    const KIND: MessageKind = MessageKind::IncidentNotification;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        self.incident.validate()?;

        use IncidentNotificationKind as Notification;
        use IncidentStatus as Status;

        let valid = match self.notification_kind {
            Notification::Opened => self.incident.status == Status::Open,

            Notification::RecoveryStarted => self.incident.status == Status::Recovering,

            Notification::Resolved => self.incident.status == Status::Resolved,

            Notification::Reminder => self.incident.status != Status::Resolved,

            Notification::Updated => true,
        };

        if !valid {
            return Err(PayloadError::InvalidField("notification_kind"));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn incident() -> Incident {
        let now = Timestamp::now();

        Incident {
            incident_id: IncidentId::generate(),
            node_id: NodeId::generate(),
            kind: IncidentKind::NodeUnavailable,
            severity: Severity::Critical,
            status: IncidentStatus::Open,
            opened_at: now,
            updated_at: now,
            acknowledged_at: None,
            resolved_at: None,
            revision: 1,
        }
    }

    #[test]
    fn open_incident_is_valid() {
        assert!(incident().validate().is_ok());
    }

    #[test]
    fn zero_revision_is_rejected() {
        let mut value = incident();
        value.revision = 0;

        assert!(value.validate().is_err());
    }

    #[test]
    fn invalid_timestamp_order_is_rejected() {
        let mut value = incident();

        value.updated_at =
            Timestamp::from_unix_seconds(value.opened_at.unix_seconds() - 1).unwrap();

        assert!(value.validate().is_err());
    }

    #[test]
    fn resolved_incident_requires_timestamp() {
        let mut value = incident();
        value.status = IncidentStatus::Resolved;

        assert!(value.validate().is_err());
    }

    #[test]
    fn acknowledged_incident_requires_timestamp() {
        let mut value = incident();
        value.status = IncidentStatus::Acknowledged;

        assert!(value.validate().is_err());
    }

    #[test]
    fn valid_resolved_incident() {
        let mut value = incident();

        value.status = IncidentStatus::Resolved;
        value.resolved_at = Some(value.updated_at);

        assert!(value.validate().is_ok());
    }

    #[test]
    fn notification_status_mismatch_is_rejected() {
        let notification = IncidentNotification {
            incident: incident(),
            notification_kind: IncidentNotificationKind::Resolved,
        };

        assert!(notification.validate_payload().is_err());
    }

    #[test]
    fn notification_roundtrip() {
        let original = IncidentNotification {
            incident: incident(),
            notification_kind: IncidentNotificationKind::Opened,
        };

        let json = serde_json::to_string(&original).unwrap();

        let decoded: IncidentNotification = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }
}
