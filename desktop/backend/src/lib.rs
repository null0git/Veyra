pub mod automation;
pub mod device_manager;
pub mod diagnostics;
pub mod haptics;
pub mod integrations;
pub mod networking;
pub mod profile_manager;
pub mod protocol;
pub mod virtual_controller;

pub use device_manager::{ConnectionTransport, ConnectedDevice, DeviceManager};
pub use protocol::{InputPacket, RumblePacket, PROTOCOL_VERSION, PACKET_SIZE_BYTES};
pub use virtual_controller::{
    ControllerProfileKind, MockVirtualBackend, VirtualControllerBackend, VirtualControllerPool,
};
