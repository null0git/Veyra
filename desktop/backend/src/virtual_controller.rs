use crate::protocol::InputPacket;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;
use tracing::{info, warn};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ControllerProfileKind {
    Xbox360XInput,
    GenericHid,
    DirectInput,
    DualShock4,
    DualSense,
}

#[derive(Debug, Clone, Serialize)]
pub struct SlotSnapshot {
    pub slot: u8,
    pub kind: ControllerProfileKind,
    pub last_sequence: u32,
    pub packets_received: u64,
    pub stale_released: bool,
    pub has_imu: bool,
    pub mode_id: u16,
    pub buttons: u32,
    pub left_stick_x: i16,
    pub left_stick_y: i16,
    pub right_stick_x: i16,
    pub right_stick_y: i16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub gyro_x: i16,
    pub gyro_y: i16,
    pub gyro_z: i16,
    pub accel_x: i16,
    pub accel_y: i16,
    pub ms_since_update: u64,
}

#[derive(Debug, Error)]
pub enum DriverError {
    #[error("invalid player slot {0}; expected 1..=8")]
    InvalidSlot(u8),
    #[error("slot {0} is not attached")]
    NotAttached(u8),
    #[error("driver backend error: {0}")]
    Backend(String),
}

pub trait VirtualControllerBackend: Send + Sync {
    fn backend_name(&self) -> &'static str;
    fn attach_slot(&self, slot: u8, kind: ControllerProfileKind) -> Result<(), DriverError>;
    fn detach_slot(&self, slot: u8) -> Result<(), DriverError>;
    fn submit_state(&self, slot: u8, state: &InputPacket) -> Result<(), DriverError>;
}

#[derive(Default)]
pub struct MockVirtualBackend {
    last_states: std::sync::Mutex<HashMap<u8, InputPacket>>,
}

impl MockVirtualBackend {
    pub fn last_state(&self, slot: u8) -> Option<InputPacket> {
        self.last_states.lock().ok()?.get(&slot).copied()
    }
}

impl VirtualControllerBackend for MockVirtualBackend {
    fn backend_name(&self) -> &'static str {
        "veyra-software-bridge"
    }

    fn attach_slot(&self, slot: u8, kind: ControllerProfileKind) -> Result<(), DriverError> {
        if !(1..=8).contains(&slot) {
            return Err(DriverError::InvalidSlot(slot));
        }
        info!("Attached slot P{} ({:?}) via {}", slot, kind, self.backend_name());
        if let Ok(mut map) = self.last_states.lock() {
            map.insert(slot, InputPacket::neutral(slot));
        }
        Ok(())
    }

    fn detach_slot(&self, slot: u8) -> Result<(), DriverError> {
        if let Ok(mut map) = self.last_states.lock() {
            map.remove(&slot);
        }
        Ok(())
    }

    fn submit_state(&self, slot: u8, state: &InputPacket) -> Result<(), DriverError> {
        if let Ok(mut map) = self.last_states.lock() {
            map.insert(slot, *state);
        }
        Ok(())
    }
}

pub struct SlotEntry {
    pub kind: ControllerProfileKind,
    pub last_sequence: u32,
    pub packets_received: u64,
    pub last_packet: InputPacket,
    pub last_update: Instant,
    pub stale_released: bool,
}

pub struct VirtualControllerPool {
    backend: Arc<dyn VirtualControllerBackend>,
    max_slots: u8,
    slots: HashMap<u8, SlotEntry>,
}

impl VirtualControllerPool {
    pub fn new(backend: Arc<dyn VirtualControllerBackend>, max_slots: u8) -> Self {
        Self {
            backend,
            max_slots: max_slots.clamp(1, 8),
            slots: HashMap::new(),
        }
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend.backend_name()
    }

    pub fn attach(&mut self, slot: u8, kind: ControllerProfileKind) -> Result<(), DriverError> {
        if slot == 0 || slot > self.max_slots {
            return Err(DriverError::InvalidSlot(slot));
        }
        let effective_kind = if slot > 4 && kind == ControllerProfileKind::Xbox360XInput {
            warn!("Slot P{} exceeds 4-slot XInput limit; promoting to GenericHid.", slot);
            ControllerProfileKind::GenericHid
        } else {
            kind
        };
        self.backend.attach_slot(slot, effective_kind)?;
        self.slots.insert(
            slot,
            SlotEntry {
                kind: effective_kind,
                last_sequence: 0,
                packets_received: 0,
                last_packet: InputPacket::neutral(slot),
                last_update: Instant::now(),
                stale_released: true,
            },
        );
        Ok(())
    }

    pub fn detach(&mut self, slot: u8) {
        if self.slots.remove(&slot).is_some() {
            let _ = self.backend.detach_slot(slot);
            info!("Detached virtual slot P{}", slot);
        }
    }

    pub fn apply_input(&mut self, packet: &InputPacket) -> Result<bool, DriverError> {
        let slot = packet.player_slot;
        let entry = self.slots.get_mut(&slot).ok_or(DriverError::NotAttached(slot))?;
        if entry.last_sequence != 0 && packet.sequence <= entry.last_sequence {
            return Ok(false);
        }
        entry.last_sequence = packet.sequence;
        entry.packets_received += 1;
        entry.last_packet = *packet;
        entry.last_update = Instant::now();
        entry.stale_released = false;
        self.backend.submit_state(slot, packet)?;
        Ok(true)
    }

    /// Injects synthetic macro/replay state directly without sequence rejection.
    pub fn inject_override(&mut self, packet: &InputPacket) -> Result<(), DriverError> {
        let slot = packet.player_slot;
        if !self.slots.contains_key(&slot) {
            self.attach(slot, ControllerProfileKind::Xbox360XInput)?;
        }
        if let Some(entry) = self.slots.get_mut(&slot) {
            entry.last_packet = *packet;
            entry.last_update = Instant::now();
            entry.stale_released = false;
            self.backend.submit_state(slot, packet)?;
        }
        Ok(())
    }

    pub fn snapshot_slot(&self, slot: u8) -> Option<SlotSnapshot> {
        let entry = self.slots.get(&slot)?;
        let p = entry.last_packet;
        Some(SlotSnapshot {
            slot,
            kind: entry.kind,
            last_sequence: entry.last_sequence,
            packets_received: entry.packets_received,
            stale_released: entry.stale_released,
            has_imu: p.has_imu,
            mode_id: p.mode_id,
            buttons: p.buttons,
            left_stick_x: p.left_stick_x,
            left_stick_y: p.left_stick_y,
            right_stick_x: p.right_stick_x,
            right_stick_y: p.right_stick_y,
            left_trigger: p.left_trigger,
            right_trigger: p.right_trigger,
            gyro_x: p.gyro_x,
            gyro_y: p.gyro_y,
            gyro_z: p.gyro_z,
            accel_x: p.accel_x,
            accel_y: p.accel_y,
            ms_since_update: entry.last_update.elapsed().as_millis() as u64,
        })
    }

    pub fn release_stale_inputs(&mut self, timeout: Duration) -> Vec<u8> {
        let now = Instant::now();
        let mut released = Vec::new();
        for (&slot, entry) in self.slots.iter_mut() {
            if !entry.stale_released && now.duration_since(entry.last_update) > timeout {
                let neutral = InputPacket::neutral(slot);
                let _ = self.backend.submit_state(slot, &neutral);
                entry.last_packet = neutral;
                entry.stale_released = true;
                released.push(slot);
            }
        }
        released
    }
}
