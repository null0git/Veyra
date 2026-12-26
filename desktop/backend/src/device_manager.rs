use crate::protocol::mode_name_from_id;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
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
    pub mode_pushed: bool,
    pub approved: bool,
    pub udp_addr: Option<String>,
}

pub fn local_ipv4_addresses() -> Vec<String> {
    let mut ips = Vec::new();
    for probe in ["8.8.8.8:80", "1.1.1.1:80", "192.168.1.1:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe).is_ok() {
                if let Ok(local) = sock.local_addr() {
                    let ip = local.ip();
                    if ip.is_ipv4() && !ip.is_loopback() {
                        let s = ip.to_string();
                        if !ips.contains(&s) {
                            ips.push(s);
                        }
                    }
                }
            }
        }
    }
    ips
}

pub struct DeviceManager {
    pairing_pin: String,
    max_wifi_clients: usize,
    devices: HashMap<Uuid, ConnectedDevice>,
    udp_addrs: HashMap<u8, SocketAddr>,
}

impl DeviceManager {
    pub fn new(max_wifi_clients: usize) -> Self {
        let mut rng = rand::thread_rng();
        let pin = format!("{:06}", rng.gen_range(100_000..=999_999));
        Self {
            pairing_pin: pin,
            max_wifi_clients: max_wifi_clients.clamp(1, 8),
            devices: HashMap::new(),
            udp_addrs: HashMap::new(),
        }
    }

    pub fn pairing_pin(&self) -> &str {
        &self.pairing_pin
    }

    pub fn regenerate_pin(&mut self) -> String {
        let mut rng = rand::thread_rng();
        self.pairing_pin = format!("{:06}", rng.gen_range(100_000..=999_999));
        self.pairing_pin.clone()
    }

    pub fn active_count(&self) -> usize {
        self.devices.len()
    }

    pub fn count_by_transport(&self, transport: ConnectionTransport) -> usize {
        self.devices.values().filter(|d| d.transport == transport).count()
    }

    pub fn next_free_slot(&self) -> Option<u8> {
        (1..=8u8).find(|slot| !self.devices.values().any(|d| d.player_slot == *slot))
    }

    pub fn list_devices(&self) -> Vec<ConnectedDevice> {
        let mut list: Vec<ConnectedDevice> = self.devices.values().cloned().collect();
        list.sort_by_key(|d| d.player_slot);
        list
    }

    pub fn device_by_slot(&self, slot: u8) -> Option<ConnectedDevice> {
        self.devices.values().find(|d| d.player_slot == slot).cloned()
    }

    pub fn set_mode_for_slot(&mut self, slot: u8, mode: String) {
        if let Some(dev) = self.devices.values_mut().find(|d| d.player_slot == slot) {
            dev.active_mode = mode;
            dev.mode_pushed = true;
        }
    }

    pub fn set_mode_all(&mut self, mode: &str) {
        for dev in self.devices.values_mut() {
            dev.active_mode = mode.to_string();
            dev.mode_pushed = true;
        }
    }

    pub fn pair_device(
        &mut self,
        display_name: String,
        pin: &str,
        transport: ConnectionTransport,
    ) -> Result<ConnectedDevice, &'static str> {
        if pin.trim() != self.pairing_pin {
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
        let token: u32 = rand::thread_rng().gen_range(1..=u32::MAX);
        let safe_name = if display_name.trim().is_empty() {
            format!("Android P{slot}")
        } else {
            display_name.trim().chars().take(40).collect()
        };
        let device = ConnectedDevice {
            device_id: Uuid::new_v4(),
            display_name: safe_name,
            player_slot: slot,
            session_token: token,
            transport,
            battery_percent: 100,
            active_mode: "gamepad".to_string(),
            mode_pushed: false,
            approved: true,
            udp_addr: None,
        };
        self.devices.insert(device.device_id, device.clone());
        Ok(device)
    }

    pub fn disconnect_slot(&mut self, slot: u8) -> Option<ConnectedDevice> {
        self.udp_addrs.remove(&slot);
        let key = self
            .devices
            .iter()
            .find(|(_, d)| d.player_slot == slot)
            .map(|(k, _)| *k)?;
        self.devices.remove(&key)
    }

    pub fn record_udp_activity(&mut self, slot: u8, addr: SocketAddr, mode_id: u16) {
        self.udp_addrs.insert(slot, addr);
        if let Some(dev) = self.devices.values_mut().find(|d| d.player_slot == slot) {
            dev.udp_addr = Some(addr.to_string());
            let incoming = mode_name_from_id(mode_id);
            if !dev.mode_pushed {
                dev.active_mode = incoming.to_string();
            } else if dev.active_mode == incoming {
                dev.mode_pushed = false;
            }
        }
    }

    pub fn record_udp_addr(&mut self, slot: u8, addr: SocketAddr) {
        self.udp_addrs.insert(slot, addr);
        if let Some(dev) = self.devices.values_mut().find(|d| d.player_slot == slot) {
            dev.udp_addr = Some(addr.to_string());
        }
    }

    pub fn udp_addr_for_slot(&self, slot: u8) -> Option<SocketAddr> {
        self.udp_addrs.get(&slot).copied()
    }

    pub fn validate_session(&self, slot: u8, session_token: u32) -> bool {
        session_token != 0
            && self
                .devices
                .values()
                .any(|d| d.approved && d.player_slot == slot && d.session_token == session_token)
    }
}
