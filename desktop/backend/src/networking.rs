use crate::device_manager::{ConnectionTransport, DeviceManager};
use crate::protocol::{InputPacket, PACKET_SIZE_BYTES};
use crate::virtual_controller::{ControllerProfileKind, VirtualControllerPool};
use anyhow::Result;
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
struct PairRequest {
    display_name: String,
    pin: String,
    transport: ConnectionTransport,
}

#[derive(Debug, Serialize)]
struct PairResponse {
    ok: bool,
    player_slot: Option<u8>,
    session_token: Option<u32>,
    error: Option<String>,
}

pub struct VeyraServer {
    config: ServerConfig,
    devices: Arc<RwLock<DeviceManager>>,
    pool: Arc<RwLock<VirtualControllerPool>>,
}

impl VeyraServer {
    pub fn new(
        config: ServerConfig,
        devices: Arc<RwLock<DeviceManager>>,
        pool: Arc<RwLock<VirtualControllerPool>>,
    ) -> Self {
        Self { config, devices, pool }
    }

    pub async fn run(self) -> Result<()> {
        let udp_socket = UdpSocket::bind(self.config.udp_addr).await?;
        let tcp_listener = TcpListener::bind(self.config.tcp_addr).await?;
        info!("Listening UDP on {} and TCP on {}", self.config.udp_addr, self.config.tcp_addr);

        let devices_tcp = self.devices.clone();
        let pool_tcp = self.pool.clone();
        let tcp_task: tokio::task::JoinHandle<()> = tokio::spawn(async move {
            loop {
                let Ok((stream, peer)) = tcp_listener.accept().await else {
                    continue;
                };
                let devices = devices_tcp.clone();
                let pool = pool_tcp.clone();
                tokio::spawn(async move {
                    let (reader, mut writer) = stream.into_split();
                    let mut lines = BufReader::new(reader).lines();
                    while let Ok(Some(line)) = lines.next_line().await {
                        let resp = match serde_json::from_str::<PairRequest>(&line) {
                            Ok(req) => {
                                let res = devices.write().await.pair_device(
                                    req.display_name,
                                    &req.pin,
                                    req.transport,
                                );
                                match res {
                                    Ok(dev) => {
                                        let kind = if dev.player_slot <= 4 {
                                            ControllerProfileKind::Xbox360XInput
                                        } else {
                                            ControllerProfileKind::GenericHid
                                        };
                                        let _ = pool.write().await.attach(dev.player_slot, kind);
                                        info!("Paired {} -> P{}", peer, dev.player_slot);
                                        PairResponse {
                                            ok: true,
                                            player_slot: Some(dev.player_slot),
                                            session_token: Some(dev.session_token),
                                            error: None,
                                        }
                                    }
                                    Err(msg) => PairResponse {
                                        ok: false,
                                        player_slot: None,
                                        session_token: None,
                                        error: Some(msg.to_string()),
                                    },
                                }
                            }
                            Err(_) => PairResponse {
                                ok: false,
                                player_slot: None,
                                session_token: None,
                                error: Some("malformed pairing request".to_string()),
                            },
                        };
                        if let Ok(json) = serde_json::to_string(&resp) {
                            let _ = writer.write_all(format!("{json}\n").as_bytes()).await;
                        }
                    }
                });
            }
        });

        let pool_wd = self.pool.clone();
        let timeout = Duration::from_millis(self.config.stale_timeout_ms);
        let watchdog_task: tokio::task::JoinHandle<()> = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(50));
            loop {
                interval.tick().await;
                let released = pool_wd.write().await.release_stale_inputs(timeout);
                for slot in released {
                    warn!("Stale input timeout — released held state on P{}", slot);
                }
            }
        });

        let mut buf = [0u8; PACKET_SIZE_BYTES * 2];
        let devices_udp = self.devices.clone();
        let pool_udp = self.pool.clone();
        let udp_loop = async {
            loop {
                let (len, peer) = udp_socket.recv_from(&mut buf).await?;
                if let Ok(packet) = InputPacket::decode(&buf[..len]) {
                    let authorized = devices_udp
                        .read()
                        .await
                        .validate_session(packet.player_slot, packet.session_token);
                    if authorized {
                        let _ = pool_udp.write().await.apply_input(&packet);
                    } else {
                        debug!("Rejected unauthorized packet from {peer} for P{}", packet.player_slot);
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
