# plato-fleet

Fleet discovery and resource management for the Plato multi-device AI system.

ESP32s, Jetsons, desktops, and cloud instances discover each other and share resources. A Jetson sees its connected ESP32s as "rooms" with sensor capabilities.

## Features

- **FleetNode**: Represents a device in the fleet with capabilities, status, and metadata
- **DeviceType**: ESP32, Jetson, Desktop, Server, Cloud, DGX
- **FleetRegistry**: Tracks all known nodes, capabilities, and status
- **NodeCapability**: What a node can do (sensors, compute, storage, models)
- **ResourceMap**: Distributed resource tracking
- **FleetTopology**: Star, Mesh, Hierarchical topology detection
- **DiscoveryProtocol**: mDNS-like discovery simulation

## Usage

```rust
use plato_fleet::*;

let local = FleetNode::new("jetson-1", DeviceType::Jetson, "Jetson Hub");
let mut fleet = Fleet::new(local);

let esp = FleetNode::new("esp-kitchen", DeviceType::ESP32, "Kitchen")
    .with_capabilities(NodeCapability {
        sensor_types: vec!["temperature".into(), "motion".into()],
        ..Default::default()
    });
fleet.register(esp);

// Discover nodes
let nodes = fleet.discover();

// Find best node for a task
let best = fleet.best_node_for("run inference");

// View ESP32s as rooms
let rooms = fleet.as_rooms("jetson-1");

// Resource summary
let summary = fleet.resource_summary();
```
