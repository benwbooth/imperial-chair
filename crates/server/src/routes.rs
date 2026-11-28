use crate::ble::ChairController;
use crate::sequencer::RoutineSequencer;
use crate::storage;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Request, State,
    },
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use imperial_protocol::{is_builtin_routine_id, AppSnapshot, ChairCommand, ClientAction};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing::{debug, warn};

#[derive(Clone)]
pub struct AppState {
    pub ctrl: Arc<ChairController>,
    pub seq: Arc<RoutineSequencer>,
}

pub fn build_router(state: AppState, static_dir: PathBuf) -> Router {
    let index_html = static_dir.join("index.html");
    let spa_service = ServeDir::new(static_dir).fallback(ServeFile::new(index_html));

    Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/snapshot", get(get_snapshot))
        .route("/api/action", post(post_action))
        .fallback_service(spa_service)
        .layer(middleware::from_fn(no_stale_nix_cache))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn no_stale_nix_cache(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    // Nix store files carry epoch 1970-01-01 mtimes, which causes browsers to
    // heuristically cache assets for years if Cache-Control is omitted.
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache, must-revalidate"),
    );
    res
}

async fn get_snapshot(State(state): State<AppState>) -> Json<AppSnapshot> {
    Json(state.ctrl.snapshot.read().await.clone())
}

async fn post_action(
    State(state): State<AppState>,
    Json(action): Json<ClientAction>,
) -> impl IntoResponse {
    match handle_action(&state, action).await {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({ "ok": true }))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": e })),
        ),
    }
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: AppState) {
    let mut rx = state.ctrl.tx.subscribe();

    // Immediately send current snapshot on connect.
    let initial = state.ctrl.snapshot.read().await.clone();
    if let Ok(json) = serde_json::to_string(&initial) {
        if socket.send(Message::Text(json.into())).await.is_err() {
            return;
        }
    }

    loop {
        tokio::select! {
            Ok(snap) = rx.recv() => {
                if let Ok(json) = serde_json::to_string(&snap) {
                    if socket.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<ClientAction>(&text) {
                            Ok(action) => {
                                if let Err(e) = handle_action(&state, action).await {
                                    warn!("WS action error: {e}");
                                }
                            }
                            Err(e) => debug!("Ignoring malformed WS message: {e}"),
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
}

pub async fn handle_action(state: &AppState, action: ClientAction) -> Result<(), String> {
    match action {
        ClientAction::Scan => {
            let _ = state.ctrl.scan().await?;
        }
        ClientAction::Connect { address } => {
            state.ctrl.connect(&address).await?;
        }
        ClientAction::Disconnect => {
            state.seq.stop().await;
            state.ctrl.disconnect().await;
        }
        ClientAction::SetReadOnly { read_only } => {
            if read_only {
                state.seq.stop().await;
            }
            state.ctrl.set_read_only(read_only).await;
        }
        ClientAction::SendCommand { command } => {
            state.ctrl.send_command(command).await?;
        }
        ClientAction::EmergencyStop => {
            state.seq.stop().await;
            if !state.ctrl.snapshot.read().await.read_only {
                let _ = state
                    .ctrl
                    .send_command(ChairCommand::Pause { paused: true })
                    .await;
            }
        }
        ClientAction::StartRoutine { routine_id } => {
            let routine = state
                .ctrl
                .snapshot
                .read()
                .await
                .routines
                .iter()
                .find(|r| r.id == routine_id)
                .cloned()
                .ok_or_else(|| format!("Routine '{routine_id}' not found"))?;
            state.seq.start(routine).await?;
        }
        ClientAction::PauseRoutine => {
            state.seq.pause().await;
        }
        ClientAction::ResumeRoutine => {
            state.seq.resume().await;
        }
        ClientAction::StopRoutine => {
            state.seq.stop().await;
        }
        ClientAction::NextRoutineStep => {
            state.seq.skip_step();
        }
        ClientAction::SaveRoutine { routine } => {
            if is_builtin_routine_id(&routine.id) {
                return Err(
                    "Built-in routines are read-only — clone it to save a customized copy.".into(),
                );
            }
            let updated = {
                let mut snap = state.ctrl.snapshot.write().await;
                if let Some(pos) = snap.routines.iter().position(|r| r.id == routine.id) {
                    snap.routines[pos] = routine;
                } else {
                    snap.routines.push(routine);
                }
                snap.routines.clone()
            };
            storage::save_routines(&updated)?;
            state.ctrl.broadcast().await;
        }
        ClientAction::DeleteRoutine { routine_id } => {
            if is_builtin_routine_id(&routine_id) {
                return Err("Built-in routines cannot be deleted.".into());
            }
            let updated = {
                let mut snap = state.ctrl.snapshot.write().await;
                snap.routines.retain(|r| r.id != routine_id);
                snap.routines.clone()
            };
            storage::save_routines(&updated)?;
            state.ctrl.broadcast().await;
        }
    }
    Ok(())
}
