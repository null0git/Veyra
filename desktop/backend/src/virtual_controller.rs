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

#[derive(Debug, Error)]
pub enum DriverError {
    #[error("invalid player slot {0}; expected 1..=8")]
    InvalidSlot(u8),
    #[error("slot {0} is not attached")]
    NotAttached(u8),
    #[error("driver backend error: {0}")]
    Backend(String),
}

/// Core abstraction decoupling Veyra networking from specific Windows drivers
/// (Windows VHF, ViGEmBus-compatible driver, or custom virtual HID).
pub trait VirtualControllerBackend: Send + Sync {
    fn backend_name(&self) -> &'static str;
    fn attach_slot(&self, slot: u8, kind: ControllerProfileKind) -> Result<(), DriverError>;
    fn detach_slot(&self, slot: u8) -> Result<(), DriverError>;
    fn submit_state(&self, slot: u8, state: &InputPacket) -> Result<(), DriverError>;
}

/// Cross-platform in-memory backend used for CI tests, development on Linux/macOS,
/// and the live diagnostic tester when no kernel driver is installed yet.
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
        "veyra-mock-hid"
    }

    fn attach_slot(&self, slot: u8, kind: ControllerProfileKind) -> Result<(), DriverError> {
        if !(1..=8).contains(&slot) {
            return Err(DriverError::InvalidSlot(slot));
        }
        info!("Attached virtual slot P{} ({:?}) via {}", slot, kind, self.backend_name());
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
    pub last_update: Instant,
    pub stale_released: bool,
}

/// Manages up to 8 independent Windows virtual controller slots.
/// Note: traditional XInput exposes 4 slots; slots 5–8 should bind via Generic HID / VHF.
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
                last_update: Instant::now(),
                stale_released: true,
            },
        );
        Ok(())
    }

    pub fn apply_input(&mut self, packet: &InputPacket) -> Result<bool, DriverError> {
        let slot = packet.player_slot;
        let entry = self.slots.get_mut(&slot).ok_or(DriverError::NotAttached(slot))?;
        // Reject out-of-order / stale UDP datagrams
        if entry.last_sequence != 0 && packet.sequence <= entry.last_sequence {
            return Ok(false);
        }
        entry.last_sequence = packet.sequence;
        entry.last_update = Instant::now();
        entry.stale_released = false;
        self.backend.submit_state(slot, packet)?;
        Ok(true)
    }

    /// Safety watchdog: releases all held buttons & axes if a phone stops transmitting.
    pub fn release_stale_inputs(&mut self, timeout: Duration) -> Vec<u8> {
        let now = Instant::now();
        let mut released = Vec::new();
        for (&slot, entry) in self.slots.iter_mut() {
            if !entry.stale_released && now.duration_since(entry.last_update) > timeout {
                let neutral = InputPacket::neutral(slot);
                let _ = self.backend.submit_state(slot, &neutral);
                entry.stale_released = true;
                released.push(slot);
            }
        }
        released
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::buttons;

    #[test]
    fn releases_stuck_inputs_after_timeout() {
        let backend = Arc::new(MockVirtualBackend::default());
        let mut pool = VirtualControllerPool::new(backend.clone(), 8);
        pool.attach(1, ControllerProfileKind::Xbox360XInput).unwrap();

        let held = InputPacket {
            player_slot: 1,
            sequence: 10,
            buttons: buttons::SOUTH_A,
            right_trigger: 255,
            ..InputPacket::default()
        };
        pool.apply_input(&held).unwrap();
        assert_eq!(backend.last_state(1).unwrap().right_trigger, 255);

        let released = pool.release_stale_inputs(Duration::from_nanos(0));
        assert_eq!(released, vec![1]);
        assert_eq!(backend.last_state(1).unwrap().right_trigger, 0);
        assert_eq!(backend.last_state(1).unwrap().buttons, 0);
    }

    #[test]
    fn promotes_slots_above_four_to_generic_hid() {
        let backend = Arc::new(MockVirtualBackend::default());
        let mut pool = VirtualControllerPool::new(backend, 8);
        pool.attach(5, ControllerProfileKind::Xbox360XInput).unwrap();
        assert_eq!(pool.slots[&5].kind, ControllerProfileKind::GenericHid);
    }
}
