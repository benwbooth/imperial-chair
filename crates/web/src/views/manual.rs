use crate::app::send_cmd;
use imperial_protocol::{
    ActuatorAxis, ActuatorDirection, AirbagZone, AppSnapshot, ChairCommand, FocusZone, HeatZone,
    LowerMechTechnique, MassageTechnique, MassageWidth, MechSelector,
};
use leptos::prelude::*;

#[component]
pub fn ManualView(snapshot: ReadSignal<AppSnapshot>) -> impl IntoView {
    let (mech, set_mech) = signal(MechSelector::Upper);
    let status = move || snapshot.get().status;

    let upper_techs = [
        (MassageTechnique::Knead, "Knead", 1u8),
        (MassageTechnique::Tap, "Tap", 3),
        (MassageTechnique::Knock, "Knock", 4),
        (MassageTechnique::Shiatsu, "Shiatsu", 10),
        (MassageTechnique::Sync, "Sync", 5),
        (MassageTechnique::Shiatsu4D, "4D Shiatsu", 26),
        (MassageTechnique::KneadReverse, "Rev. Knead", 2),
        (MassageTechnique::KneadRub, "Rub Knead", 7),
        (MassageTechnique::TappingRhythm, "Rhythm Tap", 13),
        (MassageTechnique::TappingVariable, "Var. Tap", 25),
        (MassageTechnique::Tuina, "Tuina", 14),
        (MassageTechnique::BoneRelax, "Decompress", 11),
    ];

    let lower_techs = [
        (LowerMechTechnique::Knead, "Lower Knead", 1u8),
        (LowerMechTechnique::Tap, "Lower Tap", 3),
        (LowerMechTechnique::Knock, "Lower Knock", 4),
        (LowerMechTechnique::Sync, "Lower Sync", 5),
    ];

    let air_zones: [(&'static str, AirbagZone, fn(&imperial_protocol::ChairStatus) -> u8); 7] = [
        ("All Airbags", AirbagZone::All, |s| s.air_all_level),
        ("Shoulder", AirbagZone::Shoulder, |s| s.air_shoulder_level),
        ("Arms", AirbagZone::Arm, |s| s.air_arm_level),
        ("Back", AirbagZone::Back, |s| s.air_back_level),
        ("Hips / Seat", AirbagZone::Hips, |s| s.air_hip_level),
        ("Calves / Legs", AirbagZone::CalfLeg, |s| s.air_leg_level),
        ("Feet", AirbagZone::Foot, |s| s.air_foot_level),
    ];

    view! {
        <div class="desktop-cols-2">
            <section class="card">
                <div class="card-header">
                    <div>
                        <h2 class="card-title">"Infinity Control · Syner-D Dual Mech"</h2>
                        <p class="card-sub">"Control Upper and Lower mechanisms independently"</p>
                    </div>
                </div>

                <div title="Live from the chair: where each back mechanism is on its track, and whether its kneading motor is turning.">
                    {[("Upper mech", true), ("Lower mech", false)]
                        .into_iter()
                        .map(|(label, upper)| {
                            let pct = move || {
                                let m = status().mechs;
                                if upper { m.upper_track_pct() } else { m.lower_track_pct() }
                            };
                            view! {
                                <div class="zone-row">
                                    <div class="row-between">
                                        <span style="font-size:0.84rem;font-weight:600">{label}</span>
                                        <span style="display:flex;gap:6px;align-items:center">
                                            <Show when=move || {
                                                let m = status().mechs;
                                                if upper { m.upper_kneading } else { m.lower_kneading }
                                            }>
                                                <span class="badge teal" title="Its kneading motor is turning right now">"● kneading"</span>
                                            </Show>
                                            <Show when=move || {
                                                let m = status().mechs;
                                                if upper { m.upper_travelling } else { m.lower_travelling }
                                            }>
                                                <span class="badge accent" title="It is moving along its track right now">"↕ travelling"</span>
                                            </Show>
                                            <Show when=move || !upper && status().mechs.lower_percussing>
                                                <span class="badge teal" title="A built-in program has this mech tapping or knocking on one spot. The chair shows the passage, not each burst, and not which of the two it is.">"● tapping in place"</span>
                                            </Show>
                                            <span
                                                class="badge"
                                                title=if upper {
                                                    "Position on its track: 0% is the neck end, 100% the bottom of its travel"
                                                } else {
                                                    "Position on its track: 0% is the top of the lower section, 100% the bottom"
                                                }
                                            >
                                                {move || format!("{}%", pct())}
                                            </span>
                                        </span>
                                    </div>
                                    <div class="progress-track sm">
                                        <div class="progress-fill" style=move || format!("width:{}%", pct())></div>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                    <div class="zone-row">
                        <div class="row-between">
                            <span style="font-size:0.84rem;font-weight:600">"Recline"</span>
                            <span style="display:flex;gap:6px;align-items:center">
                                <span class="badge" title="Backrest: 0% upright, 100% fully reclined">
                                    {move || format!("Backrest {}%", status().mechs.backrest.min(200) / 2)}
                                </span>
                                <span class="badge" title="Legrest: 0% down, 100% fully raised">
                                    {move || format!("Legrest {}%", status().mechs.legrest.min(200) / 2)}
                                </span>
                            </span>
                        </div>
                        <div class="card-sub">
                            "The chair reports kneading and position for each mech. In built-in programs it also shows when the lower mech taps on one spot; other tapping and knocking is not reported."
                        </div>
                    </div>
                </div>

                <div class="seg-row">
                    {[
                        (MechSelector::Upper, "Upper Mech"),
                        (MechSelector::Lower, "Lower Mech"),
                        (MechSelector::Both, "Both Sync"),
                    ]
                    .into_iter()
                    .map(|(m, label)| {
                        view! {
                            <button
                                class=move || if mech.get() == m { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| set_mech.set(m)
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
                </div>

                <Show
                    when=move || mech.get() != MechSelector::Lower
                    fallback=move || {
                        view! {
                            <div class="grid-2">
                                {lower_techs
                                    .into_iter()
                                    .map(|(tech, label, code)| {
                                        view! {
                                            <button
                                                class=move || if status().lower_manual_mode == code { "btn active" } else { "btn" }
                                                on:click=move |_| send_cmd(ChairCommand::LowerTechnique { technique: tech })
                                            >
                                                {label}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    }
                >
                    <div class="grid-3">
                        {upper_techs
                            .into_iter()
                            .map(|(tech, label, code)| {
                                view! {
                                    <button
                                        class=move || if status().upper_manual_mode == code { "btn sm active" } else { "btn sm" }
                                        on:click=move |_| send_cmd(ChairCommand::UpperTechnique { technique: tech })
                                    >
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </Show>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"Focus Zone"</span>
                        <span class="badge">
                            {move || format!("Up:{} · Low:{}", status().upper_focus_zone, status().lower_focus_zone)}
                        </span>
                    </div>
                    <div class="seg-row">
                        {[
                            (FocusZone::Whole, "Whole", 1u8),
                            (FocusZone::Partial, "Partial", 2),
                            (FocusZone::Point, "Point", 3),
                        ]
                        .into_iter()
                        .map(|(zone, label, code)| {
                            view! {
                                <button
                                    class=move || {
                                        let cur = if mech.get() == MechSelector::Lower {
                                            status().lower_focus_zone
                                        } else {
                                            status().upper_focus_zone
                                        };
                                        if cur == code { "seg-btn active" } else { "seg-btn" }
                                    }
                                    on:click=move |_| send_cmd(ChairCommand::FocusZone { mech: mech.get(), zone })
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                    </div>
                    <div class="grid-2" style="margin-top:6px">
                        <button
                            class="btn sm"
                            on:pointerdown=move |_| send_cmd(ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::UpOrExtend })
                            on:pointerup=move |_| send_cmd(ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::Stop })
                            on:pointercancel=move |_| send_cmd(ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::Stop })
                        >
                            "⬆ Move Mech Up"
                        </button>
                        <button
                            class="btn sm"
                            on:pointerdown=move |_| send_cmd(ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::DownOrRetract })
                            on:pointerup=move |_| send_cmd(ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::Stop })
                            on:pointercancel=move |_| send_cmd(ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::Stop })
                        >
                            "⬇ Move Mech Down"
                        </button>
                    </div>
                </div>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"Roller Width"</span>
                    </div>
                    <div class="seg-row">
                        {[
                            (MassageWidth::Narrow, "Narrow", 1u8),
                            (MassageWidth::Medium, "Medium", 2),
                            (MassageWidth::Wide, "Wide", 3),
                        ]
                        .into_iter()
                        .map(|(width, label, code)| {
                            view! {
                                <button
                                    class=move || if status().width_level == code { "seg-btn active" } else { "seg-btn" }
                                    on:click=move |_| send_cmd(ChairCommand::Width { width })
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                    </div>
                </div>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"Mech Speed"</span>
                        <span class="badge">
                            {move || format!("Up:{} · Low:{}", status().upper_speed, status().lower_speed)}
                        </span>
                    </div>
                    <div class="seg-row">
                        {(1u8..=5).map(|lvl| {
                            view! {
                                <button
                                    class=move || {
                                        let cur = if mech.get() == MechSelector::Lower {
                                            status().lower_speed
                                        } else {
                                            status().upper_speed
                                        };
                                        if cur == lvl { "seg-btn active" } else { "seg-btn" }
                                    }
                                    on:click=move |_| send_cmd(ChairCommand::Speed { mech: mech.get(), level: lvl })
                                >
                                    {lvl.to_string()}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="zone-row">
                    <div class="row-between">
                        <span style="font-size:0.84rem;font-weight:600">"4D Depth Intensity"</span>
                        <span class="badge">{move || format!("Level {}", status().strength_4d)}</span>
                    </div>
                    <div class="seg-row">
                        {(0u8..=5).map(|lvl| {
                            view! {
                                <button
                                    class=move || if status().strength_4d == lvl { "seg-btn active" } else { "seg-btn" }
                                    on:click=move |_| send_cmd(ChairCommand::Strength4D { level: lvl })
                                >
                                    {if lvl == 0 { "Off".to_string() } else { lvl.to_string() }}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </section>

            <div style="display:flex;flex-direction:column;gap:14px">
                <section class="card">
                    <div class="card-header">
                        <h2 class="card-title">"Airbag Compression Zones"</h2>
                        <button
                            class="btn sm danger"
                            on:click=move |_| send_cmd(ChairCommand::AirbagToggle { zone: AirbagZone::All, on: false })
                        >
                            "All Off"
                        </button>
                    </div>
                    {air_zones
                        .into_iter()
                        .map(|(label, zone, getter)| {
                            view! {
                                <div class="zone-row">
                                    <div class="row-between">
                                        <span style="font-size:0.84rem;font-weight:600">{label}</span>
                                        <span style="display:flex;gap:6px;align-items:center">
                                            <Show when=move || {
                                                let a = status().air_live;
                                                match zone {
                                                    AirbagZone::All => a.any(),
                                                    AirbagZone::Shoulder | AirbagZone::Arm => a.shoulder,
                                                    AirbagZone::Back => a.back,
                                                    AirbagZone::Hips => a.hips,
                                                    AirbagZone::CalfLeg => a.calf_leg,
                                                    AirbagZone::Foot => a.foot,
                                                }
                                            }>
                                                <span class="badge teal" title="Valves for this zone are open right now">"● inflating"</span>
                                            </Show>
                                            <span class="badge">{move || format!("{}", getter(&status()))}</span>
                                        </span>
                                    </div>
                                    <div class="seg-row">
                                        {(0u8..=5).map(|lvl| {
                                            view! {
                                                <button
                                                    class=move || if getter(&status()) == lvl { "seg-btn active" } else { "seg-btn" }
                                                    on:click=move |_| send_cmd(ChairCommand::AirbagStrength { zone, level: lvl })
                                                >
                                                    {if lvl == 0 { "Off".to_string() } else { lvl.to_string() }}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </section>

                <section class="card">
                    <h2 class="card-title">"Rollers & Heat"</h2>

                    <div class="zone-row">
                        <div class="row-between">
                            <span style="font-size:0.84rem;font-weight:600">"Foot Rollers (Reflexology)"</span>
                            <span class="badge">{move || format!("{}", status().foot_roller_speed)}</span>
                        </div>
                        <div class="seg-row">
                            {(0u8..=3).map(|lvl| {
                                view! {
                                    <button
                                        class=move || if status().foot_roller_speed == lvl { "seg-btn active" } else { "seg-btn" }
                                        on:click=move |_| send_cmd(ChairCommand::FootRollers { speed: lvl })
                                    >
                                        {if lvl == 0 { "Off".to_string() } else { lvl.to_string() }}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    <div class="zone-row">
                        <div class="row-between">
                            <span style="font-size:0.84rem;font-weight:600">"Calf Rollers & Oscillation"</span>
                            <span class="badge">{move || format!("{}", status().calf_roller_speed)}</span>
                        </div>
                        <div class="seg-row">
                            {(0u8..=3).map(|lvl| {
                                view! {
                                    <button
                                        class=move || if status().calf_roller_speed == lvl { "seg-btn active" } else { "seg-btn" }
                                        on:click=move |_| send_cmd(ChairCommand::CalfRollers { speed: lvl })
                                    >
                                        {if lvl == 0 { "Off".to_string() } else { lvl.to_string() }}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    <div class="zone-row">
                        <div class="row-between">
                            <span style="font-size:0.84rem;font-weight:600">"Back Heat"</span>
                            <span class="badge">{move || format!("{}", status().heat_back)}</span>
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
                            <span class="badge">{move || format!("{}", status().heat_foot)}</span>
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
                </section>
            </div>
        </div>
    }
}
