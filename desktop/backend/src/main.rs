use anyhow::Result;
use clap::Parser;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};
use veyra_core::{
    device_manager::DeviceManager,
    networking::{ServerConfig, VeyraServer},
    virtual_controller::{MockVirtualBackend, VirtualControllerPool},
};

#[derive(Debug, Parser)]
#[command(name = "veyra-server", version, about = "Veyra Universal Controller Engine")]
struct Cli {
    /// UDP port for high-frequency controller input packets (120–250 Hz)
    #[arg(long, default_value_t = 48150)]
    udp_port: u16,

    /// TCP port for pairing, configuration, and reliable control frames
    #[arg(long, default_value_t = 48151)]
    tcp_port: u16,

    /// Local integration API port for game state switching & telemetry
    #[arg(long, default_value_t = 48152)]
    integration_port: u16,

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

    info!("Starting Veyra server v{}", env!("CARGO_PKG_VERSION"));
    info!(
        "UDP input: 0.0.0.0:{} | TCP pairing: 0.0.0.0:{} | Integration API: 127.0.0.1:{}",
        cli.udp_port, cli.tcp_port, cli.integration_port
    );

    let devices = Arc::new(RwLock::new(DeviceManager::new(max_clients)));
    let pin = devices.read().await.pairing_pin().to_string();
    info!("Active pairing PIN: {}", pin);

    let backend: Arc<dyn veyra_core::VirtualControllerBackend> = Arc::new(MockVirtualBackend::default());
    let pool = Arc::new(RwLock::new(VirtualControllerPool::new(backend, 8)));

    let config = ServerConfig {
        udp_addr: SocketAddr::from(([0, 0, 0, 0], cli.udp_port)),
        tcp_addr: SocketAddr::from(([0, 0, 0, 0], cli.tcp_port)),
        stale_timeout_ms: cli.stale_timeout_ms,
    };

    let server = VeyraServer::new(config, devices, pool);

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
