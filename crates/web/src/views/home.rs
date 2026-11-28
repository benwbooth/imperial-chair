use crate::app::{format_mmss, send_action, send_cmd};
use imperial_protocol::{
    ActuatorAxis, ActuatorDirection, AppSnapshot, ChairCommand, ClientAction, HeatZone,
    ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use leptos::prelude::*;

#[component]
pub fn HomeView(snapshot: ReadSignal<AppSnapshot>) -> impl IntoView {
    let status = move || snapshot.get().status;

    let active_mode_label = move || {
        let st = status();
        if !st.powered_on {
            return "Standby".to_string();
        }
        if st.paused {
            return "Paused".to_string();
        }
        if st.auto_program_id > 0 {
            if let Some(p) = ULTRA_IMPERIAL_AUTO_PROGRAMS
                .iter()
                .find(|p| p.id == st.auto_program_id)
            {
                return format!("Auto: {}", p.name);
            }
            return format!("Auto Program #{}", st.auto_program_id);
        }
        if st.upper_manual_mode > 0 || st.lower_manual_mode > 0 {
            return format!(
                "Manual Syner-D (Up #{}, Low #{})",
                st.upper_manual_mode, st.lower_manual_mode
            );
        }
        "Ready".to_string()
    };

    let hold_btn = |label: &'static str, axis: ActuatorAxis, dir: ActuatorDirection| {
        view! {
            <button
                class="btn"
                on:pointerdown=move |_| send_cmd(ChairCommand::Actuator { axis, direction: dir })
                on:pointerup=move |_| send_cmd(ChairCommand::Actuator { axis, direction: ActuatorDirection::Stop })
                on:pointercancel=move |_| send_cmd(ChairCommand::Actuator { axis, direction: ActuatorDirection::Stop })
                on:pointerleave=move |_| send_cmd(ChairCommand::Actuator { axis, direction: ActuatorDirection::Stop })
            >
                {label}
            </button>
        }
    };

    view! {
        <section class="hero-card">
            <div class="hero-top">
                <div>
                    <div class="badge accent">{active_mode_label}</div>
                    <div style="margin-top:10px;font-size:0.84rem;color:var(--muted)">
                        {move || {
                            let st = status();
                            format!(
                                "4D Level {} · Zero-G {} · Back Heat {} · Foot Heat {}",
                                st.strength_4d, st.zero_gravity, st.heat_back, st.heat_foot
                            )
                        }}
                    </div>
                </div>
                <div style="text-align:right">
                    <div class="hero-timer">
                        {move || format_mmss(status().remain_seconds as u32)}
                    </div>
                    <div style="font-size:0.74rem;color:var(--muted);margin-top:4px">
                        {move || format!("Timer: {} min", status().timer_minutes())}
                    </div>
                </div>
            </div>

            <div class="grid-3">
                <button
                    class=move || if status().powered_on { "btn primary" } else { "btn teal" }
                    on:click=move |_| {
                        let on = !status().powered_on;
                        send_cmd(ChairCommand::Power { on });
                    }
                >
                    {move || if status().powered_on { "⏻ Power Off" } else { "⏻ Power On" }}
                </button>
                <button
                    class=move || if status().paused { "btn active" } else { "btn" }
                    on:click=move |_| {
                        let paused = !status().paused;
                        send_cmd(ChairCommand::Pause { paused });
                    }
                >
                    {move || if status().paused { "▶ Resume" } else { "⏸ Pause" }}
                </button>
                <button
                    class="btn danger"
                    on:click=move |_| send_action(ClientAction::EmergencyStop)
                >
                    "⏹ Stop All"
                </button>
            </div>
        </section>

        <div class="desktop-cols-2">
            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">"Zero Gravity & Posture"</h2>
                    <span class="badge">{move || format!("ZG {}", status().zero_gravity)}</span>
                </div>
                <div class="seg-row">
                    {[(0u8, "Upright"), (1u8, "Zero-G 1"), (2u8, "Zero-G 2")]
                        .into_iter()
                        .map(|(pos, label)| {
                            view! {
                                <button
                                    class=move || if status().zero_gravity == pos { "seg-btn active" } else { "seg-btn" }
                                    on:click=move |_| send_cmd(ChairCommand::ZeroGravity { position: pos })
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <p class="card-sub">"Press & hold to adjust angle (releases stop automatically):"</p>
                <div class="grid-2">
                    {hold_btn("⬆ Backrest Up", ActuatorAxis::Backrest, ActuatorDirection::UpOrExtend)}
                    {hold_btn("⬇ Backrest Recline", ActuatorAxis::Backrest, ActuatorDirection::DownOrRetract)}
                    {hold_btn("⬆ Footrest Up", ActuatorAxis::Footrest, ActuatorDirection::UpOrExtend)}
                    {hold_btn("⬇ Footrest Down", ActuatorAxis::Footrest, ActuatorDirection::DownOrRetract)}
                    {hold_btn("↔ Leg Extend", ActuatorAxis::LegExtension, ActuatorDirection::UpOrExtend)}
                    {hold_btn("↔ Leg Retract", ActuatorAxis::LegExtension, ActuatorDirection::DownOrRetract)}
                </div>
            </section>

            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">"Quick Comfort & Environment"</h2>
                </div>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"Back Heat"</span>
                        <span class="badge">{move || format!("Level {}", status().heat_back)}</span>
                    </div>
                    <div class="seg-row">
                        {(0u8..=3).map(|lvl| {
                            view! {
                                <button
                                    class=move || if status().heat_back == lvl { "seg-btn active" } else { "seg-btn" }
                                    on:click=move |_| send_cmd(ChairCommand::Heat { zone: HeatZone::Back, level: lvl })
                                >
                                    {if lvl == 0 { "Off".to_string() } else { lvl.to_string() }}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"Foot Heat"</span>
                        <span class="badge">{move || format!("Level {}", status().heat_foot)}</span>
                    </div>
                    <div class="seg-row">
                        {(0u8..=3).map(|lvl| {
                            view! {
                                <button
                                    class=move || if status().heat_foot == lvl { "seg-btn active" } else { "seg-btn" }
                                    on:click=move |_| send_cmd(ChairCommand::Heat { zone: HeatZone::Foot, level: lvl })
                                >
                                    {if lvl == 0 { "Off".to_string() } else { lvl.to_string() }}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"Speaker Volume"</span>
                        <span class="badge">{move || format!("{}", status().volume)}</span>
                    </div>
                    <div class="seg-row">
                        {[0u8, 2, 4, 6, 8, 9].into_iter().map(|vol| {
                            view! {
                                <button
                                    class=move || if status().volume == vol { "seg-btn active" } else { "seg-btn" }
                                    on:click=move |_| send_cmd(ChairCommand::Volume { level: vol })
                                >
                                    {if vol == 0 { "Mute".to_string() } else { vol.to_string() }}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="grid-2" style="margin-top:4px">
                    <button
                        class=move || if status().led_on { "btn active" } else { "btn" }
                        on:click=move |_| send_cmd(ChairCommand::LedLights { on: !status().led_on })
                    >
                        {move || if status().led_on { "💡 LED On" } else { "💡 LED Off" }}
                    </button>
                    <button
                        class=move || if status().sleep_mode { "btn active" } else { "btn" }
                        on:click=move |_| send_cmd(ChairCommand::SleepMode { on: !status().sleep_mode })
                    >
                        {move || if status().sleep_mode { "🌙 Sleep Mode On" } else { "🌙 Sleep Mode Off" }}
                    </button>
                    <button
                        class=move || if status().voice_control { "btn active" } else { "btn" }
                        on:click=move |_| send_cmd(ChairCommand::VoiceControl { on: !status().voice_control })
                    >
                        {move || if status().voice_control { "🎙️ Voice On" } else { "🎙️ Voice Off" }}
                    </button>
                    <button
                        class=move || if status().rocking_chair { "btn active" } else { "btn" }
                        on:click=move |_| send_cmd(ChairCommand::RockingChair { on: !status().rocking_chair })
                    >
                        {move || if status().rocking_chair { "🪑 Rocking On" } else { "🪑 Rocking Off" }}
                    </button>
                </div>
            </section>
        </div>
    }
}
