mod auth;
mod ble;
mod capture;
mod demo;
mod routes;
mod sequencer;
mod storage;

use auth::AuthManager;
use ble::ChairController;
use capture::CaptureEngine;
use clap::Parser;
use routes::{build_router, AppState};
use sequencer::RoutineSequencer;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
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

    /// Login username for the web UI and API.
    #[arg(long, env = "IMPERIAL_USERNAME", default_value = "admin")]
    username: String,

    /// Login password for the web UI and API (defaults to "admin").
    #[arg(long, env = "IMPERIAL_PASSWORD", default_value = "admin")]
    password: String,

    /// Disable login authentication entirely (not recommended on shared networks).
    #[arg(long, env = "IMPERIAL_NO_AUTH")]
    no_auth: bool,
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
    let captures = storage::load_capture_summaries();

    let ctrl = ChairController::new(args.demo, read_only, routines, captures);
    ctrl.spawn_link_supervisor();
    let seq = RoutineSequencer::new(ctrl.clone());
    let cap = CaptureEngine::new(ctrl.clone(), seq.clone());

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

    let auth = Arc::new(AuthManager::new(
        args.username.clone(),
        if args.no_auth {
            None
        } else {
            Some(args.password.clone())
        },
    ));

    let state = AppState {
        ctrl,
        seq,
        cap,
        auth: auth.clone(),
    };
    let app = build_router(state, args.static_dir.clone());

    let addr: SocketAddr = format!("{}:{}", args.bind, args.port)
        .parse()
        .expect("Invalid bind address/port");

    info!("Infinity Ultra Imperial Controller starting on http://{addr}");
    info!(
        "Auth: {} | Safety mode: {} | Demo: {} | Static dir: {} | Data file: {}",
        match auth.configured_username().await {
            Some(u) => format!("ENABLED (user '{u}')"),
            None => "DISABLED".into(),
        },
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
