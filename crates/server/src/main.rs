mod ble;
mod demo;
mod routes;
mod sequencer;
mod storage;

use ble::ChairController;
use clap::Parser;
use routes::{build_router, AppState};
use sequencer::RoutineSequencer;
use std::net::SocketAddr;
use std::path::PathBuf;
use tracing::{info, warn};

#[derive(Debug, Parser)]
#[command(
    name = "imperial-server",
    about = "Warranty-safe cross-platform BLE controller & web server for Infinity Ultra Imperial (RT8801A)"
)]
struct Args {
    /// Interface address to bind (0.0.0.0 allows phones on your LAN to connect).
    #[arg(long, env = "IMPERIAL_BIND", default_value = "0.0.0.0")]
    bind: String,

    /// HTTP / WebSocket port.
    #[arg(long, env = "IMPERIAL_PORT", default_value_t = 3030)]
    port: u16,

    /// Optional BLE MAC address to auto-connect on startup (e.g. 5C:F8:38:42:A0:7D).
    #[arg(long, env = "IMPERIAL_MAC")]
    mac: Option<String>,

    /// Start in Read-Only Safety Mode (only polls telemetry; blocks all state-changing commands until unlocked in UI).
    #[arg(long, env = "IMPERIAL_READ_ONLY", default_value_t = true)]
    read_only: bool,

    /// Allow write commands immediately on startup (sets read_only = false).
    #[arg(long, env = "IMPERIAL_CONTROL")]
    control: bool,

    /// Run with an offline chair simulator instead of Bluetooth LE.
    #[arg(long, env = "IMPERIAL_DEMO")]
    demo: bool,

    /// Directory containing the compiled Leptos WASM web app.
    #[arg(long, env = "IMPERIAL_WEB_DIR", default_value = "crates/web/dist")]
    static_dir: PathBuf,

    /// Directory where custom routines.json is persisted.
    #[arg(long, env = "IMPERIAL_DATA_DIR")]
    data_dir: Option<PathBuf>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "imperial_server=info,tower_http=info".into()),
        )
        .init();

    let args = Args::parse();
    let read_only = if args.control { false } else { args.read_only };
    storage::init_data_dir(args.data_dir.clone());
    let routines = storage::load_routines();

    let ctrl = ChairController::new(args.demo, read_only, routines);
    let seq = RoutineSequencer::new(ctrl.clone());

    if let Some(mac) = args.mac.clone() {
        let mac = mac.trim().to_string();
        if !mac.is_empty() {
            let ctrl_bg = ctrl.clone();
            tokio::spawn(async move {
                if let Err(e) = ctrl_bg.connect(&mac).await {
                    warn!("Auto-connect to {mac} failed: {e}");
                }
            });
        }
    }

    let state = AppState { ctrl, seq };
    let app = build_router(state, args.static_dir.clone());

    let addr: SocketAddr = format!("{}:{}", args.bind, args.port)
        .parse()
        .expect("Invalid bind address/port");

    info!("Infinity Ultra Imperial Controller starting on http://{addr}");
    info!(
        "Safety mode: {} | Demo: {} | Static dir: {} | Data file: {}",
        if read_only {
            "READ-ONLY (unlock in UI to send commands)"
        } else {
            "CONTROL ENABLED"
        },
        args.demo,
        args.static_dir.display(),
        storage::routines_file_path().display()
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app).await.expect("Server error");
}
