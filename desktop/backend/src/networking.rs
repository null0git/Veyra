use crate::calibration::CalibrationStore;
use crate::device_manager::{ConnectionTransport, DeviceManager};
use crate::diagnostics::DiagnosticsTracker;
use crate::protocol::{
    mode_id_from_name, HeartbeatPacket, InputPacket, RumblePacket, DISCOVERY_QUERY,
    HEARTBEAT_SIZE_BYTES, PACKET_SIZE_BYTES, PKT_HEARTBEAT, PKT_INPUT_STATE,
};
use crate::recorder::SessionRecorder;
use crate::theme_manager::StudioStore;
use crate::virtual_controller::{ControllerProfileKind, VirtualControllerPool};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub udp_addr: SocketAddr,
    pub tcp_addr: SocketAddr,
    pub stale_timeout_ms: u64,
}

#[derive(Debug, Deserialize)]
struct ControlRequest {
    action: Option<String>,
    display_name: Option<String>,
    pin: Option<String>,
    transport: Option<ConnectionTransport>,
    player_slot: Option<u8>,
    session_token: Option<u32>,
}

#[derive(Debug, Serialize)]
struct ControlResponse {
    ok: bool,
    player_slot: Option<u8>,
    session_token: Option<u32>,
    udp_port: Option<u16>,
    backend: Option<String>,
    theme_id: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Serialize)]
struct DiscoveryResponse {
    service: &'static str,
    version: &'static str,
    name: String,
    udp_port: u16,
    tcp_port: u16,
    active_clients: usize,
}

#[derive(Clone)]
pub struct ServerHandle {
    udp_socket: Arc<RwLock<Option<Arc<UdpSocket>>>>,
    devices: Arc<RwLock<DeviceManager>>,
}

impl ServerHandle {
    pub async fn send_rumble(
        &self,
        player_slot: u8,
        strong_motor: u8,
        weak_motor: u8,
        duration_ms: u16,
    ) -> Result<()> {
        let addr = self
            .devices
            .read()
            .await
            .udp_addr_for_slot(player_slot)
            .ok_or_else(|| anyhow!("Player {player_slot} has not sent a UDP packet yet"))?;
        let sock = self
            .udp_socket
            .read()
            .await
            .clone()
            .ok_or_else(|| anyhow!("UDP server socket is not running"))?;
        let payload = RumblePacket {
            player_slot,
            strong_motor,
            weak_motor,
            duration_ms,
        }
        .encode();
        sock.send_to(&payload, addr).await?;
        Ok(())
    }
}

pub struct VeyraServer {
    config: ServerConfig,
    devices: Arc<RwLock<DeviceManager>>,
    pool: Arc<RwLock<VirtualControllerPool>>,
    calibrations: Arc<RwLock<CalibrationStore>>,
    diagnostics: Arc<RwLock<DiagnosticsTracker>>,
    recorder: Arc<RwLock<SessionRecorder>>,
    studio: Arc<RwLock<StudioStore>>,
    shared_udp: Arc<RwLock<Option<Arc<UdpSocket>>>>,
}

impl VeyraServer {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        config: ServerConfig,
        devices: Arc<RwLock<DeviceManager>>,
        pool: Arc<RwLock<VirtualControllerPool>>,
        calibrations: Arc<RwLock<CalibrationStore>>,
        diagnostics: Arc<RwLock<DiagnosticsTracker>>,
        recorder: Arc<RwLock<SessionRecorder>>,
        studio: Arc<RwLock<StudioStore>>,
    ) -> (Self, ServerHandle) {
        let shared_udp = Arc::new(RwLock::new(None));
        let handle = ServerHandle {
            udp_socket: shared_udp.clone(),
            devices: devices.clone(),
        };
        (
            Self {
                config,
                devices,
                pool,
                calibrations,
                diagnostics,
                recorder,
                studio,
                shared_udp,
            },
            handle,
        )
    }

    pub async fn run(self) -> Result<()> {
        let udp_socket = Arc::new(UdpSocket::bind(self.config.udp_addr).await?);
        let tcp_listener = TcpListener::bind(self.config.tcp_addr).await?;
        *self.shared_udp.write().await = Some(udp_socket.clone());

        let udp_port = self.config.udp_addr.port();
        let tcp_port = self.config.tcp_addr.port();
        let host_name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "Veyra PC".to_string());

        info!("Listening UDP on {} and TCP on {}", self.config.udp_addr, self.config.tcp_addr);

        let devices_tcp = self.devices.clone();
        let pool_tcp = self.pool.clone();
        let studio_tcp = self.studio.clone();
        let tcp_task: tokio::task::JoinHandle<()> = tokio::spawn(async move {
            loop {
                let Ok((stream, peer)) = tcp_listener.accept().await else {
                    continue;
                };
                let devices = devices_tcp.clone();
                let pool = pool_tcp.clone();
                let studio = studio_tcp.clone();
                tokio::spawn(async move {
                    let (reader, mut writer) = stream.into_split();
                    let mut lines = BufReader::new(reader).lines();
                    while let Ok(Some(line)) = lines.next_line().await {
                        if let Ok(req) = serde_json::from_str::<ControlRequest>(&line) {
                            match req.action.as_deref().unwrap_or("pair") {
                                "get_config" => {
                                    let cfg = studio.read().await.snapshot_json();
                                    let _ = writer.write_all(format!("{cfg}\n").as_bytes()).await;
                                    continue;
                                }
                                "ping" => {
                                    let resp = ControlResponse {
                                        ok: true,
                                        player_slot: None,
                                        session_token: None,
                                        udp_port: Some(udp_port),
                                        backend: Some(pool.read().await.backend_name().to_string()),
                                        theme_id: Some(studio.read().await.active_theme_id.clone()),
                                        error: None,
                                    };
                                    if let Ok(json) = serde_json::to_string(&resp) {
                                        let _ = writer.write_all(format!("{json}\n").as_bytes()).await;
                                    }
                                    continue;
                                }
                                "disconnect" => {
                                    let slot = req.player_slot.unwrap_or(0);
                                    let token = req.session_token.unwrap_or(0);
                                    let valid = devices.read().await.validate_session(slot, token);
                                    let resp = if valid {
                                        devices.write().await.disconnect_slot(slot);
                                        pool.write().await.detach(slot);
                                        info!("Client {} disconnected P{}", peer, slot);
                                        ControlResponse {
                                            ok: true,
                                            player_slot: Some(slot),
                                            session_token: None,
                                            udp_port: None,
                                            backend: None,
                                            theme_id: None,
                                            error: None,
                                        }
                                    } else {
                                        ControlResponse {
                                            ok: false,
                                            player_slot: Some(slot),
                                            session_token: None,
                                            udp_port: None,
                                            backend: None,
                                            theme_id: None,
                                            error: Some("invalid session".to_string()),
                                        }
                                    };
                                    if let Ok(json) = serde_json::to_string(&resp) {
                                        let _ = writer.write_all(format!("{json}\n").as_bytes()).await;
                                    }
                                    continue;
                                }
                                _ => {
                                    let display_name = req.display_name.unwrap_or_default();
                                    let pin = req.pin.unwrap_or_default();
                                    let transport = req.transport.unwrap_or(ConnectionTransport::Wifi);
                                    let res = devices.write().await.pair_device(display_name, &pin, transport);
                                    let resp = match res {
                                        Ok(dev) => {
                                            let kind = if dev.player_slot <= 4 {
                                                ControllerProfileKind::Xbox360XInput
                                            } else {
                                                ControllerProfileKind::GenericHid
                                            };
                                            let backend = {
                                                let mut p = pool.write().await;
                                                let _ = p.attach(dev.player_slot, kind);
                                                p.backend_name().to_string()
                                            };
                                            info!("Paired {} ({}) -> P{}", dev.display_name, peer, dev.player_slot);
                                            ControlResponse {
                                                ok: true,
                                                player_slot: Some(dev.player_slot),
                                                session_token: Some(dev.session_token),
                                                udp_port: Some(udp_port),
                                                backend: Some(backend),
                                                theme_id: Some(studio.read().await.active_theme_id.clone()),
                                                error: None,
                                            }
                                        }
                                        Err(msg) => ControlResponse {
                                            ok: false,
                                            player_slot: None,
                                            session_token: None,
                                            udp_port: None,
                                            backend: None,
                                            theme_id: None,
                                            error: Some(msg.to_string()),
                                        },
                                    };
                                    if let Ok(json) = serde_json::to_string(&resp) {
                                        let _ = writer.write_all(format!("{json}\n").as_bytes()).await;
                                    }
                                    continue;
                                }
                            }
                        }
                        let resp = ControlResponse {
                            ok: false,
                            player_slot: None,
                            session_token: None,
                            udp_port: None,
                            backend: None,
                            theme_id: None,
                            error: Some("malformed request".to_string()),
                        };
                        if let Ok(json) = serde_json::to_string(&resp) {
                            let _ = writer.write_all(format!("{json}\n").as_bytes()).await;
                        }
                    }
                });
            }
        });

        let pool_wd = self.pool.clone();
        let diag_wd = self.diagnostics.clone();
        let timeout = Duration::from_millis(self.config.stale_timeout_ms);
        let watchdog_task: tokio::task::JoinHandle<()> = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(50));
            loop {
                interval.tick().await;
                let released = pool_wd.write().await.release_stale_inputs(timeout);
                for slot in released {
                    diag_wd.write().await.record_stale_release(slot);
                    warn!("Stale input timeout — released held state on P{}", slot);
                }
            }
        });

        let mut buf = [0u8; 256];
        let devices_udp = self.devices.clone();
        let pool_udp = self.pool.clone();
        let cal_udp = self.calibrations.clone();
        let diag_udp = self.diagnostics.clone();
        let rec_udp = self.recorder.clone();
        let studio_udp = self.studio.clone();

        let udp_loop = async {
            loop {
                let (len, peer) = udp_socket.recv_from(&mut buf).await?;
                let slice = &buf[..len];

                if slice.starts_with(DISCOVERY_QUERY) {
                    let active_clients = devices_udp.read().await.active_count();
                    let reply = DiscoveryResponse {
                        service: "veyra",
                        version: env!("CARGO_PKG_VERSION"),
                        name: host_name.clone(),
                        udp_port,
                        tcp_port,
                        active_clients,
                    };
                    if let Ok(json) = serde_json::to_vec(&reply) {
                        let _ = udp_socket.send_to(&json, peer).await;
                    }
                    continue;
                }

                if len >= HEARTBEAT_SIZE_BYTES && slice[0] == 0x56 && slice[1] == 0x59 && slice[3] == PKT_HEARTBEAT {
                    if let Ok(hb) = HeartbeatPacket::decode(slice) {
                        let (mode_id, pushed) = {
                            let mut d = devices_udp.write().await;
                            d.record_udp_addr(hb.player_slot, peer);
                            match d.device_by_slot(hb.player_slot) {
                                Some(dev) => (mode_id_from_name(&dev.active_mode) as u8, dev.mode_pushed),
                                None => (0, false),
                            }
                        };
                        let theme_idx = studio_udp.read().await.active_theme_index();
                        let reply = HeartbeatPacket {
                            player_slot: hb.player_slot,
                            target_mode_id: mode_id,
                            target_theme_id: theme_idx,
                            flags: u8::from(pushed),
                            client_timestamp_ms: hb.client_timestamp_ms,
                        }
                        .encode();
                        let _ = udp_socket.send_to(&reply, peer).await;
                    }
                    continue;
                }

                if len >= PACKET_SIZE_BYTES && slice[0] == 0x56 && slice[1] == 0x59 && slice[3] == PKT_INPUT_STATE {
                    if let Ok(packet) = InputPacket::decode(slice) {
                        let authorized = devices_udp
                            .read()
                            .await
                            .validate_session(packet.player_slot, packet.session_token);
                        if authorized {
                            devices_udp.write().await.record_udp_activity(
                                packet.player_slot,
                                peer,
                                packet.mode_id,
                            );
                            let processed = cal_udp.read().await.apply(packet);
                            rec_udp.write().await.record_if_active(&processed);
                            if let Ok(applied) = pool_udp.write().await.apply_input(&processed) {
                                if applied {
                                    diag_udp
                                        .write()
                                        .await
                                        .record_packet(processed.player_slot, processed.sequence);
                                }
                            }
                        } else {
                            debug!("Rejected unauthorized packet from {peer} for P{}", packet.player_slot);
                        }
                    }
                }
            }
            #[allow(unreachable_code)]
            Ok::<(), anyhow::Error>(())
        };

        tokio::select! {
            res = udp_loop => res,
            res = tcp_task => res.map_err(anyhow::Error::from),
            res = watchdog_task => res.map_err(anyhow::Error::from),
        }
    }
}
