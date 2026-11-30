use crate::views::{
    auto::AutoView, device::DeviceView, home::HomeView, manual::ManualView, routines::RoutinesView,
};
use futures::StreamExt;
use gloo_net::http::Request;
use gloo_net::websocket::{futures::WebSocket, Message};
use gloo_timers::future::TimeoutFuture;
use imperial_protocol::{AppSnapshot, BleConnectionState, ChairCommand, ClientAction, Routine};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use serde::Deserialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Auto,
    Manual,
    Routines,
    Device,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AuthState {
    Checking,
    Unauthenticated,
    Authenticated {
        auth_enabled: bool,
        username: Option<String>,
    },
}

#[derive(Debug, Deserialize)]
struct AuthMeResponse {
    auth_enabled: bool,
    authenticated: bool,
    username: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LoginResponse {
    ok: bool,
    username: Option<String>,
    error: Option<String>,
}

pub fn send_action(action: ClientAction) {
    spawn_local(async move {
        if let Ok(req) = Request::post("/api/action")
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(&action).unwrap_or_default())
        {
            if let Ok(resp) = req.send().await {
                if resp.status() == 401 {
                    if let Some(win) = web_sys::window() {
                        let _ = win.location().reload();
                    }
                }
            }
        }
    });
}

pub fn send_cmd(command: ChairCommand) {
    send_action(ClientAction::SendCommand { command });
}

pub fn format_mmss(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn ws_url() -> String {
    let win = web_sys::window().expect("window");
    let loc = win.location();
    let proto = loc.protocol().unwrap_or_else(|_| "http:".into());
    let host = loc.host().unwrap_or_else(|_| "127.0.0.1:3030".into());
    let ws_proto = if proto == "https:" { "wss:" } else { "ws:" };
    format!("{ws_proto}//{host}/ws")
}

#[component]
pub fn App() -> impl IntoView {
    let (auth_state, set_auth_state) = signal(AuthState::Checking);

    Effect::new(move |_| {
        spawn_local(async move {
            match Request::get("/api/auth/me").send().await {
                Ok(resp) => match resp.json::<AuthMeResponse>().await {
                    Ok(me) => {
                        if !me.auth_enabled || me.authenticated {
                            set_auth_state.set(AuthState::Authenticated {
                                auth_enabled: me.auth_enabled,
                                username: me.username,
                            });
                        } else {
                            set_auth_state.set(AuthState::Unauthenticated);
                        }
                    }
                    Err(_) => set_auth_state.set(AuthState::Unauthenticated),
                },
                Err(_) => set_auth_state.set(AuthState::Unauthenticated),
            }
        });
    });

    view! {
        {move || match auth_state.get() {
            AuthState::Checking => view! {
                <div class="auth-shell">
                    <div class="auth-card">
                        <div class="auth-header">
                            <img src="/imperial.svg" alt="Ultra Imperial" class="auth-logo" />
                            <h1 class="auth-title">"Ultra Imperial"</h1>
                            <p class="card-sub">"Checking session..."</p>
                        </div>
                    </div>
                </div>
            }
            .into_any(),
            AuthState::Unauthenticated => view! {
                <LoginView set_auth_state=set_auth_state />
            }
            .into_any(),
            AuthState::Authenticated {
                auth_enabled,
                username,
            } => view! {
                <AuthenticatedApp
                    auth_enabled=auth_enabled
                    username=username
                    set_auth_state=set_auth_state
                />
            }
            .into_any(),
        }}
    }
}

#[component]
fn LoginView(set_auth_state: WriteSignal<AuthState>) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let u = username.get_untracked();
        let p = password.get_untracked();
        if u.trim().is_empty() || p.is_empty() {
            error.set(Some("Enter both username and password.".into()));
            return;
        }
        busy.set(true);
        error.set(None);

        spawn_local(async move {
            let body = serde_json::json!({ "username": u, "password": p }).to_string();
            let result = Request::post("/api/auth/login")
                .header("Content-Type", "application/json")
                .body(body);
            match result {
                Ok(req) => match req.send().await {
                    Ok(resp) => {
                        let status = resp.status();
                        match resp.json::<LoginResponse>().await {
                            Ok(parsed) if status == 200 && parsed.ok => {
                                set_auth_state.set(AuthState::Authenticated {
                                    auth_enabled: true,
                                    username: parsed.username,
                                });
                            }
                            Ok(parsed) => {
                                error.set(Some(
                                    parsed
                                        .error
                                        .unwrap_or_else(|| "Invalid username or password".into()),
                                ));
                                busy.set(false);
                            }
                            Err(_) => {
                                error.set(Some("Unexpected response from server".into()));
                                busy.set(false);
                            }
                        }
                    }
                    Err(_) => {
                        error.set(Some("Unable to reach server. Please try again.".into()));
                        busy.set(false);
                    }
                },
                Err(_) => {
                    error.set(Some("Failed to build login request.".into()));
                    busy.set(false);
                }
            }
        });
    };

    view! {
        <div class="auth-shell">
            <form class="auth-card" on:submit=on_submit>
                <div class="auth-header">
                    <img src="/imperial.svg" alt="Ultra Imperial" class="auth-logo" />
                    <h1 class="auth-title">"Ultra Imperial"</h1>
                    <p class="card-sub">"Sign in to control your massage chair"</p>
                </div>

                {move || {
                    error.get().map(|msg| {
                        view! {
                            <div class="banner danger">
                                <span>{msg}</span>
                            </div>
                        }
                    })
                }}

                <div class="field">
                    <label for="login-username">"Username"</label>
                    <input
                        id="login-username"
                        name="username"
                        class="input"
                        type="text"
                        autocomplete="username"
                        autocapitalize="none"
                        placeholder="admin"
                        prop:value=move || username.get()
                        on:input=move |ev| username.set(event_target_value(&ev))
                    />
                </div>

                <div class="field">
                    <label for="login-password">"Password"</label>
                    <input
                        id="login-password"
                        name="password"
                        class="input"
                        type="password"
                        autocomplete="current-password"
                        placeholder="••••••••"
                        prop:value=move || password.get()
                        on:input=move |ev| password.set(event_target_value(&ev))
                    />
                </div>

                <button class="btn primary" type="submit" disabled=move || busy.get()>
                    {move || if busy.get() { "Signing in..." } else { "Sign In" }}
                </button>
            </form>
        </div>
    }
}

#[component]
fn AuthenticatedApp(
    auth_enabled: bool,
    username: Option<String>,
    set_auth_state: WriteSignal<AuthState>,
) -> impl IntoView {
    let (snapshot, set_snapshot) = signal(AppSnapshot::default());
    let (tab, set_tab) = signal(Tab::Home);
    let (ws_connected, set_ws_connected) = signal(false);
    let pending_draft = RwSignal::new(Option::<Routine>::None);

    let alive = Arc::new(AtomicBool::new(true));
    {
        let alive = Arc::clone(&alive);
        on_cleanup(move || {
            alive.store(false, Ordering::SeqCst);
        });
    }

    // Connect live WebSocket with automatic reconnect while authenticated.
    Effect::new({
        let alive = Arc::clone(&alive);
        move |_| {
            let alive = Arc::clone(&alive);
            spawn_local(async move {
                while alive.load(Ordering::SeqCst) {
                    if let Ok(mut ws) = WebSocket::open(&ws_url()) {
                        set_ws_connected.set(true);
                        while alive.load(Ordering::SeqCst) {
                            match ws.next().await {
                                Some(Ok(Message::Text(txt))) => {
                                    if let Ok(snap) = serde_json::from_str::<AppSnapshot>(&txt) {
                                        set_snapshot.set(snap);
                                    }
                                }
                                Some(Ok(Message::Bytes(_))) => {}
                                Some(Err(_)) | None => break,
                            }
                        }
                        if alive.load(Ordering::SeqCst) {
                            set_ws_connected.set(false);
                        }
                    }
                    if !alive.load(Ordering::SeqCst) {
                        break;
                    }
                    TimeoutFuture::new(1500).await;
                }
            });
        }
    });

    let current_username = RwSignal::new(username.unwrap_or_else(|| "admin".into()));

    let do_logout = {
        let alive = Arc::clone(&alive);
        Callback::new(move |_: ()| {
            alive.store(false, Ordering::SeqCst);
            spawn_local(async move {
                let _ = Request::post("/api/auth/logout").send().await;
                set_auth_state.set(AuthState::Unauthenticated);
            });
        })
    };

    let conn_class = move || match snapshot.get().connection {
        BleConnectionState::Connected => "status-dot connected",
        BleConnectionState::Demo => "status-dot demo",
        BleConnectionState::Scanning | BleConnectionState::Connecting => "status-dot connecting",
        BleConnectionState::Disconnected => "status-dot",
    };

    let conn_label = move || {
        let s = snapshot.get();
        if !ws_connected.get() {
            return "Reconnecting to server...".to_string();
        }
        match s.connection {
            BleConnectionState::Connected => {
                let base = s
                    .hardware_info
                    .as_ref()
                    .map(|h| format!("{} · {}", h.model, h.region))
                    .unwrap_or_else(|| "BLE Connected".into());
                let lq = &s.link_quality;
                match (lq.rssi_dbm, lq.rtt_ms) {
                    (Some(rssi), Some(ms)) => format!("{base} · {rssi} dBm · {ms}ms"),
                    (Some(rssi), None) => format!("{base} · {rssi} dBm"),
                    (None, Some(ms)) => format!("{base} · {} ({ms}ms)", lq.label),
                    (None, None) => base,
                }
            }
            BleConnectionState::Demo => "Demo Simulator · -58 dBm".into(),
            BleConnectionState::Scanning => "Scanning BLE...".into(),
            BleConnectionState::Connecting => "Connecting BLE...".into(),
            BleConnectionState::Disconnected => "Chair Disconnected".into(),
        }
    };

    let sig_bars_class = move || {
        let b = snapshot.get().link_quality.bars;
        format!("sig-bars q{b}")
    };

    let nav_items = [
        (Tab::Home, "🏠", "Home"),
        (Tab::Auto, "✨", "Auto"),
        (Tab::Manual, "🎛️", "Manual"),
        (Tab::Routines, "⏱️", "Routines"),
        (Tab::Device, "📡", "Chair"),
    ];

    view! {
        <div class="app-shell">
            <header class="topbar">
                <div class="brand" on:click=move |_| set_tab.set(Tab::Device) style="cursor:pointer">
                    <span class=conn_class></span>
                    <div style="min-width:0">
                        <div style="display:flex;align-items:center;gap:8px">
                            <div class="brand-title">"Ultra Imperial"</div>
                            <span
                                class=sig_bars_class
                                title=move || {
                                    let lq = snapshot.get().link_quality;
                                    format!(
                                        "BT Signal: {} ({} · {}% link)",
                                        lq.label,
                                        lq.rssi_dbm.map(|r| format!("{r} dBm")).unwrap_or_else(|| "RSSI n/a".into()),
                                        lq.packet_success_pct
                                    )
                                }
                            >
                                <span class={move || if snapshot.get().link_quality.bars >= 1 { "sig-bar b1 on" } else { "sig-bar b1" }}></span>
                                <span class={move || if snapshot.get().link_quality.bars >= 2 { "sig-bar b2 on" } else { "sig-bar b2" }}></span>
                                <span class={move || if snapshot.get().link_quality.bars >= 3 { "sig-bar b3 on" } else { "sig-bar b3" }}></span>
                                <span class={move || if snapshot.get().link_quality.bars >= 4 { "sig-bar b4 on" } else { "sig-bar b4" }}></span>
                            </span>
                        </div>
                        <div class="brand-sub">{conn_label}</div>
                    </div>
                </div>

                <div class="topbar-actions">
                    <button
                        class=move || if snapshot.get().read_only { "pill-btn safe-locked" } else { "pill-btn safe-unlocked" }
                        on:click=move |_| {
                            let next = !snapshot.get_untracked().read_only;
                            send_action(ClientAction::SetReadOnly { read_only: next });
                        }
                    >
                        {move || if snapshot.get().read_only { "🔒 Read-Only" } else { "🔓 Control" }}
                    </button>
                    <button
                        class="pill-btn estop"
                        on:click=move |_| send_action(ClientAction::EmergencyStop)
                    >
                        "STOP"
                    </button>
                    {if auth_enabled {
                        view! {
                            <button
                                class="pill-btn"
                                title=move || format!("Sign out ({})", current_username.get())
                                on:click=move |_| do_logout.run(())
                            >
                                "Sign Out"
                            </button>
                        }
                        .into_any()
                    } else {
                        view! { <span></span> }.into_any()
                    }}
                </div>
            </header>

            <div class="layout-body">
                <aside class="sidebar-nav">
                    {nav_items
                        .into_iter()
                        .map(|(t, icon, label)| {
                            view! {
                                <button
                                    class=move || if tab.get() == t { "nav-item active" } else { "nav-item" }
                                    on:click=move |_| set_tab.set(t)
                                >
                                    <span class="nav-icon">{icon}</span>
                                    <span>{label}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </aside>

                <main class="content">
                    <Show when=move || snapshot.get().status.pinch.any_triggered()>
                        <div class="banner danger">
                            <strong>"Pinch safety sensor triggered! Clear the area around the backrest and legrest."</strong>
                        </div>
                    </Show>

                    <Show when=move || snapshot.get().read_only>
                        <div class="banner warn">
                            <span>"Read-Only Safety Mode active — live telemetry is streaming, writes are locked."</span>
                            <button
                                class="btn sm"
                                on:click=move |_| send_action(ClientAction::SetReadOnly { read_only: false })
                            >
                                "Unlock"
                            </button>
                        </div>
                    </Show>

                    <Show when=move || snapshot.get().last_error.is_some()>
                        <div class="banner danger">
                            <span>{move || snapshot.get().last_error.unwrap_or_default()}</span>
                        </div>
                    </Show>

                    {move || match tab.get() {
                        Tab::Home => view! { <HomeView snapshot=snapshot /> }.into_any(),
                        Tab::Auto => view! {
                            <AutoView
                                snapshot=snapshot
                                set_tab=set_tab
                                pending_draft=pending_draft
                            />
                        }
                        .into_any(),
                        Tab::Manual => view! { <ManualView snapshot=snapshot /> }.into_any(),
                        Tab::Routines => view! {
                            <RoutinesView
                                snapshot=snapshot
                                pending_draft=pending_draft
                            />
                        }
                        .into_any(),
                        Tab::Device => view! {
                            <DeviceView
                                snapshot=snapshot
                                auth_enabled=auth_enabled
                                current_username=current_username
                                on_logout=do_logout
                            />
                        }
                        .into_any(),
                    }}
                </main>
            </div>

            <Show when=move || snapshot.get().capture_run.active>
                <div class="capture-bar">
                    <div class="row-between" style="gap:10px">
                        <div style="display:flex;align-items:center;gap:8px;min-width:0">
                            {move || {
                                let c = snapshot.get().capture_run;
                                if c.cooling_down {
                                    view! { <span>"❄️"</span> }.into_any()
                                } else if c.adjusting {
                                    view! { <span>"⚙️"</span> }.into_any()
                                } else {
                                    view! { <span class="rec-dot"></span> }.into_any()
                                }
                            }}
                            <div style="min-width:0">
                                <div style="font-weight:700;font-size:0.86rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">
                                    {move || {
                                        let c = snapshot.get().capture_run;
                                        if c.cooling_down {
                                            format!(
                                                "Paused Cool-Down ({}/{}) · Next: {}",
                                                c.queue_index + 1,
                                                c.queue_total.max(1),
                                                c.current_program_name.unwrap_or_default()
                                            )
                                        } else if c.adjusting {
                                            format!(
                                                "Auto-Adjust / Skip Scan ({}/{}): {}",
                                                c.queue_index + 1,
                                                c.queue_total.max(1),
                                                c.current_program_name.unwrap_or_default()
                                            )
                                        } else if c.mode == "batch" || c.mode == "probe" {
                                            format!(
                                                "Batch Capture {}/{}: {}",
                                                c.queue_index + 1,
                                                c.queue_total.max(1),
                                                c.current_program_name.unwrap_or_default()
                                            )
                                        } else {
                                            format!(
                                                "Recording: {}",
                                                c.current_program_name.unwrap_or_else(|| "Active Session".into())
                                            )
                                        }
                                    }}
                                </div>
                                <div style="font-size:0.75rem;color:var(--accent)">
                                    {move || {
                                        let c = snapshot.get().capture_run;
                                        if c.cooling_down {
                                            format!(
                                                "{} remaining · motors & heaters paused reclined",
                                                format_mmss(c.cooldown_remaining_secs)
                                            )
                                        } else if c.adjusting {
                                            format!(
                                                "Waiting for massage start ({}s) · 30m timer paused · {} frames",
                                                c.elapsed_secs,
                                                c.frames_recorded
                                            )
                                        } else if (c.mode == "batch" || c.mode == "probe") && c.target_secs > 0 {
                                            let pct = ((c.elapsed_secs as f64 / c.target_secs as f64) * 100.0).clamp(0.0, 100.0);
                                            format!(
                                                "{} / {} ({:.0}%) · {} frames · {} phases",
                                                format_mmss(c.elapsed_secs),
                                                format_mmss(c.target_secs),
                                                pct,
                                                c.frames_recorded,
                                                c.phases_detected
                                            )
                                        } else {
                                            format!(
                                                "{} elapsed · {} frames · {} phases",
                                                format_mmss(c.elapsed_secs),
                                                c.frames_recorded,
                                                c.phases_detected
                                            )
                                        }
                                    }}
                                </div>
                            </div>
                        </div>
                        <div style="display:flex;gap:6px;flex-shrink:0">
                            <Show when=move || tab.get() != Tab::Auto>
                                <button
                                    class="btn sm"
                                    on:click=move |_| set_tab.set(Tab::Auto)
                                >
                                    "Details"
                                </button>
                            </Show>
                            <button
                                class="btn sm danger"
                                on:click=move |_| send_action(ClientAction::StopCapture)
                            >
                                "Stop & Save"
                            </button>
                        </div>
                    </div>
                    <div class="progress-track sm">
                        {move || {
                            let c = snapshot.get().capture_run;
                            if c.cooling_down {
                                let total = c.cooldown_total_secs.max(1);
                                let done = total.saturating_sub(c.cooldown_remaining_secs);
                                let pct = ((done as f64 / total as f64) * 100.0).clamp(0.0, 100.0);
                                view! {
                                    <div class="progress-fill cool" style=format!("width:{pct:.1}%")></div>
                                }.into_any()
                            } else if c.adjusting {
                                view! {
                                    <div class="progress-fill adjust"></div>
                                }.into_any()
                            } else if (c.mode == "batch" || c.mode == "probe") && c.target_secs > 0 {
                                let pct = ((c.elapsed_secs as f64 / c.target_secs as f64) * 100.0).clamp(0.0, 100.0);
                                view! {
                                    <div class="progress-fill" style=format!("width:{pct:.1}%")></div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="progress-fill indeterminate"></div>
                                }.into_any()
                            }
                        }}
                    </div>
                </div>
            </Show>

            <Show when=move || snapshot.get().routine_run.active>
                <div class="routine-bar">
                    <div style="min-width:0">
                        <div style="font-weight:700;font-size:0.86rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">
                            {move || {
                                let r = snapshot.get().routine_run;
                                format!(
                                    "{} · Step {}/{}",
                                    r.routine_name.unwrap_or_default(),
                                    r.step_index + 1,
                                    r.total_steps
                                )
                            }}
                        </div>
                        <div style="font-size:0.75rem;color:var(--teal)">
                            {move || {
                                let r = snapshot.get().routine_run;
                                format!(
                                    "{} ({} left)",
                                    r.step_title,
                                    format_mmss(r.step_remaining_secs)
                                )
                            }}
                        </div>
                    </div>
                    <div style="display:flex;gap:6px;flex-shrink:0">
                        <button
                            class="btn sm"
                            on:click=move |_| {
                                if snapshot.get_untracked().routine_run.paused {
                                    send_action(ClientAction::ResumeRoutine);
                                } else {
                                    send_action(ClientAction::PauseRoutine);
                                }
                            }
                        >
                            {move || if snapshot.get().routine_run.paused { "Resume" } else { "Pause" }}
                        </button>
                        <button
                            class="btn sm"
                            on:click=move |_| send_action(ClientAction::NextRoutineStep)
                        >
                            "Skip"
                        </button>
                        <button
                            class="btn sm danger"
                            on:click=move |_| send_action(ClientAction::StopRoutine)
                        >
                            "Stop"
                        </button>
                    </div>
                </div>
            </Show>

            <nav class="bottom-nav">
                {nav_items
                    .into_iter()
                    .map(|(t, icon, label)| {
                        view! {
                            <button
                                class=move || if tab.get() == t { "nav-item active" } else { "nav-item" }
                                on:click=move |_| set_tab.set(t)
                            >
                                <span class="nav-icon">{icon}</span>
                                <span>{label}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
        </div>
    }
}
