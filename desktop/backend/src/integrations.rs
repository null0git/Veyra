use crate::device_manager::DeviceManager;
use crate::profile_manager::ProfileManager;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleTelemetry {
    pub vehicle_type: String,
    pub speed_kmh: f32,
    pub gear: i32,
    pub rpm: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationEvent {
    pub application: String,
    pub player_state: String,
    pub vehicle: Option<VehicleTelemetry>,
}

impl IntegrationEvent {
    pub fn recommended_mode(&self) -> &'static str {
        match self.player_state.as_str() {
            "driving" => "racing_wheel",
            "flying" | "aircraft" => "aircraft_cockpit",
            "horse" | "riding" => "horse_riding",
            "truck" => "truck_sim",
            "spacecraft" => "space_panel",
            _ => "gamepad",
        }
    }
}

/// Real local HTTP/1.1 integration server on 127.0.0.1:{port} supporting GET /status and POST /event.
pub async fn spawn_integration_api(
    port: u16,
    devices: Arc<RwLock<DeviceManager>>,
    profiles: Arc<RwLock<ProfileManager>>,
) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    info!("Integration HTTP API listening on http://127.0.0.1:{port}");

    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            continue;
        };
        let devices = devices.clone();
        let profiles = profiles.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 4096];
            let Ok(n) = stream.read(&mut buf).await else { return; };
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");

            let (status, body) = if first_line.starts_with("POST /event") {
                let payload = req.split("\r\n\r\n").nth(1).unwrap_or("");
                match serde_json::from_str::<IntegrationEvent>(payload) {
                    Ok(ev) => {
                        let mode = ev.recommended_mode();
                        devices.write().await.set_mode_all(mode);
                        (
                            "200 OK",
                            format!("{{\"ok\":true,\"switched_mode\":\"{mode}\"}}"),
                        )
                    }
                    Err(err) => (
                        "400 Bad Request",
                        format!("{{\"ok\":false,\"error\":\"{err}\"}}"),
                    ),
                }
            } else if first_line.starts_with("GET /status") {
                let count = devices.read().await.active_count();
                let profile_count = profiles.read().await.list().len();
                (
                    "200 OK",
                    format!("{{\"ok\":true,\"connected_devices\":{count},\"profiles\":{profile_count}}}"),
                )
            } else {
                ("404 Not Found", r#"{"ok":false,"error":"use GET /status or POST /event"}"#.to_string())
            };

            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
        });
    }
}
