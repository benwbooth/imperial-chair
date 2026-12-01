//! A native client for imperial-server: what the web app does in the
//! browser (sign in, follow the live snapshot over the WebSocket, send
//! actions), for the iOS app (acorn) and any other native front end.
//!
//! Everything runs on the client's own Tokio runtime; callers get answers
//! back as futures (async in Swift) and the live state through
//! [`ImperialListener`]. The session cookie is kept in `data_dir` so the
//! app stays signed in.

use futures_util::{SinkExt, StreamExt};
use imperial_protocol::{AppSnapshot, ChairCommand, ClientAction};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::{client::IntoClientRequest, Message};

#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();

const SESSION_COOKIE: &str = "imperial_session";

#[derive(Debug, thiserror::Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum ClientError {
    /// The server wants a sign-in (or the session ended).
    #[error("Sign in to continue")]
    SignInNeeded,
    /// The server said no, with its reason.
    #[error("{message}")]
    Refused { message: String },
    /// The server couldn't be reached.
    #[error("Can't reach the chair's server: {message}")]
    Offline { message: String },
}

/// How the live connection is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum LinkState {
    Connecting,
    Live,
    /// Lost; retrying (the reason, and seconds until the next try).
    Offline { message: String, retry_secs: u32 },
    /// The session isn't valid any more: sign in again.
    SignInNeeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct AuthStatus {
    /// The server has sign-in turned on.
    pub auth_enabled: bool,
    pub authenticated: bool,
    pub username: Option<String>,
}

/// What the app hears from the live connection.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
pub trait ImperialListener: Send + Sync {
    fn on_snapshot(&self, snapshot: AppSnapshot);
    fn on_link(&self, state: LinkState);
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("imperial-client")
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Object))]
pub struct ImperialClient {
    base: String,
    data_dir: PathBuf,
    http: reqwest::Client,
    token: Mutex<Option<String>>,
    /// Actions for the open WebSocket (faster than a POST each).
    ws_tx: Mutex<Option<mpsc::UnboundedSender<String>>>,
    /// Stops the live connection.
    stop: Mutex<Option<watch::Sender<bool>>>,
    last: Mutex<Option<AppSnapshot>>,
}

#[cfg_attr(feature = "uniffi", uniffi::export(async_runtime = "tokio"))]
impl ImperialClient {
    /// `base_url`: the server ("https://imperial.example.org"); `data_dir`:
    /// where to keep the session between launches.
    #[cfg_attr(feature = "uniffi", uniffi::constructor)]
    pub fn new(base_url: String, data_dir: String) -> Arc<Self> {
        let _ = runtime();
        let data_dir = PathBuf::from(data_dir);
        let token = std::fs::read_to_string(data_dir.join("imperial-session")).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .build()
            .expect("http client");
        Arc::new(ImperialClient {
            base: base_url.trim_end_matches('/').to_string(),
            data_dir,
            http,
            token: Mutex::new(token),
            ws_tx: Mutex::new(None),
            stop: Mutex::new(None),
            last: Mutex::new(None),
        })
    }

    pub fn base_url(&self) -> String {
        self.base.clone()
    }

    /// Whether the server needs a sign-in and whether we have one.
    pub async fn auth_status(&self) -> Result<AuthStatus, ClientError> {
        let v: serde_json::Value = self.get_json("/api/auth/me").await?;
        Ok(AuthStatus {
            auth_enabled: v["auth_enabled"].as_bool().unwrap_or(true),
            authenticated: v["authenticated"].as_bool().unwrap_or(false),
            username: v["username"].as_str().map(String::from),
        })
    }

    pub async fn sign_in(&self, username: String, password: String) -> Result<(), ClientError> {
        let resp = self
            .http
            .post(self.url("/api/auth/login"))
            .json(&serde_json::json!({ "username": username.trim(), "password": password }))
            .send()
            .await
            .map_err(offline)?;
        let token = resp
            .headers()
            .get_all(reqwest::header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .find_map(|c| c.split(';').next()?.trim().strip_prefix(&format!("{SESSION_COOKIE}=")).map(String::from));
        let ok = resp.status().is_success();
        let v: serde_json::Value = resp.json().await.unwrap_or_default();
        if !ok {
            return Err(ClientError::Refused { message: v["error"].as_str().unwrap_or("Sign-in failed").into() });
        }
        // No cookie when the server has sign-in turned off: nothing to keep.
        self.set_token(token);
        Ok(())
    }

    pub async fn sign_out(&self) -> Result<(), ClientError> {
        let _ = self.authed(self.http.post(self.url("/api/auth/logout"))).send().await;
        self.set_token(None);
        self.stop_live();
        Ok(())
    }

    /// Change the sign-in name and (optionally) password.
    pub async fn update_credentials(&self, current_password: String, new_username: String, new_password: Option<String>) -> Result<(), ClientError> {
        let body = serde_json::json!({ "current_password": current_password, "new_username": new_username, "new_password": new_password });
        self.post_json("/api/auth/credentials", body).await.map(|_| ())
    }

    /// The current state, once (the live connection sends it as it changes).
    pub async fn snapshot(&self) -> Result<AppSnapshot, ClientError> {
        let s: AppSnapshot = self.get_json("/api/snapshot").await?;
        *self.last.lock().unwrap() = Some(s.clone());
        Ok(s)
    }

    /// The last snapshot seen, if any.
    pub fn last_snapshot(&self) -> Option<AppSnapshot> {
        self.last.lock().unwrap().clone()
    }

    /// Do something on the chair or server; errors carry the server's reason.
    pub async fn send(&self, action: ClientAction) -> Result<(), ClientError> {
        let body = serde_json::to_value(&action).map_err(|e| ClientError::Refused { message: e.to_string() })?;
        self.post_json("/api/action", body).await.map(|_| ())
    }

    /// A chair command (button press), through the WebSocket when it's open.
    pub async fn command(&self, command: ChairCommand) -> Result<(), ClientError> {
        let action = ClientAction::SendCommand { command };
        if let Some(tx) = self.ws_tx.lock().unwrap().clone() {
            if let Ok(text) = serde_json::to_string(&action) {
                if tx.send(text).is_ok() {
                    return Ok(());
                }
            }
        }
        self.send(action).await
    }

    /// Follow the live snapshot until `stop_live` (reconnecting with backoff).
    pub fn start_live(self: Arc<Self>, listener: Arc<dyn ImperialListener>) {
        self.stop_live();
        let (stop_tx, stop_rx) = watch::channel(false);
        *self.stop.lock().unwrap() = Some(stop_tx);
        let me = self.clone();
        runtime().spawn(async move { me.live_loop(listener, stop_rx).await });
    }

    pub fn stop_live(&self) {
        if let Some(s) = self.stop.lock().unwrap().take() {
            let _ = s.send(true);
        }
        *self.ws_tx.lock().unwrap() = None;
    }
}

impl ImperialClient {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    fn ws_url(&self) -> String {
        let rest = self.base.strip_prefix("https://").map(|r| format!("wss://{r}")).or_else(|| self.base.strip_prefix("http://").map(|r| format!("ws://{r}")));
        format!("{}/ws", rest.unwrap_or_else(|| self.base.clone()))
    }

    fn cookie(&self) -> Option<String> {
        self.token.lock().unwrap().as_ref().map(|t| format!("{SESSION_COOKIE}={t}"))
    }

    fn set_token(&self, token: Option<String>) {
        let path = self.data_dir.join("imperial-session");
        match &token {
            Some(t) => {
                let _ = std::fs::create_dir_all(&self.data_dir);
                let _ = std::fs::write(&path, t);
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
        *self.token.lock().unwrap() = token;
    }

    fn authed(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match self.cookie() {
            Some(c) => req.header(reqwest::header::COOKIE, c),
            None => req,
        }
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, ClientError> {
        let resp = self.authed(self.http.get(self.url(path))).send().await.map_err(offline)?;
        check(resp).await?.json().await.map_err(|e| ClientError::Refused { message: format!("unexpected reply: {e}") })
    }

    async fn post_json(&self, path: &str, body: serde_json::Value) -> Result<serde_json::Value, ClientError> {
        let resp = self.authed(self.http.post(self.url(path))).json(&body).send().await.map_err(offline)?;
        Ok(check(resp).await?.json().await.unwrap_or_default())
    }

    async fn live_loop(self: Arc<Self>, listener: Arc<dyn ImperialListener>, mut stop: watch::Receiver<bool>) {
        let mut backoff = 1u32;
        loop {
            if *stop.borrow() {
                return;
            }
            listener.on_link(LinkState::Connecting);
            match self.live_once(&listener, &mut stop).await {
                Ok(()) => return, // stopped
                Err(ClientError::SignInNeeded) => {
                    listener.on_link(LinkState::SignInNeeded);
                    return;
                }
                Err(e) => {
                    listener.on_link(LinkState::Offline { message: e.to_string(), retry_secs: backoff });
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_secs(backoff as u64)) => {}
                        _ = stop.changed() => return,
                    }
                    backoff = (backoff * 2).min(30);
                }
            }
        }
    }

    /// One WebSocket session: Ok when stopped, Err when it dropped.
    async fn live_once(&self, listener: &Arc<dyn ImperialListener>, stop: &mut watch::Receiver<bool>) -> Result<(), ClientError> {
        // The WebSocket upgrade can't say "sign in" clearly: ask first.
        let st = self.auth_status().await?;
        if st.auth_enabled && !st.authenticated {
            return Err(ClientError::SignInNeeded);
        }
        let mut req = self.ws_url().into_client_request().map_err(|e| ClientError::Offline { message: e.to_string() })?;
        if let Some(c) = self.cookie() {
            req.headers_mut().insert("Cookie", c.parse().map_err(|_| ClientError::SignInNeeded)?);
        }
        let (ws, _) = tokio_tungstenite::connect_async(req).await.map_err(|e| ClientError::Offline { message: e.to_string() })?;
        let (mut sink, mut stream) = ws.split();
        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        *self.ws_tx.lock().unwrap() = Some(tx);
        listener.on_link(LinkState::Live);
        let result = loop {
            tokio::select! {
                _ = stop.changed() => break Ok(()),
                out = rx.recv() => {
                    if let Some(text) = out {
                        if sink.send(Message::Text(text.into())).await.is_err() {
                            break Err(ClientError::Offline { message: "connection lost".into() });
                        }
                    }
                }
                msg = stream.next() => match msg {
                    Some(Ok(Message::Text(t))) => {
                        if let Ok(s) = serde_json::from_str::<AppSnapshot>(&t) {
                            *self.last.lock().unwrap() = Some(s.clone());
                            listener.on_snapshot(s);
                        }
                    }
                    Some(Ok(Message::Ping(p))) => { let _ = sink.send(Message::Pong(p)).await; }
                    Some(Ok(Message::Close(_))) | None => break Err(ClientError::Offline { message: "the server closed the connection".into() }),
                    Some(Err(e)) => break Err(ClientError::Offline { message: e.to_string() }),
                    _ => {}
                }
            }
        };
        *self.ws_tx.lock().unwrap() = None;
        result
    }
}

fn offline(e: reqwest::Error) -> ClientError {
    ClientError::Offline { message: e.without_url().to_string() }
}

async fn check(resp: reqwest::Response) -> Result<reqwest::Response, ClientError> {
    match resp.status() {
        s if s.is_success() => Ok(resp),
        reqwest::StatusCode::UNAUTHORIZED => Err(ClientError::SignInNeeded),
        _ => {
            let v: serde_json::Value = resp.json().await.unwrap_or_default();
            Err(ClientError::Refused { message: v["error"].as_str().unwrap_or("The server refused").into() })
        }
    }
}

/// Block on a future from a synchronous caller (tests, tools).
pub fn block_on<F: std::future::Future>(f: F) -> F::Output {
    runtime().block_on(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ws_urls() {
        let c = ImperialClient::new("https://imperial.example.org/".into(), "/nonexistent".into());
        assert_eq!(c.ws_url(), "wss://imperial.example.org/ws");
        let c = ImperialClient::new("http://127.0.0.1:8792".into(), "/nonexistent".into());
        assert_eq!(c.ws_url(), "ws://127.0.0.1:8792/ws");
    }
}
