use crate::views::{auto::AutoView, device::DeviceView, home::HomeView, manual::ManualView, routines::RoutinesView};
use futures::StreamExt;
use gloo_net::http::Request;
use gloo_net::websocket::{futures::WebSocket, Message};
use gloo_timers::future::TimeoutFuture;
use imperial_protocol::{AppSnapshot, BleConnectionState, ChairCommand, ClientAction};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Auto,
    Manual,
    Routines,
    Device,
}

pub fn send_action(action: ClientAction) {
    spawn_local(async move {
        let _ = Request::post("/api/action")
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(&action).unwrap_or_default())
            .expect("valid request")
            .send()
            .await;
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
    let (snapshot, set_snapshot) = signal(AppSnapshot::default());
    let (tab, set_tab) = signal(Tab::Home);
    let (ws_connected, set_ws_connected) = signal(false);

    // Connect live WebSocket with automatic reconnect.
    Effect::new(move |_| {
        spawn_local(async move {
            loop {
                if let Ok(mut ws) = WebSocket::open(&ws_url()) {
                    set_ws_connected.set(true);
                    while let Some(msg) = ws.next().await {
                        match msg {
                            Ok(Message::Text(txt)) => {
                                if let Ok(snap) = serde_json::from_str::<AppSnapshot>(&txt) {
                                    set_snapshot.set(snap);
                                }
                            }
                            Ok(Message::Bytes(_)) => {}
                            Err(_) => break,
                        }
                    }
                    set_ws_connected.set(false);
                }
                TimeoutFuture::new(1500).await;
            }
        });
    });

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
            BleConnectionState::Connected => s
                .hardware_info
                .as_ref()
                .map(|h| format!("{} · {}", h.model, h.region))
                .unwrap_or_else(|| "BLE Connected".into()),
            BleConnectionState::Demo => "Demo Simulator".into(),
            BleConnectionState::Scanning => "Scanning BLE...".into(),
            BleConnectionState::Connecting => "Connecting BLE...".into(),
            BleConnectionState::Disconnected => "Chair Disconnected".into(),
        }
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
                    <div>
                        <div class="brand-title">"Ultra Imperial"</div>
                        <div class="brand-sub">{conn_label}</div>
                    </div>
                </div>

                <div class="topbar-actions">
                    <button
                        class=move || if snapshot.get().read_only { "pill-btn safe-locked" } else { "pill-btn safe-unlocked" }
                        on:click=move |_| {
                            let next = !snapshot.get().read_only;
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
                        <div class="banner info">
                            <span>{move || snapshot.get().last_error.unwrap_or_default()}</span>
                        </div>
                    </Show>

                    {move || match tab.get() {
                        Tab::Home => view! { <HomeView snapshot=snapshot /> }.into_any(),
                        Tab::Auto => view! { <AutoView snapshot=snapshot /> }.into_any(),
                        Tab::Manual => view! { <ManualView snapshot=snapshot /> }.into_any(),
                        Tab::Routines => view! { <RoutinesView snapshot=snapshot /> }.into_any(),
                        Tab::Device => view! { <DeviceView snapshot=snapshot /> }.into_any(),
                    }}
                </main>
            </div>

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
                                if snapshot.get().routine_run.paused {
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
