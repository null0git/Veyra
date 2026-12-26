use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionTransport {
    Wifi,
    Hotspot,
    Bluetooth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectedDevice {
    pub device_id: Uuid,
    pub display_name: String,
    pub player_slot: u8,
    pub session_token: u32,
    pub transport: ConnectionTransport,
    pub battery_percent: u8,
    pub active_mode: String,
    pub approved: bool,
}

pub struct DeviceManager {
    pairing_pin: String,
    max_wifi_clients: usize,
    devices: HashMap<Uuid, ConnectedDevice>,
}

impl DeviceManager {
    pub fn new(max_wifi_clients: usize) -> Self {
        let mut rng = rand::thread_rng();
        let pin = format!("{:06}", rng.gen_range(100_000..=999_999));
        Self {
            pairing_pin: pin,
            max_wifi_clients: max_wifi_clients.clamp(1, 8),
            devices: HashMap::new(),
        }
    }

    pub fn pairing_pin(&self) -> &str {
        &self.pairing_pin
    }

    pub fn count_by_transport(&self, transport: ConnectionTransport) -> usize {
        self.devices.values().filter(|d| d.transport == transport).count()
    }

    pub fn next_free_slot(&self) -> Option<u8> {
        (1..=8u8).find(|slot| !self.devices.values().any(|d| d.player_slot == *slot))
    }

    pub fn pair_device(
        &mut self,
        display_name: String,
        pin: &str,
        transport: ConnectionTransport,
    ) -> Result<ConnectedDevice, &'static str> {
        if pin != self.pairing_pin {
            return Err("invalid pairing PIN");
        }
        if transport == ConnectionTransport::Bluetooth
            && self.count_by_transport(ConnectionTransport::Bluetooth) >= 1
        {
            return Err("Bluetooth supports 1 active controller");
        }
        if matches!(transport, ConnectionTransport::Wifi | ConnectionTransport::Hotspot)
            && (self.count_by_transport(ConnectionTransport::Wifi)
                + self.count_by_transport(ConnectionTransport::Hotspot))
                >= self.max_wifi_clients
        {
            return Err("Wi-Fi/Hotspot client limit (8) reached");
        }
        let slot = self.next_free_slot().ok_or("all 8 player slots occupied")?;
        let token: u32 = rand::thread_rng().gen();
        let device = ConnectedDevice {
            device_id: Uuid::new_v4(),
            display_name,
            player_slot: slot,
            session_token: token,
            transport,
            battery_percent: 100,
            active_mode: "gamepad".to_string(),
            approved: true,
        };
        self.devices.insert(device.device_id, device.clone());
        Ok(device)
    }

    pub fn validate_session(&self, slot: u8, session_token: u32) -> bool {
        self.devices
            .values()
            .any(|d| d.approved && d.player_slot == slot && d.session_token == session_token)
    }
}
