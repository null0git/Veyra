use crate::calibration::CalibrationStore;
use crate::device_manager::{ConnectionTransport, DeviceManager};
use crate::diagnostics::DiagnosticsTracker;
use crate::protocol::{HeartbeatPacket, InputPacket, HEARTBEAT_SIZE_BYTES, PACKET_SIZE_BYTES, PKT_HEARTBEAT, PKT_INPUT_STATE};
use crate::recorder::SessionRecorder;
use crate::virtual_controller::{ControllerProfileKind, VirtualControllerPool};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Deserialize)]
struct BtPairRequest {
    display_name: Option<String>,
    pin: Option<String>,
}

#[derive(Debug, Serialize)]
struct BtPairResponse {
    ok: bool,
    player_slot: Option<u8>,
    session_token: Option<u32>,
    error: Option<String>,
}

/// Lists available serial/Bluetooth SPP COM ports on Windows.
pub fn list_bluetooth_ports() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        serialport::available_ports()
            .map(|list| list.into_iter().map(|p| p.port_name).collect())
            .unwrap_or_default()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

/// Runs a real Bluetooth SPP reader/writer loop on a Windows incoming Bluetooth COM port.
/// Protocol: line-delimited JSON pairing handshake followed by raw 48B InputPacket / 16B HeartbeatPacket frames.
pub async fn run_bluetooth_spp(
    port_name: String,
    devices: Arc<RwLock<DeviceManager>>,
    pool: Arc<RwLock<VirtualControllerPool>>,
    calibrations: Arc<RwLock<CalibrationStore>>,
    diagnostics: Arc<RwLock<DiagnosticsTracker>>,
    recorder: Arc<RwLock<SessionRecorder>>,
) -> Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (port_name, devices, pool, calibrations, diagnostics, recorder);
        anyhow::bail!("Bluetooth SPP listener is only supported on Windows COM ports.");
    }

    #[cfg(target_os = "windows")]
    {
        use std::io::{Read, Write};
        use std::time::Duration;
        use tracing::info;

        let rt = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || -> Result<()> {
            let mut port = serialport::new(&port_name, 115_200)
                .timeout(Duration::from_millis(50))
                .open()?;
            info!("Bluetooth SPP listening on {port_name}");

            let mut line_buf = Vec::new();
            let mut paired_slot: Option<u8> = None;
            let mut raw = [0u8; 256];
            let mut stream = Vec::new();

            loop {
                let n = match port.read(&mut raw) {
                    Ok(0) => continue,
                    Ok(n) => n,
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
                    Err(e) => {
                        if let Some(slot) = paired_slot {
                            rt.block_on(async {
                                devices.write().await.disconnect_slot(slot);
                                pool.write().await.detach(slot);
                            });
                        }
                        return Err(e.into());
                    }
                };

                if paired_slot.is_none() {
                    for &b in &raw[..n] {
                        if b == b'\n' {
                            let line = String::from_utf8_lossy(&line_buf).trim().to_string();
                            line_buf.clear();
                            if line.is_empty() {
                                continue;
                            }
                            let resp = match serde_json::from_str::<BtPairRequest>(&line) {
                                Ok(req) => {
                                    let res = rt.block_on(async {
                                        devices.write().await.pair_device(
                                            req.display_name.unwrap_or_else(|| "Bluetooth Android".to_string()),
                                            &req.pin.unwrap_or_default(),
                                            ConnectionTransport::Bluetooth,
                                        )
                                    });
                                    match res {
                                        Ok(dev) => {
                                            paired_slot = Some(dev.player_slot);
                                            rt.block_on(async {
                                                let _ = pool.write().await.attach(
                                                    dev.player_slot,
                                                    ControllerProfileKind::Xbox360XInput,
                                                );
                                            });
                                            info!("Bluetooth paired {} -> P{}", dev.display_name, dev.player_slot);
                                            BtPairResponse {
                                                ok: true,
                                                player_slot: Some(dev.player_slot),
                                                session_token: Some(dev.session_token),
                                                error: None,
                                            }
                                        }
                                        Err(msg) => BtPairResponse {
                                            ok: false,
                                            player_slot: None,
                                            session_token: None,
                                            error: Some(msg.to_string()),
                                        },
                                    }
                                }
                                Err(_) => BtPairResponse {
                                    ok: false,
                                    player_slot: None,
                                    session_token: None,
                                    error: Some("malformed Bluetooth pair request".to_string()),
                                },
                            };
                            if let Ok(json) = serde_json::to_string(&resp) {
                                let _ = port.write_all(format!("{json}\n").as_bytes());
                            }
                            break;
                        } else {
                            line_buf.push(b);
                        }
                    }
                    continue;
                }

                stream.extend_from_slice(&raw[..n]);
                while stream.len() >= 4 {
                    if stream[0] != 0x56 || stream[1] != 0x59 {
                        stream.remove(0);
                        continue;
                    }
                    let pkt_type = stream[3];
                    let expected_len = match pkt_type {
                        PKT_INPUT_STATE => PACKET_SIZE_BYTES,
                        PKT_HEARTBEAT => HEARTBEAT_SIZE_BYTES,
                        _ => {
                            stream.remove(0);
                            continue;
                        }
                    };
                    if stream.len() < expected_len {
                        break;
                    }
                    let frame: Vec<u8> = stream.drain(..expected_len).collect();
                    if pkt_type == PKT_HEARTBEAT {
                        if let Ok(hb) = HeartbeatPacket::decode(&frame) {
                            let mode_id = rt.block_on(async {
                                devices
                                    .read()
                                    .await
                                    .device_by_slot(hb.player_slot)
                                    .map(|d| crate::protocol::mode_id_from_name(&d.active_mode) as u8)
                                    .unwrap_or(0)
                            });
                            let reply = HeartbeatPacket {
                                player_slot: hb.player_slot,
                                target_mode_id: mode_id,
                                target_theme_id: 0,
                                flags: 1,
                                client_timestamp_ms: hb.client_timestamp_ms,
                            }
                            .encode();
                            let _ = port.write_all(&reply);
                        }
                    } else if let Ok(packet) = InputPacket::decode(&frame) {
                        rt.block_on(async {
                            if devices.read().await.validate_session(packet.player_slot, packet.session_token) {
                                let processed = calibrations.read().await.apply(packet);
                                recorder.write().await.record_if_active(&processed);
                                if let Ok(true) = pool.write().await.apply_input(&processed) {
                                    diagnostics.write().await.record_packet(processed.player_slot, processed.sequence);
                                }
                            }
                        });
                    }
                }
            }
        })
        .await??;
        Ok(())
    }
}
