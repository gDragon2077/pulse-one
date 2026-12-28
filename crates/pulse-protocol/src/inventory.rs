use crate::{
    InstanceId, MessageKind, Metric, PayloadError, ProtocolPayload, Timestamp,
    snapshot::{Snapshot, valid_text},
};
use serde::{Deserialize, Serialize};

pub const MAX_INVENTORY_RESOURCES: usize = 8192;
pub const MAX_INVENTORY_TEXT_BYTES: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingSystemFamily {
    Windows,
    Linux,
    Macos,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemInventory {
    pub hostname: Metric<String>,
    pub os_family: OperatingSystemFamily,
    pub os_name: Metric<String>,
    pub os_version: Metric<String>,
    pub kernel_version: Metric<String>,
    pub architecture: String,
    pub manufacturer: Metric<String>,
    pub model: Metric<String>,
    pub physical_cpu_cores: Metric<u32>,
    pub logical_cpu_cores: Metric<u32>,
    pub installed_memory_bytes: Metric<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Cpu,
    Gpu,
    MemoryModule,
    StorageDevice,
    Filesystem,
    NetworkInterface,
    Sensor,
    Battery,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareResource {
    pub resource_id: String,
    pub kind: ResourceKind,
    pub display_name: String,
    pub manufacturer: Metric<String>,
    pub model: Metric<String>,
    pub driver_version: Metric<String>,
    pub capacity_bytes: Metric<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareInventory {
    pub instance_id: InstanceId,
    pub collected_at: Timestamp,
    pub system: SystemInventory,
    pub resources: Metric<Snapshot<HardwareResource>>,
}

fn validate_text_metric(metric: &Metric<String>, field: &'static str) -> Result<(), PayloadError> {
    if let Some(value) = metric.value()
        && !valid_text(value, MAX_INVENTORY_TEXT_BYTES)
    {
        return Err(PayloadError::InvalidField(field));
    }

    Ok(())
}

impl ProtocolPayload for HardwareInventory {
    const KIND: MessageKind = MessageKind::Inventory;

    fn validate_payload(&self) -> Result<(), PayloadError> {
        if !valid_text(&self.system.architecture, 64) {
            return Err(PayloadError::InvalidField("system.architecture"));
        }

        for (metric, field) in [
            (&self.system.hostname, "system.hostname"),
            (&self.system.os_name, "system.os_name"),
            (&self.system.os_version, "system.os_version"),
            (&self.system.kernel_version, "system.kernel_version"),
            (&self.system.manufacturer, "system.manufacturer"),
            (&self.system.model, "system.model"),
        ] {
            validate_text_metric(metric, field)?;
        }

        for cores in [
            &self.system.physical_cpu_cores,
            &self.system.logical_cpu_cores,
        ] {
            if cores.value() == Some(&0) {
                return Err(PayloadError::InvalidField("system.cpu_cores"));
            }
        }

        if let Some(resources) = self.resources.value() {
            resources.validate(MAX_INVENTORY_RESOURCES, "resources", |item| {
                (item.kind, item.resource_id.clone())
            })?;

            for resource in &resources.items {
                if !valid_text(&resource.resource_id, 256) {
                    return Err(PayloadError::InvalidField("resource_id"));
                }

                if !valid_text(&resource.display_name, MAX_INVENTORY_TEXT_BYTES) {
                    return Err(PayloadError::InvalidField("display_name"));
                }

                validate_text_metric(&resource.manufacturer, "resource.manufacturer")?;

                validate_text_metric(&resource.model, "resource.model")?;

                validate_text_metric(&resource.driver_version, "resource.driver_version")?;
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

    fn inventory() -> HardwareInventory {
        HardwareInventory {
            instance_id: InstanceId::generate(),
            collected_at: Timestamp::now(),
            system: SystemInventory {
                hostname: missing(),
                os_family: OperatingSystemFamily::Linux,
                os_name: missing(),
                os_version: missing(),
                kernel_version: missing(),
                architecture: "x86_64".to_owned(),
                manufacturer: missing(),
                model: missing(),
                physical_cpu_cores: missing(),
                logical_cpu_cores: missing(),
                installed_memory_bytes: missing(),
            },
            resources: missing(),
        }
    }

    fn resource(id: &str) -> HardwareResource {
        HardwareResource {
            resource_id: id.to_owned(),
            kind: ResourceKind::Gpu,
            display_name: "Test GPU".to_owned(),
            manufacturer: missing(),
            model: missing(),
            driver_version: missing(),
            capacity_bytes: missing(),
        }
    }

    #[test]
    fn valid_inventory_is_accepted() {
        assert!(inventory().validate_payload().is_ok());
    }

    #[test]
    fn empty_architecture_is_rejected() {
        let mut value = inventory();
        value.system.architecture.clear();

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn zero_cpu_count_is_rejected() {
        let mut value = inventory();
        value.system.logical_cpu_cores = Metric::available(0, Timestamp::now());

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn duplicate_resources_are_rejected() {
        let mut value = inventory();

        value.resources = Metric::available(
            Snapshot {
                completeness: SnapshotCompleteness::Complete,
                items: vec![resource("gpu0"), resource("gpu0")],
            },
            Timestamp::now(),
        );

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn empty_resource_id_is_rejected() {
        let mut value = inventory();

        value.resources = Metric::available(
            Snapshot {
                completeness: SnapshotCompleteness::Complete,
                items: vec![resource("")],
            },
            Timestamp::now(),
        );

        assert!(value.validate_payload().is_err());
    }

    #[test]
    fn inventory_roundtrip() {
        let original = inventory();
        let json = serde_json::to_string(&original).unwrap();

        let decoded: HardwareInventory = serde_json::from_str(&json).unwrap();

        assert_eq!(original, decoded);
        assert!(decoded.validate_payload().is_ok());
    }
}
