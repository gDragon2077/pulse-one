use crate::{
    InstanceId, MessageKind, Metric, PayloadError, Percentage, ProtocolPayload, Timestamp,
    snapshot::{Snapshot, valid_text},
};
use serde::{Deserialize, Serialize};

pub const MAX_PROCESSES: usize = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessState {
    Running,
    Sleeping,
    Waiting,
    Stopped,
    Suspended,
    Zombie,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessEntry {
    pub pid: u32,
    pub parent_pid: Metric<u32>,
    pub name: String,
    pub started_at: Metric<Timestamp>,
    pub state: Metric<ProcessState>,

    /// CPU usage normalized against total logical CPU capacity.
    pub cpu_utilization: Metric<Percentage>,

    pub resident_memory_bytes: Metric<u64>,
    pub virtual_memory_bytes: Metric<u64>,
    pub thread_count: Metric<u32>,
    pub read_total_bytes: Metric<u64>,
    pub write_total_bytes: Metric<u64>,
    pub read_bytes_per_second: Metric<u64>,
    pub write_bytes_per_second: Metric<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessSnapshot {
    pub instance_id: InstanceId,
    pub collected_at: Timestamp,
    pub collection_duration_ms: u64,
    pub processes: Metric<Snapshot<ProcessEntry>>,
}

impl ProtocolPayload for ProcessSnapshot {
    const KIND: MessageKind = MessageKind::ProcessSnapshot;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if let Some(processes) = self.processes.value() {
            processes.validate(MAX_PROCESSES, "processes", |item| item.pid)?;

            for process in &processes.items {
                if !valid_text(&process.name, 512) {
                    return Err(PayloadError::InvalidField("process.name"));
                }

                if process.pid != 0 && process.parent_pid.value() == Some(&process.pid) {
                    return Err(PayloadError::InvalidField("process.parent_pid"));
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MetricFailure, SnapshotCompleteness};

    fn missing<T>() -> Metric<T> {
        Metric::missing(MetricFailure::Unavailable)
    }

    fn process(pid: u32) -> ProcessEntry {
        ProcessEntry {
            pid,
            parent_pid: missing(),
            name: "test-process".to_owned(),
            started_at: missing(),
            state: missing(),
            cpu_utilization: missing(),
            resident_memory_bytes: missing(),
            virtual_memory_bytes: missing(),
            thread_count: missing(),
            read_total_bytes: missing(),
            write_total_bytes: missing(),
            read_bytes_per_second: missing(),
            write_bytes_per_second: missing(),
        }
    }

    fn snapshot(items: Vec<ProcessEntry>) -> ProcessSnapshot {
        ProcessSnapshot {
            instance_id: InstanceId::generate(),
            collected_at: Timestamp::now(),
            collection_duration_ms: 10,
            processes: Metric::available(
                Snapshot {
                    completeness: SnapshotCompleteness::Complete,
                    items,
                },
                Timestamp::now(),
            ),
        }
    }

    #[test]
    fn valid_process_snapshot() {
        assert!(
            snapshot(vec![process(1), process(2)])
                .validate_payload()
                .is_ok()
        );
    }

    #[test]
    fn duplicate_pids_are_rejected() {
        assert!(
            snapshot(vec![process(1), process(1)])
                .validate_payload()
                .is_err()
        );
    }

    #[test]
    fn pid_zero_is_supported() {
        assert!(snapshot(vec![process(0)]).validate_payload().is_ok());
    }

    #[test]
    fn invalid_process_name_is_rejected() {
        let mut value = process(1);
        value.name.clear();

        assert!(snapshot(vec![value]).validate_payload().is_err());
    }

    #[test]
    fn self_parent_is_rejected() {
        let mut value = process(42);
        value.parent_pid = Metric::available(42, Timestamp::now());

        assert!(snapshot(vec![value]).validate_payload().is_err());
    }

    #[test]
    fn process_snapshot_roundtrip() {
        let original = snapshot(vec![process(42)]);
        let json = serde_json::to_string(&original).unwrap();

        let decoded: ProcessSnapshot = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }
}
