pub mod automation;
pub mod bluetooth;
pub mod calibration;
pub mod device_manager;
pub mod diagnostics;
pub mod haptics;
pub mod integrations;
pub mod networking;
pub mod profile_manager;
pub mod protocol;
pub mod recorder;
pub mod storage;
pub mod theme_manager;
pub mod vigem_backend;
pub mod virtual_controller;

pub use calibration::{AccessibilityConfig, GyroCalibration, SlotCalibration, StickCalibration};
pub use device_manager::{local_ipv4_addresses, ConnectedDevice, ConnectionTransport, DeviceManager};
pub use diagnostics::{DiagnosticsTracker, SlotDiagnostics};
pub use networking::{ServerConfig, ServerHandle, VeyraServer};
pub use protocol::{
    mode_id_from_name, mode_name_from_id, HeartbeatPacket, InputPacket, RumblePacket,
    DISCOVERY_QUERY, HEARTBEAT_SIZE_BYTES, PACKET_SIZE_BYTES, PROTOCOL_VERSION, RUMBLE_SIZE_BYTES,
};
pub use vigem_backend::create_default_backend;
pub use virtual_controller::{
    ControllerProfileKind, MockVirtualBackend, SlotSnapshot, VirtualControllerBackend,
    VirtualControllerPool,
};
