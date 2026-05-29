use crate::types::*;
use std::collections::HashMap;

/// mDNS-like discovery protocol simulation
pub struct DiscoveryProtocol;

impl DiscoveryProtocol {
    /// Simulate nodes announcing themselves on the network
    pub fn announce(nodes: &[FleetNode]) -> Vec<DiscoveryAnnouncement> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        nodes
            .iter()
            .map(|n| DiscoveryAnnouncement {
                node: n.clone(),
                timestamp: now,
            })
            .collect()
    }
}

use std::time::SystemTime;
use std::time::UNIX_EPOCH;

pub struct Fleet {
    local_node: FleetNode,
    registry: HashMap<String, FleetNode>,
}

impl Fleet {
    pub fn new(local_node: FleetNode) -> Self {
        let mut registry = HashMap::new();
        registry.insert(local_node.id.clone(), local_node.clone());
        Self {
            local_node,
            registry,
        }
    }

    /// Simulated mDNS discovery — returns currently registered online nodes
    pub fn discover(&self) -> Vec<FleetNode> {
        self.registry
            .values()
            .filter(|n| n.id != self.local_node.id && n.is_online())
            .cloned()
            .collect()
    }

    pub fn register(&mut self, node: FleetNode) {
        self.registry.insert(node.id.clone(), node);
    }

    pub fn unregister(&mut self, node_id: &str) {
        self.registry.remove(node_id);
    }

    pub fn capabilities(&self, node_id: &str) -> Vec<NodeCapability> {
        self.registry
            .get(node_id)
            .map(|n| vec![n.capabilities.clone()])
            .unwrap_or_default()
    }

    /// Find the best node for a given task description
    pub fn best_node_for(&self, task: &str) -> Option<FleetNode> {
        let task_lower = task.to_lowercase();
        let candidates: Vec<&FleetNode> = self
            .registry
            .values()
            .filter(|n| n.is_online() && n.id != self.local_node.id)
            .collect();

        if candidates.is_empty() {
            return None;
        }

        // Score each candidate
        let best = candidates
            .into_iter()
            .max_by(|a, b| {
                self.score_for_task(a, &task_lower).cmp(&self.score_for_task(b, &task_lower))
            })?;

        // Only return if score > 0
        if self.score_for_task(best, &task_lower) > 0 {
            Some(best.clone())
        } else {
            None
        }
    }

    fn score_for_task(&self, node: &FleetNode, task: &str) -> u32 {
        let mut score = 0u32;

        // GPU / inference tasks
        if task.contains("infer") || task.contains("model") || task.contains("gpu") || task.contains("ai") || task.contains("compute") {
            score += node.capabilities.compute_gpu * 10;
            score += node.capabilities.compute_cpu;
            if !node.capabilities.models_loaded.is_empty() {
                score += 50;
            }
        }

        // Sensor tasks
        if task.contains("sensor") || task.contains("temperature") || task.contains("motion") || task.contains("detect") {
            score += node.capabilities.sensor_types.len() as u32 * 30;
            score += node.capabilities.sensory_modules.len() as u32 * 20;
            // ESP32s get strong bonus for sensor tasks
            if node.device_type == DeviceType::ESP32 {
                score += 100;
            }
        }

        // Storage tasks
        if task.contains("storage") || task.contains("store") || task.contains("data") {
            score += (node.capabilities.storage_mb / 1024) as u32;
        }

        // General compute
        if task.contains("cpu") || task.contains("process") {
            score += node.capabilities.compute_cpu * 5;
        }

        // If nothing specific matched, give a baseline score based on resources
        if score == 0 {
            score += node.capabilities.compute_cpu + node.capabilities.compute_gpu;
        }

        score
    }

    /// View ESP32 nodes as "rooms" from the perspective of a given node (typically a Jetson)
    pub fn as_rooms(&self, node_id: &str) -> Vec<RoomDescriptor> {
        let _node = match self.registry.get(node_id) {
            Some(n) => n,
            None => return vec![],
        };

        self.registry
            .values()
            .filter(|n| n.device_type == DeviceType::ESP32 && n.is_online())
            .map(|esp| {
                let name = format!("ESP32 {}", esp.name);
                let objects: Vec<String> = esp
                    .capabilities
                    .sensor_types
                    .iter()
                    .chain(esp.capabilities.sensory_modules.iter())
                    .cloned()
                    .collect();
                RoomDescriptor {
                    node_id: esp.id.clone(),
                    name,
                    exits: vec!["corridor".to_string()],
                    objects,
                    description: format!("Room served by {} at {}", esp.name, esp.address),
                }
            })
            .collect()
    }

    pub fn resource_summary(&self) -> ResourceSummary {
        let nodes: Vec<&FleetNode> = self.registry.values().collect();
        let online_count = nodes.iter().filter(|n| n.is_online()).count();
        ResourceSummary {
            total_nodes: nodes.len(),
            total_gpu: nodes.iter().map(|n| n.capabilities.compute_gpu).sum(),
            total_cpu: nodes.iter().map(|n| n.capabilities.compute_cpu).sum(),
            total_memory: nodes.iter().map(|n| n.capabilities.memory_mb).sum(),
            total_storage: nodes.iter().map(|n| n.capabilities.storage_mb).sum(),
            total_sensors: nodes.iter().map(|n| n.capabilities.sensor_types.len()).sum(),
            online_count,
        }
    }

    pub fn topology(&self) -> FleetTopology {
        let nodes: Vec<&FleetNode> = self.registry.values().collect();
        let device_types: std::collections::HashSet<DeviceType> =
            nodes.iter().map(|n| n.device_type).collect();

        // Hierarchical: DGX -> Jetsons -> ESP32s
        if device_types.contains(&DeviceType::DGX)
            && device_types.contains(&DeviceType::Jetson)
            && device_types.contains(&DeviceType::ESP32)
        {
            return FleetTopology::Hierarchical;
        }

        // Star: one Jetson hub + ESP32 spokes
        let jetson_count = nodes.iter().filter(|n| n.device_type == DeviceType::Jetson).count();
        let esp_count = nodes.iter().filter(|n| n.device_type == DeviceType::ESP32).count();

        if jetson_count == 1 && esp_count > 0 && device_types.len() <= 3 {
            return FleetTopology::Star;
        }

        // Mesh: multiple homogeneous nodes
        if device_types.len() == 1 && nodes.len() > 1 {
            return FleetTopology::Mesh;
        }

        FleetTopology::Unknown
    }

    pub fn local_node(&self) -> &FleetNode {
        &self.local_node
    }

    pub fn get_node(&self, node_id: &str) -> Option<&FleetNode> {
        self.registry.get(node_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_jetson() -> FleetNode {
        FleetNode::new("jetson-1", DeviceType::Jetson, "Jetson Hub")
            .with_address("192.168.1.10:8888")
            .with_capabilities(NodeCapability {
                compute_gpu: 1,
                compute_cpu: 6,
                memory_mb: 8192,
                storage_mb: 128000,
                models_loaded: vec!["llama-7b".into(), "whisper".into()],
                sensory_modules: vec!["vision".into()],
                ..Default::default()
            })
    }

    fn make_esp32(name: &str, id: &str) -> FleetNode {
        FleetNode::new(id, DeviceType::ESP32, name)
            .with_address("192.168.1.20:80")
            .with_capabilities(NodeCapability {
                sensor_types: vec!["temperature".into(), "motion".into(), "humidity".into()],
                compute_cpu: 2,
                memory_mb: 520,
                storage_mb: 4096,
                ..Default::default()
            })
    }

    fn make_dgx() -> FleetNode {
        FleetNode::new("dgx-1", DeviceType::DGX, "DGX Server")
            .with_address("10.0.0.1:8888")
            .with_capabilities(NodeCapability {
                compute_gpu: 8,
                compute_cpu: 128,
                memory_mb: 512000,
                storage_mb: 30000000,
                models_loaded: vec!["gpt-4".into(), "dalle-3".into(), "llama-70b".into()],
                ..Default::default()
            })
    }

    #[test]
    fn test_register_adds_node() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        let esp = make_esp32("Kitchen", "esp-kitchen");
        fleet.register(esp);
        assert!(fleet.get_node("esp-kitchen").is_some());
    }

    #[test]
    fn test_unregister_removes_node() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        let esp = make_esp32("Kitchen", "esp-kitchen");
        fleet.register(esp.clone());
        fleet.unregister("esp-kitchen");
        assert!(fleet.get_node("esp-kitchen").is_none());
    }

    #[test]
    fn test_discover_returns_registered_nodes() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        let esp = make_esp32("Kitchen", "esp-kitchen");
        fleet.register(esp);
        let discovered = fleet.discover();
        assert_eq!(discovered.len(), 1);
        assert_eq!(discovered[0].id, "esp-kitchen");
    }

    #[test]
    fn test_capabilities_returns_correct() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        let esp = make_esp32("Kitchen", "esp-kitchen");
        fleet.register(esp);
        let caps = fleet.capabilities("esp-kitchen");
        assert_eq!(caps.len(), 1);
        assert_eq!(caps[0].sensor_types.len(), 3);
    }

    #[test]
    fn test_best_node_for_gpu_inference() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        fleet.register(make_dgx());
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        let best = fleet.best_node_for("run inference on llama model").unwrap();
        assert_eq!(best.device_type, DeviceType::DGX);
    }

    #[test]
    fn test_best_node_for_sensor_task() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        fleet.register(make_dgx());
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        let best = fleet.best_node_for("read temperature sensor").unwrap();
        assert_eq!(best.device_type, DeviceType::ESP32);
    }

    #[test]
    fn test_as_rooms_converts_esp32s() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        fleet.register(make_esp32("Bedroom", "esp-bedroom"));
        let rooms = fleet.as_rooms("jetson-1");
        assert_eq!(rooms.len(), 2);
        assert!(rooms.iter().any(|r| r.name.contains("Kitchen")));
        assert!(rooms.iter().any(|r| r.name.contains("Bedroom")));
        // Check objects include sensors
        let kitchen = rooms.iter().find(|r| r.node_id == "esp-kitchen").unwrap();
        assert!(kitchen.objects.contains(&"temperature".to_string()));
    }

    #[test]
    fn test_resource_summary_aggregates() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        fleet.register(make_dgx());
        let summary = fleet.resource_summary();
        assert_eq!(summary.total_nodes, 3); // jetson + esp + dgx
        assert_eq!(summary.total_gpu, 9); // 1 + 0 + 8
        assert_eq!(summary.online_count, 3);
        assert_eq!(summary.total_sensors, 3); // esp has 3 sensor types
    }

    #[test]
    fn test_topology_star_pattern() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        fleet.register(make_esp32("Bedroom", "esp-bedroom"));
        assert_eq!(fleet.topology(), FleetTopology::Star);
    }

    #[test]
    fn test_offline_nodes_excluded_from_best_node() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        let offline_esp = make_esp32("Kitchen", "esp-kitchen").with_status(NodeStatus::Offline);
        fleet.register(offline_esp);
        let best = fleet.best_node_for("read temperature sensor");
        assert!(best.is_none());
    }

    #[test]
    fn test_multiple_nodes_same_type() {
        let local = make_jetson();
        let mut fleet = Fleet::new(local);
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        fleet.register(make_esp32("Bedroom", "esp-bedroom"));
        fleet.register(make_esp32("Bathroom", "esp-bathroom"));
        assert_eq!(fleet.discover().len(), 3);
        let summary = fleet.resource_summary();
        assert_eq!(summary.total_nodes, 4);
        assert_eq!(summary.total_sensors, 9); // 3 ESPs * 3 sensors each
    }

    #[test]
    fn test_empty_fleet_no_results() {
        let local = make_jetson();
        let fleet = Fleet::new(local);
        assert_eq!(fleet.discover().len(), 0);
        assert!(fleet.best_node_for("anything").is_none());
        let summary = fleet.resource_summary();
        assert_eq!(summary.total_nodes, 1); // just the local node
    }

    #[test]
    fn test_topology_hierarchical() {
        let local = make_dgx();
        let mut fleet = Fleet::new(local);
        let jetson = make_jetson();
        fleet.register(jetson);
        fleet.register(make_esp32("Kitchen", "esp-kitchen"));
        assert_eq!(fleet.topology(), FleetTopology::Hierarchical);
    }

    #[test]
    fn test_topology_mesh() {
        let n1 = FleetNode::new("server-1", DeviceType::Server, "Server A");
        let mut fleet = Fleet::new(n1);
        let n2 = FleetNode::new("server-2", DeviceType::Server, "Server B");
        fleet.register(n2);
        assert_eq!(fleet.topology(), FleetTopology::Mesh);
    }
}
