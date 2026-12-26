#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::State;
use tokio::sync::RwLock;
use veyra_core::{
    automation::{run_macro_on_slot, MacroDefinition, MacroStore},
    bluetooth::{list_bluetooth_ports, run_bluetooth_spp},
    calibration::{CalibrationStore, SlotCalibration},
    device_manager::{local_ipv4_addresses, ConnectionTransport, DeviceManager},
    diagnostics::{DiagnosticsTracker, SlotDiagnostics},
    integrations::spawn_integration_api,
    networking::{ServerConfig, ServerHandle, VeyraServer},
    profile_manager::{active_window_title, ProfileManager, VeyraProfile},
    recorder::{replay_frames, RecordedFrame, RecorderStatus, SessionRecorder},
    theme_manager::{StudioControl, StudioStore, ThemeDef},
    vigem_backend::create_default_backend,
    virtual_controller::{SlotSnapshot, VirtualControllerPool},
};

struct AppState {
    devices: Arc<RwLock<DeviceManager>>,
    pool: Arc<RwLock<VirtualControllerPool>>,
    calibrations: Arc<RwLock<CalibrationStore>>,
    diagnostics: Arc<RwLock<DiagnosticsTracker>>,
    profiles: Arc<RwLock<ProfileManager>>,
    macros: Arc<RwLock<MacroStore>>,
    recorder: Arc<RwLock<SessionRecorder>>,
    studio: Arc<RwLock<StudioStore>>,
    server_handle: ServerHandle,
    server_error: Arc<RwLock<Option<String>>>,
    driver_note: String,
    bt_active_port: Arc<RwLock<Option<String>>>,
    auto_switch: Arc<AtomicBool>,
    last_window: Arc<RwLock<String>>,
    udp_port: u16,
    tcp_port: u16,
    integration_port: u16,
}

#[derive(Serialize)]
struct ServerOverview {
    version: &'static str,
    running: bool,
    server_error: Option<String>,
    local_ips: Vec<String>,
    pairing_pin: String,
    udp_port: u16,
    tcp_port: u16,
    integration_port: u16,
    backend_name: &'static str,
    driver_note: String,
    bluetooth_ports: Vec<String>,
    bt_active_port: Option<String>,
    auto_switch_enabled: bool,
    active_window: String,
}

#[derive(Serialize)]
struct LiveSlotInfo {
    slot: u8,
    connected: bool,
    display_name: Option<String>,
    transport: Option<ConnectionTransport>,
    active_mode: String,
    udp_addr: Option<String>,
    backend_type: &'static str,
    input: Option<SlotSnapshot>,
}

#[tauri::command]
async fn get_server_overview(state: State<'_, Arc<AppState>>) -> Result<ServerOverview, String> {
    let pairing_pin = state.devices.read().await.pairing_pin().to_string();
    let server_error = state.server_error.read().await.clone();
    let backend_name = state.pool.read().await.backend_name();
    let bt_active_port = state.bt_active_port.read().await.clone();
    let active_window = state.last_window.read().await.clone();
    Ok(ServerOverview {
        version: env!("CARGO_PKG_VERSION"),
        running: server_error.is_none(),
        server_error,
        local_ips: local_ipv4_addresses(),
        pairing_pin,
        udp_port: state.udp_port,
        tcp_port: state.tcp_port,
        integration_port: state.integration_port,
        backend_name,
        driver_note: state.driver_note.clone(),
        bluetooth_ports: list_bluetooth_ports(),
        bt_active_port,
        auto_switch_enabled: state.auto_switch.load(Ordering::SeqCst),
        active_window,
    })
}

#[tauri::command]
async fn get_live_slots(state: State<'_, Arc<AppState>>) -> Result<Vec<LiveSlotInfo>, String> {
    let devices = state.devices.read().await;
    let pool = state.pool.read().await;
    let mut out = Vec::with_capacity(8);
    for slot in 1..=8u8 {
        let dev = devices.device_by_slot(slot);
        let snap = pool.snapshot_slot(slot);
        out.push(LiveSlotInfo {
            slot,
            connected: dev.is_some(),
            display_name: dev.as_ref().map(|d| d.display_name.clone()),
            transport: dev.as_ref().map(|d| d.transport),
            active_mode: dev
                .as_ref()
                .map(|d| d.active_mode.clone())
                .unwrap_or_else(|| "gamepad".to_string()),
            udp_addr: dev.and_then(|d| d.udp_addr),
            backend_type: if slot <= 4 { "xinput" } else { "generic_hid" },
            input: snap,
        });
    }
    Ok(out)
}

#[tauri::command]
async fn regenerate_pin(state: State<'_, Arc<AppState>>) -> Result<String, String> {
    Ok(state.devices.write().await.regenerate_pin())
}

#[tauri::command]
async fn disconnect_slot(slot: u8, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.devices.write().await.disconnect_slot(slot);
    state.pool.write().await.detach(slot);
    Ok(())
}

#[tauri::command]
async fn set_slot_mode(slot: u8, mode: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.devices.write().await.set_mode_for_slot(slot, mode);
    Ok(())
}

#[tauri::command]
async fn send_rumble(
    slot: u8,
    strong: u8,
    weak: u8,
    duration_ms: u16,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    state
        .server_handle
        .send_rumble(slot, strong, weak, duration_ms)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn start_bluetooth_port(port: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let port_clone = port.clone();
    *state.bt_active_port.write().await = Some(port.clone());
    let devices = state.devices.clone();
    let pool = state.pool.clone();
    let cal = state.calibrations.clone();
    let diag = state.diagnostics.clone();
    let rec = state.recorder.clone();
    let bt_state = state.bt_active_port.clone();
    tauri::async_runtime::spawn(async move {
        if run_bluetooth_spp(port_clone, devices, pool, cal, diag, rec).await.is_err() {
            *bt_state.write().await = None;
        }
    });
    Ok(())
}

#[tauri::command]
async fn set_auto_switch(enabled: bool, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.auto_switch.store(enabled, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
async fn get_calibration(slot: u8, state: State<'_, Arc<AppState>>) -> Result<SlotCalibration, String> {
    Ok(state.calibrations.read().await.get(slot))
}

#[tauri::command]
async fn set_calibration(slot: u8, cal: SlotCalibration, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.calibrations.write().await.set(slot, cal);
    Ok(())
}

#[tauri::command]
async fn list_profiles(state: State<'_, Arc<AppState>>) -> Result<Vec<VeyraProfile>, String> {
    Ok(state.profiles.read().await.list())
}

#[tauri::command]
async fn save_profile(profile: VeyraProfile, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.profiles.write().await.register(profile);
    Ok(())
}

#[tauri::command]
async fn delete_profile(id: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.profiles.write().await.remove(&id);
    Ok(())
}

#[tauri::command]
async fn apply_profile_all(profile_id: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let profile = state
        .profiles
        .read()
        .await
        .get(&profile_id)
        .cloned()
        .ok_or_else(|| "Profile not found".to_string())?;
    state.devices.write().await.set_mode_all(&profile.default_mode);
    let mut studio = state.studio.write().await;
    studio.active_theme_id = profile.theme;
    let _ = studio.save();
    Ok(())
}

#[tauri::command]
async fn list_macros(state: State<'_, Arc<AppState>>) -> Result<Vec<MacroDefinition>, String> {
    Ok(state.macros.read().await.list())
}

#[tauri::command]
async fn save_macro(def: MacroDefinition, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.macros.write().await.save(def)
}

#[tauri::command]
async fn delete_macro(id: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.macros.write().await.delete(&id);
    Ok(())
}

#[tauri::command]
async fn run_macro(id: String, slot: u8, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let (def, stop_flag) = {
        let mgr = state.macros.read().await;
        (
            mgr.find(&id).ok_or_else(|| "Macro not found".to_string())?,
            mgr.stop_flag(),
        )
    };
    let pool = state.pool.clone();
    tauri::async_runtime::spawn(async move {
        run_macro_on_slot(def, slot, pool, stop_flag).await;
    });
    Ok(())
}

#[tauri::command]
async fn stop_macros(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.macros.read().await.stop_all();
    Ok(())
}

#[tauri::command]
async fn get_recorder_status(state: State<'_, Arc<AppState>>) -> Result<RecorderStatus, String> {
    Ok(state.recorder.read().await.status())
}

#[tauri::command]
async fn start_recording(slot: u8, state: State<'_, Arc<AppState>>) -> Result<RecorderStatus, String> {
    let mut rec = state.recorder.write().await;
    rec.start(slot);
    Ok(rec.status())
}

#[tauri::command]
async fn stop_recording(state: State<'_, Arc<AppState>>) -> Result<RecorderStatus, String> {
    Ok(state.recorder.write().await.stop())
}

#[tauri::command]
async fn clear_recording(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.recorder.write().await.clear();
    Ok(())
}

#[tauri::command]
async fn replay_recording(slot: u8, state: State<'_, Arc<AppState>>) -> Result<usize, String> {
    let frames: Vec<RecordedFrame> = state.recorder.read().await.frames();
    let count = frames.len();
    let pool = state.pool.clone();
    tauri::async_runtime::spawn(async move {
        replay_frames(frames, slot, pool).await;
    });
    Ok(count)
}

#[tauri::command]
async fn get_studio(state: State<'_, Arc<AppState>>) -> Result<StudioStore, String> {
    Ok(state.studio.read().await.clone())
}

#[tauri::command]
async fn set_active_theme(theme_id: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut studio = state.studio.write().await;
    studio.active_theme_id = theme_id;
    studio.save()
}

#[tauri::command]
async fn save_studio_controls(controls: Vec<StudioControl>, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut studio = state.studio.write().await;
    studio.custom_controls = controls;
    studio.save()
}

#[tauri::command]
async fn save_theme(theme: ThemeDef, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut studio = state.studio.write().await;
    if let Some(existing) = studio.themes.iter_mut().find(|t| t.id == theme.id) {
        *existing = theme;
    } else {
        studio.themes.push(theme);
    }
    studio.save()
}

#[tauri::command]
async fn get_diagnostics(state: State<'_, Arc<AppState>>) -> Result<Vec<SlotDiagnostics>, String> {
    Ok(state.diagnostics.read().await.snapshot())
}

fn main() {
    let udp_port: u16 = 48150;
    let tcp_port: u16 = 48151;
    let integration_port: u16 = 48152;

    let devices = Arc::new(RwLock::new(DeviceManager::new(8)));
    let calibrations = Arc::new(RwLock::new(CalibrationStore::default()));
    let diagnostics = Arc::new(RwLock::new(DiagnosticsTracker::default()));
    let profiles = Arc::new(RwLock::new(ProfileManager::load_or_default()));
    let macros = Arc::new(RwLock::new(MacroStore::default()));
    let recorder = Arc::new(RwLock::new(SessionRecorder::default()));
    let studio = Arc::new(RwLock::new(StudioStore::load_or_default()));

    let (backend, driver_note) = create_default_backend();
    let pool = Arc::new(RwLock::new(VirtualControllerPool::new(backend, 8)));
    let server_error = Arc::new(RwLock::new(None));
    let auto_switch = Arc::new(AtomicBool::new(true));
    let last_window = Arc::new(RwLock::new(String::new()));

    let config = ServerConfig {
        udp_addr: SocketAddr::from(([0, 0, 0, 0], udp_port)),
        tcp_addr: SocketAddr::from(([0, 0, 0, 0], tcp_port)),
        stale_timeout_ms: 250,
    };

    let (server, server_handle) = VeyraServer::new(
        config,
        devices.clone(),
        pool.clone(),
        calibrations.clone(),
        diagnostics.clone(),
        recorder.clone(),
        studio.clone(),
    );

    let app_state = Arc::new(AppState {
        devices: devices.clone(),
        pool,
        calibrations,
        diagnostics,
        profiles: profiles.clone(),
        macros,
        recorder,
        studio: studio.clone(),
        server_handle,
        server_error: server_error.clone(),
        driver_note,
        bt_active_port: Arc::new(RwLock::new(None)),
        auto_switch: auto_switch.clone(),
        last_window: last_window.clone(),
        udp_port,
        tcp_port,
        integration_port,
    });

    // Core UDP/TCP server
    tauri::async_runtime::spawn(async move {
        if let Err(err) = server.run().await {
            *server_error.write().await = Some(err.to_string());
        }
    });

    // Local HTTP integration API (127.0.0.1:48152)
    let api_devices = devices.clone();
    let api_profiles = profiles.clone();
    tauri::async_runtime::spawn(async move {
        let _ = spawn_integration_api(integration_port, api_devices, api_profiles).await;
    });

    // Real Windows foreground window auto-switcher
    tauri::async_runtime::spawn(async move {
        let mut last_matched = String::new();
        loop {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            if let Some(title) = active_window_title() {
                *last_window.write().await = title.clone();
                if auto_switch.load(Ordering::SeqCst) {
                    if let Some(profile) = profiles.read().await.match_window(&title) {
                        if profile.profile_id != last_matched {
                            last_matched = profile.profile_id.clone();
                            devices.write().await.set_mode_all(&profile.default_mode);
                            studio.write().await.active_theme_id = profile.theme;
                        }
                    }
                }
            }
        }
    });

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            get_server_overview,
            get_live_slots,
            regenerate_pin,
            disconnect_slot,
            set_slot_mode,
            send_rumble,
            start_bluetooth_port,
            set_auto_switch,
            get_calibration,
            set_calibration,
            list_profiles,
            save_profile,
            delete_profile,
            apply_profile_all,
            list_macros,
            save_macro,
            delete_macro,
            run_macro,
            stop_macros,
            get_recorder_status,
            start_recording,
            stop_recording,
            clear_recording,
            replay_recording,
            get_studio,
            set_active_theme,
            save_studio_controls,
            save_theme,
            get_diagnostics,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Veyra desktop");
}
