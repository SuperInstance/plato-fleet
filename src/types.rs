use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeviceType {
    ESP32,
    Jetson,
    Desktop,
    Server,
    Cloud,
    DGX,
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceType::ESP32 => write!(f, "ESP32"),
            DeviceType::Jetson => write!(f, "Jetson"),
            DeviceType::Desktop => write!(f, "Desktop"),
            DeviceType::Server => write!(f, "Server"),
            DeviceType::Cloud => write!(f, "Cloud"),
            DeviceType::DGX => write!(f, "DGX"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeStatus {
    Online,
    Offline,
    Busy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeCapability {
    pub sensor_types: Vec<String>,
    pub compute_gpu: u32,
    pub compute_cpu: u32,
    pub memory_mb: u64,
    pub storage_mb: u64,
    pub models_loaded: Vec<String>,
    pub sensory_modules: Vec<String>,
}

impl Default for NodeCapability {
    fn default() -> Self {
        Self {
            sensor_types: vec![],
            compute_gpu: 0,
            compute_cpu: 0,
            memory_mb: 0,
            storage_mb: 0,
            models_loaded: vec![],
            sensory_modules: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetNode {
    pub id: String,
    pub device_type: DeviceType,
    pub name: String,
    pub address: String,
    pub capabilities: NodeCapability,
    pub status: NodeStatus,
    pub last_seen: u64,
}

impl FleetNode {
    pub fn new(id: impl Into<String>, device_type: DeviceType, name: impl Into<String>) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            id: id.into(),
            device_type,
            name: name.into(),
            address: String::new(),
            capabilities: NodeCapability::default(),
            status: NodeStatus::Online,
            last_seen: now,
        }
        .with_address("0.0.0.0:0")
    }

    pub fn with_address(mut self, addr: impl Into<String>) -> Self {
        self.address = addr.into();
        self
    }

    pub fn with_capabilities(mut self, caps: NodeCapability) -> Self {
        self.capabilities = caps;
        self
    }

    pub fn with_status(mut self, status: NodeStatus) -> Self {
        self.status = status;
        self
    }

    pub fn is_online(&self) -> bool {
        matches!(self.status, NodeStatus::Online | NodeStatus::Busy)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomDescriptor {
    pub node_id: String,
    pub name: String,
    pub exits: Vec<String>,
    pub objects: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSummary {
    pub total_nodes: usize,
    pub total_gpu: u32,
    pub total_cpu: u32,
    pub total_memory: u64,
    pub total_storage: u64,
    pub total_sensors: usize,
    pub online_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FleetTopology {
    Star,
    Mesh,
    Hierarchical,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryAnnouncement {
    pub node: FleetNode,
    pub timestamp: u64,
}
