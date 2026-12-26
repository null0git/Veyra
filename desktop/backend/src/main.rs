use anyhow::Result;
use clap::Parser;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};
use veyra_core::{
    calibration::CalibrationStore,
    device_manager::{local_ipv4_addresses, DeviceManager},
    diagnostics::DiagnosticsTracker,
    integrations::spawn_integration_api,
    networking::{ServerConfig, VeyraServer},
    profile_manager::ProfileManager,
    recorder::SessionRecorder,
    theme_manager::StudioStore,
    vigem_backend::create_default_backend,
    virtual_controller::VirtualControllerPool,
};

#[derive(Debug, Parser)]
#[command(name = "veyra-server", version, about = "Veyra Universal Controller Engine")]
struct Cli {
    /// UDP port for discovery, heartbeat ping/pong, input packets, and rumble feedback
    #[arg(long, default_value_t = 48150)]
    udp_port: u16,

    /// TCP port for pairing, disconnect, and config sync
    #[arg(long, default_value_t = 48151)]
    tcp_port: u16,

    /// Local HTTP integration API port for game state switching & telemetry
    #[arg(long, default_value_t = 48152)]
    integration_port: u16,

    /// Optional Bluetooth Classic SPP COM port (e.g. COM5)
    #[arg(long)]
    bt_port: Option<String>,

    /// Maximum active Wi-Fi / hotspot clients (1..=8)
    #[arg(long, default_value_t = 8)]
    max_wifi_clients: usize,

    /// Stale input timeout in milliseconds before all held buttons are released
    #[arg(long, default_value_t = 250)]
    stale_timeout_ms: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,veyra_core=info".into()),
        )
        .init();

    let cli = Cli::parse();
    let max_clients = cli.max_wifi_clients.clamp(1, 8);

    let devices = Arc::new(RwLock::new(DeviceManager::new(max_clients)));
    let calibrations = Arc::new(RwLock::new(CalibrationStore::default()));
    let diagnostics = Arc::new(RwLock::new(DiagnosticsTracker::default()));
    let recorder = Arc::new(RwLock::new(SessionRecorder::default()));
    let profiles = Arc::new(RwLock::new(ProfileManager::load_or_default()));
    let studio = Arc::new(RwLock::new(StudioStore::load_or_default()));

    let (backend, driver_note) = create_default_backend();
    info!("Virtual controller backend: {} ({})", backend.backend_name(), driver_note);

    let pool = Arc::new(RwLock::new(VirtualControllerPool::new(backend, 8)));
    let pin = devices.read().await.pairing_pin().to_string();
    let lan_ips = local_ipv4_addresses();

    info!("Starting Veyra server v{}", env!("CARGO_PKG_VERSION"));
    info!(
        "UDP: 0.0.0.0:{} | TCP: 0.0.0.0:{} | Integration API: 127.0.0.1:{}",
        cli.udp_port, cli.tcp_port, cli.integration_port
    );
    if !lan_ips.is_empty() {
        info!("LAN IP(s) for Android app: {}", lan_ips.join(", "));
    }
    info!("Active pairing PIN: {}", pin);

    let config = ServerConfig {
        udp_addr: SocketAddr::from(([0, 0, 0, 0], cli.udp_port)),
        tcp_addr: SocketAddr::from(([0, 0, 0, 0], cli.tcp_port)),
        stale_timeout_ms: cli.stale_timeout_ms,
    };

    let (server, _handle) = VeyraServer::new(
        config,
        devices.clone(),
        pool.clone(),
        calibrations.clone(),
        diagnostics.clone(),
        recorder.clone(),
        studio.clone(),
    );

    if let Some(port_name) = cli.bt_port {
        let bt_devices = devices.clone();
        let bt_pool = pool.clone();
        let bt_cal = calibrations.clone();
        let bt_diag = diagnostics.clone();
        let bt_rec = recorder.clone();
        tokio::spawn(async move {
            if let Err(err) = veyra_core::bluetooth::run_bluetooth_spp(
                port_name,
                bt_devices,
                bt_pool,
                bt_cal,
                bt_diag,
                bt_rec,
            )
            .await
            {
                warn!("Bluetooth SPP stopped: {err}");
            }
        });
    }

    let api_devices = devices.clone();
    let api_profiles = profiles.clone();
    let api_port = cli.integration_port;
    tokio::spawn(async move {
        if let Err(err) = spawn_integration_api(api_port, api_devices, api_profiles).await {
            warn!("Integration API stopped: {err}");
        }
    });

    tokio::select! {
        res = server.run() => {
            if let Err(err) = res {
                warn!("Server stopped with error: {err:?}");
            }
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received — releasing all virtual controller inputs.");
        }
    }

    Ok(())
}
