use crate::app::send_action;
use gloo_net::http::Request;
use imperial_protocol::{AppSnapshot, BleConnectionState, ClientAction};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Deserialize)]
struct UpdateCredentialsResp {
    ok: bool,
    username: Option<String>,
    error: Option<String>,
}

#[component]
pub fn DeviceView(
    snapshot: ReadSignal<AppSnapshot>,
    auth_enabled: bool,
    current_username: RwSignal<String>,
    on_logout: Callback<()>,
) -> impl IntoView {
    let (manual_mac, set_manual_mac) = signal("5C:F8:38:42:A0:7D".to_string());

    view! {
        <div class="desktop-cols-2">
            <section class="card">
                <div class="card-header">
                    <div>
                        <h2 class="card-title">"Bluetooth LE Connection"</h2>
                        <p class="card-sub">"Cross-platform btleplug (Linux BlueZ / macOS / Windows)"</p>
                    </div>
                    <button
                        class="btn primary sm"
                        on:click=move |_| send_action(ClientAction::Scan)
                    >
                        {move || if snapshot.get().connection == BleConnectionState::Scanning { "Scanning..." } else { "🔍 Scan BLE" }}
                    </button>
                </div>

                <div class="link-strip">
                    <div style="display:flex;align-items:center;gap:10px">
                        <span class=move || format!("sig-bars q{}", snapshot.get().link_quality.bars)>
                            <span class={move || if snapshot.get().link_quality.bars >= 1 { "sig-bar b1 on" } else { "sig-bar b1" }}></span>
                            <span class={move || if snapshot.get().link_quality.bars >= 2 { "sig-bar b2 on" } else { "sig-bar b2" }}></span>
                            <span class={move || if snapshot.get().link_quality.bars >= 3 { "sig-bar b3 on" } else { "sig-bar b3" }}></span>
                            <span class={move || if snapshot.get().link_quality.bars >= 4 { "sig-bar b4 on" } else { "sig-bar b4" }}></span>
                        </span>
                        <div>
                            <div style="font-size:0.84rem;font-weight:700">
                                {move || format!("BT Signal: {}", snapshot.get().link_quality.label)}
                            </div>
                            <div class="card-sub">
                                {move || {
                                    let lq = snapshot.get().link_quality;
                                    let rssi = lq
                                        .rssi_dbm
                                        .map(|r| format!("{r} dBm"))
                                        .unwrap_or_else(|| "RSSI pending".into());
                                    let rtt = lq
                                        .rtt_ms
                                        .map(|m| format!("{m} ms"))
                                        .unwrap_or_else(|| "—".into());
                                    format!("{rssi} · Latency {rtt} · {}% link ({} frames)", lq.packet_success_pct, lq.rx_frames)
                                }}
                            </div>
                        </div>
                    </div>
                    <span class=move || {
                        match snapshot.get().link_quality.bars {
                            4 => "badge success",
                            3 => "badge teal",
                            2 => "badge",
                            1 => "badge danger",
                            _ => "badge",
                        }
                    }>
                        {move || {
                            let lq = snapshot.get().link_quality;
                            lq.rssi_dbm
                                .map(|r| format!("{r} dBm"))
                                .unwrap_or_else(|| lq.label)
                        }}
                    </span>
                </div>

                <div class="row-between" style="gap:8px">
                    <input
                        class="input"
                        placeholder="MAC Address (e.g. 5C:F8:38:42:A0:7D)"
                        prop:value=manual_mac
                        on:input=move |ev| set_manual_mac.set(event_target_value(&ev))
                    />
                    <Show
                        when=move || snapshot.get().connection == BleConnectionState::Connected
                        fallback=move || {
                            view! {
                                <button
                                    class="btn teal sm"
                                    style="flex-shrink:0"
                                    on:click=move |_| send_action(ClientAction::Connect { address: manual_mac.get() })
                                >
                                    "Connect"
                                </button>
                            }
                        }
                    >
                        <button
                            class="btn danger sm"
                            style="flex-shrink:0"
                            on:click=move |_| send_action(ClientAction::Disconnect)
                        >
                            "Disconnect"
                        </button>
                    </Show>
                </div>

                <For
                    each=move || snapshot.get().discovered_devices
                    key=|d| d.address.clone()
                    children=move |dev| {
                        let addr = dev.address.clone();
                        view! {
                            <div class="row-between" style="padding:8px 10px;border-radius:10px;background:rgba(10,16,29,0.55);border:1px solid var(--border)">
                                <div>
                                    <div style="font-weight:700;font-size:0.86rem">
                                        {dev.name}
                                        {if dev.is_rtmsg {
                                            view! { <span class="badge teal" style="margin-left:6px">"RTMSG"</span> }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                    </div>
                                    <div class="card-sub">
                                        {format!("{} · RSSI {} dBm", dev.address, dev.rssi.unwrap_or(0))}
                                    </div>
                                </div>
                                <button
                                    class="btn sm"
                                    on:click=move |_| send_action(ClientAction::Connect { address: addr.clone() })
                                >
                                    "Connect"
                                </button>
                            </div>
                        }
                    }
                />
            </section>

            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">"Warranty-Safe Guardrails"</h2>
                    <span class="badge success">"Active"</span>
                </div>
                <ul style="margin:0;padding-left:18px;font-size:0.82rem;color:var(--muted);line-height:1.6">
                    <li>"Only standard GATT service "<code>"0000fff0"</code>" ("<code>"0000fff1"</code>" write / "<code>"0734594a"</code>" notify) is ever accessed."</li>
                    <li>"Jieli audio/OTA service "<code>"0000ae00"</code>" is hard-blocked in code."</li>
                    <li>"Firmware upgrade ("<code>"0x60xx"</code>") and flash-write ("<code>"0x0241-0x0243"</code>") opcodes cannot be constructed."</li>
                    <li>"Only verified official "<code>"0x2001"</code>" runtime commands and read-only status/version queries are sent."</li>
                    <li>"16 pinch-safety sensors are monitored continuously; any trigger pauses custom routines."</li>
                </ul>
            </section>
        </div>

        <div class="desktop-cols-2">
            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">"Chair Hardware & Subsystems"</h2>
                    <span class="badge accent">
                        {move || {
                            snapshot
                                .get()
                                .hardware_info
                                .map(|h| format!("{} · {}", h.model, h.region))
                                .unwrap_or_else(|| "Awaiting 0x5106".into())
                        }}
                    </span>
                </div>
                <For
                    each=move || snapshot.get().board_versions
                    key=|b| b.addr
                    children=move |b| {
                        view! {
                            <div class="row-between" style="font-size:0.82rem;padding:5px 0;border-bottom:1px solid rgba(148,163,184,0.08)">
                                <span>{b.name}</span>
                                <span class="badge">{b.version}</span>
                            </div>
                        }
                    }
                />
                <div class="row-between" style="margin-top:10px;gap:10px;flex-wrap:wrap">
                    <div class="card-sub">
                        "Each board can describe its own firmware: version, board type and how much memory the program occupies. The chair cannot read the firmware itself back out."
                    </div>
                    <button
                        class="btn sm"
                        title="Sends the read-only info request the official app uses when it lists board versions. Nothing is changed on the chair."
                        on:click=move |_| send_action(ClientAction::QueryBoardFirmware)
                    >
                        "Ask boards about their firmware"
                    </button>
                </div>
                <For
                    each=move || snapshot.get().board_firmware
                    key=|b| (b.addr, b.version.clone(), b.device_id)
                    children=move |b| {
                        view! {
                            <div class="row-between" style="font-size:0.8rem;padding:5px 0;border-bottom:1px solid rgba(148,163,184,0.08)">
                                <span title=format!("Program memory 0x{:08X}–0x{:08X}; bootloader 0x{:08X}–0x{:08X}", b.app_start, b.app_end, b.boot_start, b.boot_end)>
                                    {b.name.clone()}
                                </span>
                                <span style="display:flex;gap:6px;align-items:center">
                                    <span class="badge" title="Board type id, as the vendor's update server identifies it">{format!("type {}", b.device_id)}</span>
                                    <span class="badge" title="Size of the program area in the board's memory">{format!("{} KB", b.app_size_kb())}</span>
                                    <span class="badge accent">{format!("v{}", b.version)}</span>
                                </span>
                            </div>
                        }
                    }
                />
            </section>

            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">"Pinch Safety Sensors (16)"</h2>
                    <span class=move || if snapshot.get().status.pinch.any_triggered() { "badge danger" } else { "badge success" }>
                        {move || if snapshot.get().status.pinch.any_triggered() { "TRIGGERED" } else { "All Clear" }}
                    </span>
                </div>
                <div class="grid-3">
                    {move || {
                        let p = snapshot.get().status.pinch;
                        let items = [
                            ("Back", p.back),
                            ("Cabinet", p.cabinet),
                            ("Left Arm", p.left_hand),
                            ("Right Arm", p.right_hand),
                            ("L Leg Angle", p.left_leg_angle),
                            ("R Leg Angle", p.right_leg_angle),
                            ("Leg Side", p.leg_side),
                            ("Seat/Crotch", p.crotch),
                            ("Leg Total", p.leg_summary),
                            ("Foot Bottom", p.foot_bottom),
                            ("Leg Rear", p.leg_back),
                            ("Leg L-Down", p.leg_left_down),
                            ("Leg L-Up", p.leg_left_up),
                            ("Leg R-Down", p.leg_right_down),
                            ("Leg R-Up", p.leg_right_up),
                            ("Leg Mid", p.leg_mid),
                        ];
                        items
                            .into_iter()
                            .map(|(name, trig)| {
                                view! {
                                    <div class=if trig { "sensor-chip triggered" } else { "sensor-chip" }>
                                        {name}
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </section>
        </div>

        <section class="card">
            <div class="card-header">
                <h2 class="card-title">"Live Protocol Packet Log"</h2>
                <span class="card-sub">"Most recent 60 frames"</span>
            </div>
            <div class="hex-log">
                <For
                    each=move || {
                        let mut v = snapshot.get().recent_packets;
                        v.reverse();
                        v
                    }
                    key=|p| (p.timestamp_ms, p.hex.clone())
                    children=move |p| {
                        let cls = if p.direction == "TX" { "hex-line hex-tx" } else { "hex-line hex-rx" };
                        view! {
                            <div class=cls>
                                <strong>{format!("[{}] {}: ", p.direction, p.summary)}</strong>
                                <span>{p.hex}</span>
                            </div>
                        }
                    }
                />
            </div>
        </section>

        {if auth_enabled {
            view! {
                <AccountSecurityCard
                    current_username=current_username
                    on_logout=on_logout
                />
            }
            .into_any()
        } else {
            view! { <div></div> }.into_any()
        }}
    }
}

#[component]
fn AccountSecurityCard(
    current_username: RwSignal<String>,
    on_logout: Callback<()>,
) -> impl IntoView {
    let current_password = RwSignal::new(String::new());
    let new_username = RwSignal::new(current_username.get_untracked());
    let new_password = RwSignal::new(String::new());
    let confirm_password = RwSignal::new(String::new());
    let status_msg = RwSignal::new(Option::<(bool, String)>::None);
    let busy = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let cur_pw = current_password.get_untracked();
        let next_user = new_username.get_untracked().trim().to_string();
        let next_pw = new_password.get_untracked();
        let confirm_pw = confirm_password.get_untracked();

        if cur_pw.is_empty() {
            status_msg.set(Some((false, "Enter your current password.".into())));
            return;
        }
        if next_user.is_empty() {
            status_msg.set(Some((false, "Username cannot be empty.".into())));
            return;
        }
        if !next_pw.is_empty() && next_pw != confirm_pw {
            status_msg.set(Some((false, "New passwords do not match.".into())));
            return;
        }
        if !next_pw.is_empty() && next_pw.len() < 4 {
            status_msg.set(Some((
                false,
                "New password must be at least 4 characters.".into(),
            )));
            return;
        }

        busy.set(true);
        status_msg.set(None);

        spawn_local(async move {
            let body = serde_json::json!({
                "current_password": cur_pw,
                "new_username": next_user,
                "new_password": if next_pw.is_empty() { None } else { Some(next_pw) },
            })
            .to_string();

            let req = Request::post("/api/auth/credentials")
                .header("Content-Type", "application/json")
                .body(body);

            match req {
                Ok(r) => match r.send().await {
                    Ok(resp) => {
                        let code = resp.status();
                        match resp.json::<UpdateCredentialsResp>().await {
                            Ok(parsed) if code == 200 && parsed.ok => {
                                if let Some(u) = parsed.username {
                                    current_username.set(u.clone());
                                    new_username.set(u);
                                }
                                current_password.set(String::new());
                                new_password.set(String::new());
                                confirm_password.set(String::new());
                                status_msg.set(Some((
                                    true,
                                    "Credentials saved. Other signed-in devices have been signed out.".into(),
                                )));
                            }
                            Ok(parsed) => {
                                status_msg.set(Some((
                                    false,
                                    parsed
                                        .error
                                        .unwrap_or_else(|| "Failed to update credentials.".into()),
                                )));
                            }
                            Err(_) => {
                                status_msg.set(Some((
                                    false,
                                    "Unexpected response from server.".into(),
                                )));
                            }
                        }
                    }
                    Err(_) => {
                        status_msg.set(Some((false, "Failed to reach server.".into())));
                    }
                },
                Err(_) => {
                    status_msg.set(Some((false, "Failed to build request.".into())));
                }
            }
            busy.set(false);
        });
    };

    view! {
        <section class="card">
            <div class="card-header">
                <div>
                    <h2 class="card-title">"Account & Security"</h2>
                    <p class="card-sub">
                        {move || format!("Signed in as {} · Credentials persist across restarts", current_username.get())}
                    </p>
                </div>
                <button
                    class="btn danger sm"
                    on:click=move |_| on_logout.run(())
                >
                    "Sign Out"
                </button>
            </div>

            {move || {
                status_msg.get().map(|(ok, msg)| {
                    let cls = if ok { "banner info" } else { "banner danger" };
                    view! {
                        <div class=cls>
                            <span>{msg}</span>
                        </div>
                    }
                })
            }}

            <form style="display:flex;flex-direction:column;gap:10px" on:submit=on_submit>
                <div class="grid-2">
                    <div class="field">
                        <label for="acct-cur-pw">"Current Password"</label>
                        <input
                            id="acct-cur-pw"
                            class="input"
                            type="password"
                            autocomplete="current-password"
                            placeholder="Enter current password"
                            prop:value=move || current_password.get()
                            on:input=move |ev| current_password.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="field">
                        <label for="acct-new-user">"Username"</label>
                        <input
                            id="acct-new-user"
                            class="input"
                            type="text"
                            autocomplete="username"
                            autocapitalize="none"
                            prop:value=move || new_username.get()
                            on:input=move |ev| new_username.set(event_target_value(&ev))
                        />
                    </div>
                </div>

                <div class="grid-2">
                    <div class="field">
                        <label for="acct-new-pw">"New Password (optional)"</label>
                        <input
                            id="acct-new-pw"
                            class="input"
                            type="password"
                            autocomplete="new-password"
                            placeholder="Leave blank to keep current"
                            prop:value=move || new_password.get()
                            on:input=move |ev| new_password.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="field">
                        <label for="acct-confirm-pw">"Confirm New Password"</label>
                        <input
                            id="acct-confirm-pw"
                            class="input"
                            type="password"
                            autocomplete="new-password"
                            placeholder="Repeat new password"
                            prop:value=move || confirm_password.get()
                            on:input=move |ev| confirm_password.set(event_target_value(&ev))
                        />
                    </div>
                </div>

                <div style="display:flex;justify-content:flex-end">
                    <button class="btn primary sm" type="submit" disabled=move || busy.get()>
                        {move || if busy.get() { "Saving..." } else { "Save Credentials" }}
                    </button>
                </div>
            </form>
        </section>
    }
}
