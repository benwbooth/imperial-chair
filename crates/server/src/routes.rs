use crate::auth::{build_session_cookie, is_https_request, AuthManager, SESSION_TTL_SECS};
use crate::ble::ChairController;
use crate::capture::CaptureEngine;
use crate::sequencer::RoutineSequencer;
use crate::storage;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Request, State,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use imperial_protocol::{is_builtin_routine_id, AppSnapshot, ChairCommand, ClientAction};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing::{debug, info, warn};

#[derive(Clone)]
pub struct AppState {
    pub ctrl: Arc<ChairController>,
    pub seq: Arc<RoutineSequencer>,
    pub cap: Arc<CaptureEngine>,
    pub auth: Arc<AuthManager>,
}

pub fn build_router(state: AppState, static_dir: PathBuf) -> Router {
    let index_html = static_dir.join("index.html");
    let touch_icon = static_dir.join("apple-touch-icon.png");
    let spa_service = ServeDir::new(static_dir).fallback(ServeFile::new(index_html));

    let protected = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/snapshot", get(get_snapshot))
        .route("/api/action", post(post_action))
        .route("/api/captures/{id}", get(get_capture_detail))
        .route("/api/auth/credentials", post(post_update_credentials))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .route("/api/auth/me", get(get_auth_me))
        .route("/api/auth/login", post(post_login))
        .route("/api/auth/logout", post(post_logout))
        // Serve the opaque 180x180 PNG for every iOS Safari / WebClip icon probe path
        // so the SPA index.html fallback never replies with text/html to an icon request.
        .route_service("/imperial-app-icon-180.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-precomposed.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-120x120.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-120x120-precomposed.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-152x152.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-152x152-precomposed.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-180x180.png", ServeFile::new(touch_icon.clone()))
        .route_service("/apple-touch-icon-180x180-precomposed.png", ServeFile::new(touch_icon))
        .merge(protected)
        .fallback_service(spa_service)
        .layer(middleware::from_fn(no_stale_nix_cache))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn require_auth(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    if state.auth.validate_headers(req.headers()).await.is_some() {
        return next.run(req).await;
    }
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "ok": false, "error": "Authentication required" })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct UpdateCredentialsRequest {
    current_password: String,
    new_username: String,
    new_password: Option<String>,
}

async fn get_auth_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let auth_enabled = state.auth.is_enabled().await;
    let username = state.auth.validate_headers(&headers).await;
    let authenticated = username.is_some();
    Json(serde_json::json!({
        "auth_enabled": auth_enabled,
        "authenticated": authenticated,
        "username": if auth_enabled { username } else { None },
    }))
}

async fn post_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    if !state.auth.is_enabled().await {
        return (
            StatusCode::OK,
            HeaderMap::new(),
            Json(serde_json::json!({ "ok": true, "username": "local" })),
        );
    }

    if let Some(username) = state
        .auth
        .verify_credentials(&payload.username, &payload.password)
        .await
    {
        let token = state.auth.create_session(username.clone()).await;
        let cookie = build_session_cookie(&token, SESSION_TTL_SECS, is_https_request(&headers));
        let mut resp_headers = HeaderMap::new();
        if let Ok(val) = HeaderValue::from_str(&cookie) {
            resp_headers.insert(header::SET_COOKIE, val);
        }
        info!("User '{username}' signed in");
        return (
            StatusCode::OK,
            resp_headers,
            Json(serde_json::json!({ "ok": true, "username": username })),
        );
    }

    tokio::time::sleep(Duration::from_millis(450)).await;
    warn!("Failed login attempt for username '{}'", payload.username.trim());
    (
        StatusCode::UNAUTHORIZED,
        HeaderMap::new(),
        Json(serde_json::json!({ "ok": false, "error": "Invalid username or password" })),
    )
}

async fn post_update_credentials(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdateCredentialsRequest>,
) -> impl IntoResponse {
    match state
        .auth
        .update_credentials(
            &headers,
            &payload.current_password,
            &payload.new_username,
            payload.new_password.as_deref(),
        )
        .await
    {
        Ok(username) => (
            StatusCode::OK,
            Json(serde_json::json!({ "ok": true, "username": username })),
        ),
        Err(e) => {
            tokio::time::sleep(Duration::from_millis(300)).await;
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": e })),
            )
        }
    }
}

async fn post_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    state.auth.revoke_headers(&headers).await;
    let cookie = build_session_cookie("", 0, is_https_request(&headers));
    let mut resp_headers = HeaderMap::new();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp_headers.insert(header::SET_COOKIE, val);
    }
    (
        StatusCode::OK,
        resp_headers,
        Json(serde_json::json!({ "ok": true })),
    )
}

async fn no_stale_nix_cache(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    // Nix store files carry epoch 1970-01-01 mtimes, which causes browsers and
    // iOS WebClip to mishandle conditional caching if Last-Modified is left set.
    res.headers_mut().remove(header::LAST_MODIFIED);
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache, must-revalidate"),
    );
    res
}

async fn get_snapshot(State(state): State<AppState>) -> Json<AppSnapshot> {
    Json(state.ctrl.snapshot.read().await.clone())
}

async fn get_capture_detail(Path(id): Path<String>) -> impl IntoResponse {
    match storage::load_capture(&id) {
        Ok(mut rec) => {
            // Raw frames are for offline analysis; keep the phone payload small.
            rec.raw_frames.clear();
            (StatusCode::OK, Json(serde_json::json!(rec))).into_response()
        }
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "ok": false, "error": e })),
        )
            .into_response(),
    }
}

async fn post_action(
    State(state): State<AppState>,
    Json(action): Json<ClientAction>,
) -> impl IntoResponse {
    match handle_action(&state, action).await {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({ "ok": true }))),
        Err(e) => {
            {
                let mut snap = state.ctrl.snapshot.write().await;
                snap.last_error = Some(e.clone());
            }
            state.ctrl.broadcast().await;
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": e })),
            )
        }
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
        ClientAction::QueryBoardFirmware => {
            state.ctrl.query_board_firmware().await?;
        }
        ClientAction::ProbeBoardStatus { addr } => {
            state.ctrl.probe_board_status(addr).await?;
        }
        ClientAction::EmergencyStop => {
            state.seq.stop().await;
            state.cap.stop().await;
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
        ClientAction::SetAutoCapture { enabled } => {
            state.cap.set_auto_passive(enabled).await;
        }
        ClientAction::StartPassiveCapture => {
            state.cap.start_passive().await?;
        }
        ClientAction::StopCapture => {
            state.cap.stop().await;
        }
        ClientAction::StartBatchCapture {
            program_ids,
            per_program_mins,
            cooldown_mins,
        } => {
            state
                .cap
                .start_batch(program_ids, per_program_mins, cooldown_mins)
                .await?;
        }
        ClientAction::StartTelemetryProbe => {
            state.cap.start_probe().await?;
        }
        ClientAction::TransformCapture { capture_id } => {
            state.cap.retransform_capture(&capture_id).await?;
        }
        ClientAction::DeleteCapture { capture_id } => {
            state.cap.delete_capture(&capture_id).await?;
        }
    }
    Ok(())
}
