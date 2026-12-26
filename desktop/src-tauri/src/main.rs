#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;

#[derive(Serialize)]
struct ServerOverview {
    version: &'static str,
    udp_port: u16,
    tcp_port: u16,
    max_wifi_clients: u8,
    max_bluetooth_clients: u8,
}

#[tauri::command]
fn get_server_overview() -> ServerOverview {
    ServerOverview {
        version: env!("CARGO_PKG_VERSION"),
        udp_port: 48150,
        tcp_port: 48151,
        max_wifi_clients: 8,
        max_bluetooth_clients: 1,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_server_overview])
        .run(tauri::generate_context!())
        .expect("error while running Veyra desktop");
}
