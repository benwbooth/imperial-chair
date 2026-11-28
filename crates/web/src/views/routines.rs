use crate::app::{format_mmss, send_action};
use imperial_protocol::{
    AppSnapshot, ClientAction, FocusZone, LowerMechTechnique, MassageTechnique, MassageWidth,
    Routine, RoutineStep, StepMode, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use leptos::prelude::*;

fn blank_step(n: usize) -> RoutineStep {
    RoutineStep {
        title: format!("Stage {n}"),
        duration_secs: 240,
        mode: StepMode::Manual {
            upper_technique: MassageTechnique::Knead,
            lower_technique: Some(LowerMechTechnique::Knead),
            focus_zone: FocusZone::Whole,
            width: MassageWidth::Medium,
            speed: 3,
            strength_4d: 3,
        },
        zero_gravity: 1,
        heat_back: 2,
        heat_foot: 1,
        air_all: 3,
        foot_rollers: 2,
        calf_rollers: 2,
    }
}

fn new_routine_template(count: usize) -> Routine {
    Routine {
        id: format!("custom-{}", count + 1),
        name: format!("Custom Program {}", count + 1),
        description: "Multi-stage custom massage sequence".into(),
        power_off_at_end: false,
        steps: vec![blank_step(1), blank_step(2)],
    }
}

fn tech_to_str(t: MassageTechnique) -> &'static str {
    match t {
        MassageTechnique::Knead => "knead",
        MassageTechnique::Tap => "tap",
        MassageTechnique::Knock => "knock",
        MassageTechnique::Shiatsu => "shiatsu",
        MassageTechnique::Sync => "sync",
        MassageTechnique::Shiatsu4D => "shiatsu_4d",
        _ => "knead",
    }
}

fn str_to_tech(s: &str) -> MassageTechnique {
    match s {
        "tap" => MassageTechnique::Tap,
        "knock" => MassageTechnique::Knock,
        "shiatsu" => MassageTechnique::Shiatsu,
        "sync" => MassageTechnique::Sync,
        "shiatsu_4d" => MassageTechnique::Shiatsu4D,
        _ => MassageTechnique::Knead,
    }
}

fn update_editing(set_editing: WriteSignal<Option<Routine>>, f: impl FnOnce(&mut Routine)) {
    set_editing.update(|opt| {
        if let Some(r) = opt.as_mut() {
            f(r);
        }
    });
}

#[component]
pub fn RoutinesView(snapshot: ReadSignal<AppSnapshot>) -> impl IntoView {
    let (editing, set_editing) = signal::<Option<Routine>>(None);

    view! {
        <Show
            when=move || editing.get().is_some()
            fallback=move || {
                view! {
                    <section class="card">
                        <div class="card-header">
                            <div>
                                <h2 class="card-title">"Custom Choreographed Routines"</h2>
                                <p class="card-sub">
                                    "Multi-stage timed sequences run in the Rust server — stays running even if your phone sleeps"
                                </p>
                            </div>
                            <button
                                class="btn primary sm"
                                on:click=move |_| {
                                    let count = snapshot.get().routines.len();
                                    set_editing.set(Some(new_routine_template(count)));
                                }
                            >
                                "+ New Routine"
                            </button>
                        </div>

                        <For
                            each=move || snapshot.get().routines
                            key=|r| r.id.clone()
                            children=move |routine| {
                                let rid_run = routine.id.clone();
                                let rid_del = routine.id.clone();
                                let rid_chk = routine.id.clone();
                                let routine_for_edit = routine.clone();
                                let total = routine.total_secs();
                                let steps = routine.steps.clone();
                                view! {
                                    <div class="card" style="background:rgba(10,16,29,0.55)">
                                        <div class="row-between">
                                            <div>
                                                <div style="font-weight:700;font-size:0.98rem">{routine.name.clone()}</div>
                                                <div class="card-sub">{routine.description.clone()}</div>
                                            </div>
                                            <span class="badge teal">{format_mmss(total)}</span>
                                        </div>

                                        <div style="display:flex;flex-wrap:wrap;gap:6px">
                                            {steps
                                                .into_iter()
                                                .enumerate()
                                                .map(|(i, s)| {
                                                    view! {
                                                        <span class="badge">
                                                            {format!("{}. {} ({}m)", i + 1, s.title, (s.duration_secs + 59) / 60)}
                                                        </span>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>

                                        <div style="display:flex;gap:8px;flex-wrap:wrap">
                                            <button
                                                class=move || {
                                                    if snapshot.get().routine_run.routine_id.as_deref() == Some(rid_chk.as_str()) {
                                                        "btn teal sm"
                                                    } else {
                                                        "btn primary sm"
                                                    }
                                                }
                                                on:click=move |_| {
                                                    send_action(ClientAction::StartRoutine { routine_id: rid_run.clone() });
                                                }
                                            >
                                                "▶ Run Routine"
                                            </button>
                                            <button
                                                class="btn sm"
                                                on:click=move |_| set_editing.set(Some(routine_for_edit.clone()))
                                            >
                                                "✏️ Edit"
                                            </button>
                                            <button
                                                class="btn sm danger"
                                                on:click=move |_| {
                                                    send_action(ClientAction::DeleteRoutine { routine_id: rid_del.clone() });
                                                }
                                            >
                                                "🗑 Delete"
                                            </button>
                                        </div>
                                    </div>
                                }
                            }
                        />
                    </section>
                }
            }
        >
            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">"Routine Builder"</h2>
                    <div style="display:flex;gap:8px">
                        <button class="btn sm" on:click=move |_| set_editing.set(None)>
                            "Cancel"
                        </button>
                        <button
                            class="btn primary sm"
                            on:click=move |_| {
                                if let Some(r) = editing.get() {
                                    send_action(ClientAction::SaveRoutine { routine: r });
                                    set_editing.set(None);
                                }
                            }
                        >
                            "💾 Save Routine"
                        </button>
                    </div>
                </div>

                <div class="grid-2">
                    <div class="field">
                        <label>"Routine Name"</label>
                        <input
                            class="input"
                            prop:value=move || editing.get().map(|r| r.name).unwrap_or_default()
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                update_editing(set_editing, |r| r.name = v);
                            }
                        />
                    </div>
                    <div class="field">
                        <label>"Description"</label>
                        <input
                            class="input"
                            prop:value=move || editing.get().map(|r| r.description).unwrap_or_default()
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                update_editing(set_editing, |r| r.description = v);
                            }
                        />
                    </div>
                </div>

                <label style="display:flex;align-items:center;gap:8px;font-size:0.84rem;cursor:pointer">
                    <input
                        type="checkbox"
                        prop:checked=move || editing.get().map(|r| r.power_off_at_end).unwrap_or(false)
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            update_editing(set_editing, |r| r.power_off_at_end = checked);
                        }
                    />
                    "Power off and return chair upright when routine completes"
                </label>

                <div class="row-between" style="margin-top:6px">
                    <h3 class="card-title">"Stages"</h3>
                    <button
                        class="btn sm teal"
                        on:click=move |_| {
                            update_editing(set_editing, |r| {
                                let n = r.steps.len() + 1;
                                r.steps.push(blank_step(n));
                            });
                        }
                    >
                        "+ Add Stage"
                    </button>
                </div>

                {move || {
                    let steps = editing.get().map(|r| r.steps).unwrap_or_default();
                    let len = steps.len();
                    steps
                        .into_iter()
                        .enumerate()
                        .map(|(idx, step)| {
                            let is_auto = matches!(step.mode, StepMode::Auto { .. });
                            let cur_auto_id = match step.mode {
                                StepMode::Auto { program_id } => program_id,
                                _ => 1,
                            };
                            let (cur_tech, cur_speed, cur_4d) = match step.mode {
                                StepMode::Manual { upper_technique, speed, strength_4d, .. } => {
                                    (tech_to_str(upper_technique), speed, strength_4d)
                                }
                                _ => ("knead", 3, 3),
                            };
                            view! {
                                <div class="card" style="background:rgba(10,16,29,0.65)">
                                    <div class="row-between">
                                        <strong>{format!("Stage {}", idx + 1)}</strong>
                                        <div style="display:flex;gap:6px">
                                            <button
                                                class="btn sm"
                                                disabled=idx == 0
                                                on:click=move |_| {
                                                    update_editing(set_editing, |r| {
                                                        if idx > 0 && idx < r.steps.len() {
                                                            r.steps.swap(idx, idx - 1);
                                                        }
                                                    });
                                                }
                                            >"↑"</button>
                                            <button
                                                class="btn sm"
                                                disabled=idx + 1 >= len
                                                on:click=move |_| {
                                                    update_editing(set_editing, |r| {
                                                        if idx + 1 < r.steps.len() {
                                                            r.steps.swap(idx, idx + 1);
                                                        }
                                                    });
                                                }
                                            >"↓"</button>
                                            <button
                                                class="btn sm danger"
                                                disabled=len <= 1
                                                on:click=move |_| {
                                                    update_editing(set_editing, |r| {
                                                        if r.steps.len() > 1 && idx < r.steps.len() {
                                                            r.steps.remove(idx);
                                                        }
                                                    });
                                                }
                                            >"✕"</button>
                                        </div>
                                    </div>

                                    <div class="grid-2">
                                        <div class="field">
                                            <label>"Stage Title"</label>
                                            <input
                                                class="input"
                                                prop:value=step.title.clone()
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.title = v; });
                                                }
                                            />
                                        </div>
                                        <div class="field">
                                            <label>"Duration (minutes)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="1"
                                                max="30"
                                                prop:value=((step.duration_secs / 60).max(1)).to_string()
                                                on:input=move |ev| {
                                                    if let Ok(mins) = event_target_value(&ev).parse::<u32>() {
                                                        update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.duration_secs = mins.clamp(1, 30) * 60; });
                                                    }
                                                }
                                            />
                                        </div>
                                    </div>

                                    <div class="grid-2">
                                        <div class="field">
                                            <label>"Mode Type"</label>
                                            <select
                                                class="select"
                                                on:change=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    update_editing(set_editing, |r| {
                                                        if let Some(s) = r.steps.get_mut(idx) {
                                                            if v == "auto" {
                                                                s.mode = StepMode::Auto { program_id: 1 };
                                                            } else {
                                                                s.mode = StepMode::Manual {
                                                                    upper_technique: MassageTechnique::Knead,
                                                                    lower_technique: Some(LowerMechTechnique::Knead),
                                                                    focus_zone: FocusZone::Whole,
                                                                    width: MassageWidth::Medium,
                                                                    speed: 3,
                                                                    strength_4d: 3,
                                                                };
                                                            }
                                                        }
                                                    });
                                                }
                                            >
                                                <option value="manual" selected=!is_auto>"Manual Syner-D"</option>
                                                <option value="auto" selected=is_auto>"Auto Program"</option>
                                            </select>
                                        </div>

                                        {if is_auto {
                                            view! {
                                                <div class="field">
                                                    <label>"Auto Program"</label>
                                                    <select
                                                        class="select"
                                                        on:change=move |ev| {
                                                            if let Ok(id) = event_target_value(&ev).parse::<u8>() {
                                                                update_editing(set_editing, |r| {
                                                                    if let Some(s) = r.steps.get_mut(idx) {
                                                                        s.mode = StepMode::Auto { program_id: id };
                                                                    }
                                                                });
                                                            }
                                                        }
                                                    >
                                                        {ULTRA_IMPERIAL_AUTO_PROGRAMS.iter().map(|p| {
                                                            view! {
                                                                <option value=p.id.to_string() selected=p.id == cur_auto_id>{p.name}</option>
                                                            }
                                                        }).collect_view()}
                                                    </select>
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div class="field">
                                                    <label>"Technique"</label>
                                                    <select
                                                        class="select"
                                                        on:change=move |ev| {
                                                            let t = str_to_tech(&event_target_value(&ev));
                                                            update_editing(set_editing, |r| {
                                                                if let Some(s) = r.steps.get_mut(idx) {
                                                                    if let StepMode::Manual { upper_technique, .. } = &mut s.mode {
                                                                        *upper_technique = t;
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    >
                                                        <option value="knead" selected=cur_tech == "knead">"Knead"</option>
                                                        <option value="tap" selected=cur_tech == "tap">"Tap"</option>
                                                        <option value="knock" selected=cur_tech == "knock">"Knock"</option>
                                                        <option value="shiatsu" selected=cur_tech == "shiatsu">"Shiatsu"</option>
                                                        <option value="sync" selected=cur_tech == "sync">"Sync"</option>
                                                        <option value="shiatsu_4d" selected=cur_tech == "shiatsu_4d">"4D Shiatsu"</option>
                                                    </select>
                                                </div>
                                            }.into_any()
                                        }}
                                    </div>

                                    <div class="grid-3">
                                        <div class="field">
                                            <label>"Zero-G (0-2)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="0"
                                                max="2"
                                                prop:value=step.zero_gravity.to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                        update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.zero_gravity = v.min(2); });
                                                    }
                                                }
                                            />
                                        </div>
                                        <div class="field">
                                            <label>"Back Heat (0-3)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="0"
                                                max="3"
                                                prop:value=step.heat_back.to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                        update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.heat_back = v.min(3); });
                                                    }
                                                }
                                            />
                                        </div>
                                        <div class="field">
                                            <label>"Airbags (0-5)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="0"
                                                max="5"
                                                prop:value=step.air_all.to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                        update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.air_all = v.min(5); });
                                                    }
                                                }
                                            />
                                        </div>
                                        <div class="field">
                                            <label>"Foot Rollers (0-3)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="0"
                                                max="3"
                                                prop:value=step.foot_rollers.to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                        update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.foot_rollers = v.min(3); });
                                                    }
                                                }
                                            />
                                        </div>
                                        <div class="field">
                                            <label>"Calf Rollers (0-3)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="0"
                                                max="3"
                                                prop:value=step.calf_rollers.to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                        update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.calf_rollers = v.min(3); });
                                                    }
                                                }
                                            />
                                        </div>
                                        <div class="field">
                                            <label>{if is_auto { "Foot Heat (0-3)" } else { "Speed / 4D (1-5)" }}</label>
                                            {if is_auto {
                                                view! {
                                                    <input
                                                        class="input"
                                                        type="number"
                                                        min="0"
                                                        max="3"
                                                        prop:value=step.heat_foot.to_string()
                                                        on:input=move |ev| {
                                                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                                update_editing(set_editing, |r| if let Some(s) = r.steps.get_mut(idx) { s.heat_foot = v.min(3); });
                                                            }
                                                        }
                                                    />
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <input
                                                        class="input"
                                                        type="number"
                                                        min="1"
                                                        max="5"
                                                        prop:value=cur_4d.max(cur_speed).to_string()
                                                        on:input=move |ev| {
                                                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                                let clamped = v.clamp(1, 5);
                                                                update_editing(set_editing, |r| {
                                                                    if let Some(s) = r.steps.get_mut(idx) {
                                                                        if let StepMode::Manual { speed, strength_4d, .. } = &mut s.mode {
                                                                            *speed = clamped;
                                                                            *strength_4d = clamped;
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                        }
                                                    />
                                                }.into_any()
                                            }}
                                        </div>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </section>
        </Show>
    }
}
