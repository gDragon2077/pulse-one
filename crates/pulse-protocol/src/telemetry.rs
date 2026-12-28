use crate::{
    InstanceId, MessageKind, Timestamp,
    metric::{Metric, Percentage},
    payload::{PayloadError, ProtocolPayload},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_CPU_CORES: usize = 4096;
pub const MAX_GPU_DEVICES: usize = 128;
pub const MAX_STORAGE_DEVICES: usize = 1024;
pub const MAX_NETWORK_INTERFACES: usize = 1024;
pub const MAX_SENSORS: usize = 4096;
pub const MAX_BATTERIES: usize = 64;
pub const MAX_RESOURCE_ID_BYTES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuCoreTelemetry {
    pub logical_index: u32,
    pub utilization: Metric<Percentage>,
    pub frequency_hz: Metric<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuTelemetry {
    pub utilization: Metric<Percentage>,
    pub cores: Metric<Vec<CpuCoreTelemetry>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryTelemetry {
    pub total_bytes: Metric<u64>,
    pub used_bytes: Metric<u64>,
    pub available_bytes: Metric<u64>,
    pub swap_total_bytes: Metric<u64>,
    pub swap_used_bytes: Metric<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GpuTelemetry {
    pub resource_id: String,
    pub utilization: Metric<Percentage>,
    pub memory_total_bytes: Metric<u64>,
    pub memory_used_bytes: Metric<u64>,
    pub core_frequency_hz: Metric<u64>,
    pub memory_frequency_hz: Metric<u64>,
    pub temperature_millicelsius: Metric<i32>,
    pub power_milliwatts: Metric<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageTelemetry {
    pub resource_id: String,
    pub capacity_bytes: Metric<u64>,
    pub available_bytes: Metric<u64>,
    pub read_total_bytes: Metric<u64>,
    pub write_total_bytes: Metric<u64>,
    pub read_bytes_per_second: Metric<u64>,
    pub write_bytes_per_second: Metric<u64>,
    pub utilization: Metric<Percentage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkTelemetry {
    pub resource_id: String,
    pub received_total_bytes: Metric<u64>,
    pub transmitted_total_bytes: Metric<u64>,
    pub received_bytes_per_second: Metric<u64>,
    pub transmitted_bytes_per_second: Metric<u64>,
    pub link_speed_bits_per_second: Metric<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorUnit {
    Millicelsius,
    RevolutionsPerMinute,
    Milliwatts,
    Millivolts,
    Milliamperes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensorTelemetry {
    pub resource_id: String,
    pub unit: SensorUnit,
    pub measurement: Metric<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatteryTelemetry {
    pub resource_id: String,
    pub charge: Metric<Percentage>,
    pub state: Metric<BatteryState>,
    pub energy_now_milliwatt_hours: Metric<u64>,
    pub energy_full_milliwatt_hours: Metric<u64>,
    pub energy_design_milliwatt_hours: Metric<u64>,
    pub remaining_seconds: Metric<u64>,
    pub cycle_count: Metric<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareTelemetry {
    pub instance_id: InstanceId,
    pub collection_started_at: Timestamp,
    pub collection_duration_ms: u64,
    pub cpu: Metric<CpuTelemetry>,
    pub memory: Metric<MemoryTelemetry>,
    pub gpus: Metric<Vec<GpuTelemetry>>,
    pub storage: Metric<Vec<StorageTelemetry>>,
    pub network: Metric<Vec<NetworkTelemetry>>,
    pub sensors: Metric<Vec<SensorTelemetry>>,
    pub batteries: Metric<Vec<BatteryTelemetry>>,
}

fn valid_resource_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_RESOURCE_ID_BYTES
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

fn validate_resource_list<T>(
    metric: &Metric<Vec<T>>,
    maximum: usize,
    field: &'static str,
    resource_id: impl Fn(&T) -> &str,
) -> Result<(), PayloadError> {
    if let Some(items) = metric.value() {
        if items.len() > maximum {
            return Err(PayloadError::InvalidField(field));
        }

        let mut ids = HashSet::new();

        for item in items {
            let id = resource_id(item);

            if !valid_resource_id(id) || !ids.insert(id) {
                return Err(PayloadError::InvalidField(field));
            }
        }
    }

    Ok(())
}

fn validate_capacity(
    used: &Metric<u64>,
    total: &Metric<u64>,
    field: &'static str,
) -> Result<(), PayloadError> {
    if let (
        Metric::Available {
            value: used,
            observed_at: used_at,
        },
        Metric::Available {
            value: total,
            observed_at: total_at,
        },
    ) = (used, total)
        && used_at == total_at
        && used > total
    {
        return Err(PayloadError::InvalidField(field));
    }

    Ok(())
}

impl ProtocolPayload for HardwareTelemetry {
    const KIND: MessageKind = MessageKind::Telemetry;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if let Some(cpu) = self.cpu.value()
            && let Some(cores) = cpu.cores.value()
        {
            if cores.len() > MAX_CPU_CORES {
                return Err(PayloadError::InvalidField("cpu.cores"));
            }

            let mut indices = HashSet::new();

            for core in cores {
                if !indices.insert(core.logical_index) {
                    return Err(PayloadError::InvalidField("cpu.logical_index"));
                }
            }
        }

        if let Some(memory) = self.memory.value() {
            validate_capacity(&memory.used_bytes, &memory.total_bytes, "memory.used_bytes")?;

            validate_capacity(
                &memory.available_bytes,
                &memory.total_bytes,
                "memory.available_bytes",
            )?;

            validate_capacity(
                &memory.swap_used_bytes,
                &memory.swap_total_bytes,
                "memory.swap_used_bytes",
            )?;
        }

        validate_resource_list(&self.gpus, MAX_GPU_DEVICES, "gpus", |item| {
            item.resource_id.as_str()
        })?;

        validate_resource_list(&self.storage, MAX_STORAGE_DEVICES, "storage", |item| {
            item.resource_id.as_str()
        })?;

        validate_resource_list(&self.network, MAX_NETWORK_INTERFACES, "network", |item| {
            item.resource_id.as_str()
        })?;

        validate_resource_list(&self.sensors, MAX_SENSORS, "sensors", |item| {
            item.resource_id.as_str()
        })?;

        validate_resource_list(&self.batteries, MAX_BATTERIES, "batteries", |item| {
            item.resource_id.as_str()
        })?;

        if let Some(gpus) = self.gpus.value() {
            for gpu in gpus {
                validate_capacity(
                    &gpu.memory_used_bytes,
                    &gpu.memory_total_bytes,
                    "gpu.memory_used_bytes",
                )?;
            }
        }

        if let Some(storage) = self.storage.value() {
            for device in storage {
                validate_capacity(
                    &device.available_bytes,
                    &device.capacity_bytes,
                    "storage.available_bytes",
                )?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MessageEnvelope, MessageHeader, NodeId, Participant, SequenceNumber, ServerId, SessionId,
        codec::{decode_json, encode_json},
        limits::PayloadLimit,
        metric::MetricFailure,
    };

    fn available<T>(value: T) -> Metric<T> {
        Metric::available(value, Timestamp::from_unix_seconds(1_800_000_000).unwrap())
    }

    fn missing<T>() -> Metric<T> {
        Metric::missing(MetricFailure::Unavailable)
    }

    fn snapshot() -> HardwareTelemetry {
        HardwareTelemetry {
            instance_id: InstanceId::generate(),
            collection_started_at: Timestamp::now(),
            collection_duration_ms: 50,
            cpu: available(CpuTelemetry {
                utilization: available(Percentage::from_percent(25.0).unwrap()),
                cores: available(vec![CpuCoreTelemetry {
                    logical_index: 0,
                    utilization: available(Percentage::ZERO),
                    frequency_hz: available(3_200_000_000),
                }]),
            }),
            memory: available(MemoryTelemetry {
                total_bytes: available(16_000_000_000),
                used_bytes: available(8_000_000_000),
                available_bytes: available(8_000_000_000),
                swap_total_bytes: available(0),
                swap_used_bytes: available(0),
            }),
            gpus: missing(),
            storage: missing(),
            network: missing(),
            sensors: missing(),
            batteries: Metric::missing(MetricFailure::Unsupported),
        }
    }

    fn sensor(id: &str) -> SensorTelemetry {
        SensorTelemetry {
            resource_id: id.to_owned(),
            unit: SensorUnit::Millicelsius,
            measurement: available(45_000),
        }
    }

    #[test]
    fn valid_snapshot_is_accepted() {
        assert!(snapshot().validate_payload().is_ok());
    }

    #[test]
    fn missing_collectors_are_accepted() {
        let mut value = snapshot();
        value.cpu = missing();
        value.memory = missing();

        assert!(value.validate_payload().is_ok());
    }

    #[test]
    fn memory_usage_above_capacity_is_rejected() {
        let mut value = snapshot();

        if let Metric::Available { value: memory, .. } = &mut value.memory {
            memory.used_bytes = available(32_000_000_000);
        }

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn asynchronous_capacity_samples_are_accepted() {
        let used = available(20_u64);

        let total = Metric::available(10_u64, Timestamp::from_unix_seconds(1_800_000_001).unwrap());

        assert!(validate_capacity(&used, &total, "test").is_ok());
    }

    #[test]
    fn duplicate_cpu_indices_are_rejected() {
        let mut value = snapshot();

        if let Metric::Available { value: cpu, .. } = &mut value.cpu
            && let Metric::Available { value: cores, .. } = &mut cpu.cores
        {
            cores.push(cores[0].clone());
        }

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn duplicate_resource_ids_are_rejected() {
        let mut value = snapshot();

        value.sensors = available(vec![sensor("cpu-package"), sensor("cpu-package")]);

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn empty_resource_id_is_rejected() {
        let mut value = snapshot();
        value.sensors = available(vec![sensor("")]);

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn control_characters_in_resource_id_are_rejected() {
        let mut value = snapshot();
        value.sensors = available(vec![sensor("cpu\npackage")]);

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn excessive_resource_id_is_rejected() {
        let mut value = snapshot();

        value.sensors = available(vec![sensor(&"x".repeat(MAX_RESOURCE_ID_BYTES + 1))]);

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn excessive_sensor_count_is_rejected() {
        let mut value = snapshot();

        value.sensors = available(
            (0..=MAX_SENSORS)
                .map(|index| sensor(&format!("sensor-{index}")))
                .collect(),
        );

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn empty_device_list_is_valid() {
        let mut value = snapshot();
        value.gpus = available(Vec::new());

        assert!(value.validate_payload().is_ok());
    }

    #[test]
    fn negative_temperature_is_supported() {
        let mut value = snapshot();

        value.sensors = available(vec![SensorTelemetry {
            resource_id: "ambient".to_owned(),
            unit: SensorUnit::Millicelsius,
            measurement: available(-15_000),
        }]);

        assert!(value.validate_payload().is_ok());
    }

    #[test]
    fn telemetry_roundtrip() {
        let original = snapshot();
        let limit = PayloadLimit::default();

        let encoded = encode_json(&original, limit).unwrap();

        let decoded: HardwareTelemetry = decode_json(&encoded, limit).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }

    #[test]
    fn unknown_telemetry_fields_are_rejected() {
        let mut json = serde_json::to_value(snapshot()).unwrap();

        json["unexpected"] = serde_json::json!(true);

        assert!(serde_json::from_value::<HardwareTelemetry>(json).is_err());
    }

    #[test]
    fn typed_telemetry_envelope_roundtrip() {
        let header = MessageHeader::new(
            SessionId::generate(),
            Participant::Endpoint(NodeId::generate()),
            Participant::Server(ServerId::generate()),
            MessageKind::Telemetry,
            SequenceNumber::INITIAL,
        )
        .unwrap();

        let original = MessageEnvelope::new(header, snapshot()).unwrap();

        let limit = PayloadLimit::default();

        let encoded = encode_json(&original, limit).unwrap();

        let decoded: MessageEnvelope<HardwareTelemetry> = decode_json(&encoded, limit).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_typed().is_ok());
    }

    #[test]
    fn telemetry_cannot_be_used_as_heartbeat() {
        let header = MessageHeader::new(
            SessionId::generate(),
            Participant::Endpoint(NodeId::generate()),
            Participant::Server(ServerId::generate()),
            MessageKind::Heartbeat,
            SequenceNumber::INITIAL,
        )
        .unwrap();

        let envelope = MessageEnvelope::new(header, snapshot()).unwrap();

        assert_eq!(envelope.validate_typed(), Err(PayloadError::KindMismatch));
    }
}
