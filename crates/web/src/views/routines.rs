use crate::app::{format_mmss, send_action};
use imperial_protocol::{blank_step, clone_routine, new_routine_template, 
    default_starter_routines, is_builtin_routine_id, routine_from_auto_program,
    scale_step_durations_to_minutes, AppSnapshot, ClientAction, FocusZone, LowerMechTechnique,
    MassageTechnique, MassageWidth, Routine, RoutineStep, StepMode, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use imperial_protocol::{AirbagLevels, ReclinePose, TrackRange};
use leptos::prelude::*;


fn tech_to_str(t: MassageTechnique) -> &'static str {
    match t {
        MassageTechnique::Knead => "knead",
        MassageTechnique::Tap => "tap",
        MassageTechnique::Knock => "knock",
        MassageTechnique::Shiatsu => "shiatsu",
        MassageTechnique::Sync => "sync",
        MassageTechnique::Shiatsu4D => "shiatsu_4d",
        MassageTechnique::KneadReverse => "knead_reverse",
        MassageTechnique::KneadRub => "knead_rub",
        MassageTechnique::TappingRhythm => "tapping_rhythm",
        MassageTechnique::Tuina => "tuina",
        _ => "knead",
    }
}

fn tech_label(t: MassageTechnique) -> &'static str {
    match t {
        MassageTechnique::Knead => "Knead",
        MassageTechnique::Tap => "Tap",
        MassageTechnique::Knock => "Knock",
        MassageTechnique::Shiatsu => "Shiatsu",
        MassageTechnique::Sync => "Sync (Knead + Tap)",
        MassageTechnique::Shiatsu4D => "4D Shiatsu",
        MassageTechnique::KneadReverse => "Reverse Knead",
        MassageTechnique::KneadRub => "Knead & Rub",
        MassageTechnique::TappingRhythm => "Rhythm Tap",
        MassageTechnique::TappingVariable => "Variable Tap",
        MassageTechnique::Tuina => "Tuina",
        MassageTechnique::BoneRelax => "Bone Relax",
    }
}

fn lower_tech_label(t: Option<LowerMechTechnique>) -> &'static str {
    match t {
        Some(LowerMechTechnique::Knead) => "Knead",
        Some(LowerMechTechnique::Tap) => "Tap",
        Some(LowerMechTechnique::Knock) => "Knock",
        Some(LowerMechTechnique::Sync) => "Sync",
        None => "Off",
    }
}

fn zone_label(z: FocusZone) -> &'static str {
    match z {
        FocusZone::Whole => "Whole Track",
        FocusZone::Partial => "Partial Zone",
        FocusZone::Point => "Point Focus",
    }
}

fn width_label(w: MassageWidth) -> &'static str {
    match w {
        MassageWidth::Narrow => "Narrow",
        MassageWidth::Medium => "Medium",
        MassageWidth::Wide => "Wide",
    }
}

fn auto_program_name(id: u8) -> &'static str {
    ULTRA_IMPERIAL_AUTO_PROGRAMS
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.name)
        .unwrap_or("Auto Program")
}

fn str_to_tech(s: &str) -> MassageTechnique {
    match s {
        "tap" => MassageTechnique::Tap,
        "knock" => MassageTechnique::Knock,
        "shiatsu" => MassageTechnique::Shiatsu,
        "sync" => MassageTechnique::Sync,
        "shiatsu_4d" => MassageTechnique::Shiatsu4D,
        "knead_reverse" => MassageTechnique::KneadReverse,
        "knead_rub" => MassageTechnique::KneadRub,
        "tapping_rhythm" => MassageTechnique::TappingRhythm,
        "tuina" => MassageTechnique::Tuina,
        _ => MassageTechnique::Knead,
    }
}

#[derive(Debug, Clone)]
struct EditorSession {
    routine: Routine,
    is_new_or_clone: bool,
}

#[derive(Debug, Clone)]
enum RoutineViewMode {
    List,
    Viewing(Routine),
    Editing(EditorSession),
}

#[component]
pub fn RoutinesView(
    snapshot: ReadSignal<AppSnapshot>,
    pending_draft: RwSignal<Option<Routine>>,
) -> impl IntoView {
    let initial_mode = if let Some(draft) = pending_draft.get_untracked() {
        pending_draft.set(None);
        let existing = snapshot.with_untracked(|s| s.routines.clone());
        let unique = clone_routine(draft.clone(), existing.to_vec());
        RoutineViewMode::Editing(EditorSession {
            routine: Routine {
                id: unique.id,
                name: draft.name,
                description: draft.description,
                power_off_at_end: draft.power_off_at_end,
                steps: draft.steps,
            },
            is_new_or_clone: true,
        })
    } else {
        RoutineViewMode::List
    };

    let (mode, set_mode) = signal::<RoutineViewMode>(initial_mode);

    view! {
        {move || match mode.get() {
            RoutineViewMode::List => view! {
                <RoutineList snapshot=snapshot set_mode=set_mode />
            }
            .into_any(),
            RoutineViewMode::Viewing(routine) => view! {
                <RoutineViewer routine=routine snapshot=snapshot set_mode=set_mode />
            }
            .into_any(),
            RoutineViewMode::Editing(session) => view! {
                <RoutineEditor session=session set_mode=set_mode />
            }
            .into_any(),
        }}
    }
}

#[component]
fn RoutineList(
    snapshot: ReadSignal<AppSnapshot>,
    set_mode: WriteSignal<RoutineViewMode>,
) -> impl IntoView {
    view! {
        <section class="card">
            <div class="card-header">
                <div>
                    <h2 class="card-title">"Custom Choreographed Routines"</h2>
                    <p class="card-sub">
                        "Multi-stage timed sequences run in the Rust server — tap any built-in routine to inspect its program (read-only) or clone it to customize."
                    </p>
                </div>
                <button
                    class="btn primary sm"
                    on:click=move |_| {
                        let routine = snapshot.with_untracked(|s| new_routine_template(s.routines.clone()));
                        set_mode.set(RoutineViewMode::Editing(EditorSession {
                            routine,
                            is_new_or_clone: true,
                        }));
                    }
                >
                    "+ New Routine"
                </button>
            </div>

            <For
                each=move || snapshot.get().routines
                key=|r| (r.id.clone(), r.name.clone(), r.description.clone(), r.total_secs(), r.steps.len())
                children=move |routine| {
                    let is_builtin = is_builtin_routine_id(&routine.id);
                    let rid_run = routine.id.clone();
                    let rid_del = routine.id.clone();
                    let rid_chk = routine.id.clone();
                    let routine_for_view_hdr = routine.clone();
                    let routine_for_view_btn = routine.clone();
                    let routine_for_edit = routine.clone();
                    let routine_for_clone = routine.clone();
                    let total = routine.total_secs();
                    let steps = routine.steps.clone();
                    view! {
                        <div
                            class="card"
                            style="background:rgba(10,16,29,0.55);cursor:pointer"
                            title=if is_builtin { "Click to inspect full program (read-only)" } else { "Click to inspect program" }
                            on:click=move |_| {
                                set_mode.set(RoutineViewMode::Viewing(routine_for_view_hdr.clone()));
                            }
                        >
                            <div class="row-between">
                                <div>
                                    <div style="font-weight:700;font-size:0.98rem">{routine.name.clone()}</div>
                                    <div class="card-sub">{routine.description.clone()}</div>
                                </div>
                                <div style="display:flex;gap:6px;align-items:center;flex-shrink:0">
                                    {if is_builtin {
                                        view! { <span class="badge accent">"Built-in"</span> }.into_any()
                                    } else {
                                        view! { <span class="badge">"Custom"</span> }.into_any()
                                    }}
                                    <span class="badge teal">{format_mmss(total)}</span>
                                </div>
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
                                    on:click=move |ev| {
                                        ev.stop_propagation();
                                        send_action(ClientAction::StartRoutine { routine_id: rid_run.clone() });
                                    }
                                >
                                    "▶ Run Routine"
                                </button>

                                {if is_builtin {
                                    view! {
                                        <button
                                            class="btn sm"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                set_mode.set(RoutineViewMode::Viewing(routine_for_view_btn.clone()));
                                            }
                                        >
                                            "👁️ View Program"
                                        </button>
                                        <button
                                            class="btn sm"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                let cloned = snapshot.with_untracked(|s| {
                                                    clone_routine(routine_for_clone.clone(), s.routines.clone())
                                                });
                                                set_mode.set(RoutineViewMode::Editing(EditorSession {
                                                    routine: cloned,
                                                    is_new_or_clone: true,
                                                }));
                                            }
                                        >
                                            "📋 Clone & Edit"
                                        </button>
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <button
                                            class="btn sm"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                set_mode.set(RoutineViewMode::Editing(EditorSession {
                                                    routine: routine_for_edit.clone(),
                                                    is_new_or_clone: false,
                                                }));
                                            }
                                        >
                                            "✏️ Edit"
                                        </button>
                                        <button
                                            class="btn sm"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                let cloned = snapshot.with_untracked(|s| {
                                                    clone_routine(routine_for_clone.clone(), s.routines.clone())
                                                });
                                                set_mode.set(RoutineViewMode::Editing(EditorSession {
                                                    routine: cloned,
                                                    is_new_or_clone: true,
                                                }));
                                            }
                                        >
                                            "📋 Clone"
                                        </button>
                                        <button
                                            class="btn sm danger"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                send_action(ClientAction::DeleteRoutine { routine_id: rid_del.clone() });
                                            }
                                        >
                                            "🗑 Delete"
                                        </button>
                                    }
                                    .into_any()
                                }}
                            </div>
                        </div>
                    }
                }
            />
        </section>
    }
}

#[component]
fn RoutineViewer(
    routine: Routine,
    snapshot: ReadSignal<AppSnapshot>,
    set_mode: WriteSignal<RoutineViewMode>,
) -> impl IntoView {
    let is_builtin = is_builtin_routine_id(&routine.id);
    let total = routine.total_secs();
    let rid_run = routine.id.clone();
    let routine_for_clone = routine.clone();
    let routine_for_edit = routine.clone();

    view! {
        <section class="card">
            <div class="card-header" style="flex-wrap:wrap">
                <div>
                    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                        <h2 class="card-title">{routine.name.clone()}</h2>
                        {if is_builtin {
                            view! { <span class="badge accent">"Built-in · Read-Only"</span> }.into_any()
                        } else {
                            view! { <span class="badge">"Custom"</span> }.into_any()
                        }}
                        <span class="badge teal">{format_mmss(total)}</span>
                    </div>
                    <p class="card-sub" style="margin-top:4px">{routine.description.clone()}</p>
                </div>
                <div style="display:flex;gap:8px;flex-wrap:wrap;flex-shrink:0">
                    <button class="btn sm" on:click=move |_| set_mode.set(RoutineViewMode::List)>
                        "← Back"
                    </button>
                    <button
                        class="btn primary sm"
                        on:click=move |_| {
                            send_action(ClientAction::StartRoutine { routine_id: rid_run.clone() });
                        }
                    >
                        "▶ Run Routine"
                    </button>
                    {if is_builtin {
                        view! {
                            <button
                                class="btn teal sm"
                                on:click=move |_| {
                                    let cloned = snapshot.with_untracked(|s| {
                                        clone_routine(routine_for_clone.clone(), s.routines.clone())
                                    });
                                    set_mode.set(RoutineViewMode::Editing(EditorSession {
                                        routine: cloned,
                                        is_new_or_clone: true,
                                    }));
                                }
                            >
                                "📋 Clone & Edit"
                            </button>
                        }
                        .into_any()
                    } else {
                        view! {
                            <button
                                class="btn sm"
                                on:click=move |_| {
                                    set_mode.set(RoutineViewMode::Editing(EditorSession {
                                        routine: routine_for_edit.clone(),
                                        is_new_or_clone: false,
                                    }));
                                }
                            >
                                "✏️ Edit"
                            </button>
                        }
                        .into_any()
                    }}
                </div>
            </div>

            {if is_builtin {
                view! {
                    <div class="banner info">
                        <span>"This is a protected built-in routine (read-only). Click \"Clone & Edit\" to make your own customizable copy."</span>
                    </div>
                }
                .into_any()
            } else {
                view! { <div></div> }.into_any()
            }}

            <div class="card-sub">
                {format!(
                    "{} stages · {} total · End behavior: {}",
                    routine.steps.len(),
                    format_mmss(total),
                    if routine.power_off_at_end {
                        "Power off & return upright"
                    } else {
                        "Stay reclined in standby"
                    }
                )}
            </div>

            {routine
                .steps
                .into_iter()
                .enumerate()
                .map(|(idx, step)| {
                    let mins = (step.duration_secs + 59) / 60;
                    let mode_details = match step.mode {
                        StepMode::Auto { program_id } => {
                            vec![
                                ("Mode", "Chair Auto Program".to_string()),
                                ("Program", format!("{} (#{program_id})", auto_program_name(program_id))),
                            ]
                        }
                        StepMode::Manual {
                            upper_technique,
                            lower_technique,
                            focus_zone,
                            width,
                            speed,
                            strength_4d,
                        } => {
                            vec![
                                ("Mode", "Manual Syner-D".to_string()),
                                (
                                    "Upper Mech",
                                    if step.upper_off { "Off (rests)".to_string() } else { tech_label(upper_technique).to_string() },
                                ),
                                ("Lower Mech", lower_tech_label(lower_technique).to_string()),
                                ("Focus Zone", zone_label(focus_zone).to_string()),
                                ("Width", width_label(width).to_string()),
                                (
                                    "Speed / 4D Depth",
                                    match step.lower_speed.filter(|_| lower_technique.is_some()) {
                                        Some(lower) if lower != speed => {
                                            format!("Speed {speed}/5 (lower mech {lower}/5) · 4D {strength_4d}/5")
                                        }
                                        _ => format!("Speed {speed}/5 · 4D {strength_4d}/5"),
                                    },
                                ),
                            ]
                        }
                    };
                    view! {
                        <div class="card" style="background:rgba(10,16,29,0.65)">
                            <div class="row-between">
                                <strong>{format!("Stage {}: {}", idx + 1, step.title)}</strong>
                                <span class="badge teal">{format!("{mins} min")}</span>
                            </div>

                            <div class="grid-3">
                                {mode_details
                                    .into_iter()
                                    .map(|(k, v)| {
                                        view! {
                                            <div class="field">
                                                <label>{k}</label>
                                                <div style="font-size:0.86rem;font-weight:600">{v}</div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:2px">
                                <span class="badge">{format!("Zero-G {}", step.zero_gravity)}</span>
                                <span class="badge">{format!("Back Heat {}/3", step.heat_back)}</span>
                                <span class="badge">{format!("Foot Heat {}/3", step.heat_foot)}</span>
                                <span class="badge">{match &step.airbags {
                                    Some(a) => format!("Airbags: {}", a.summary()),
                                    None => format!("Airbags {}/5", step.air_all),
                                }}</span>
                                {step.upper_range.map(|r| {
                                    let (a, b) = r.upper_pct();
                                    view! {
                                        <span class="badge teal" title="The upper mech is steered to this part of its track (0% = neck end, 100% = bottom of its travel)">
                                            {format!("Upper at {a}–{b}%")}
                                        </span>
                                    }
                                })}
                                {step.lower_range.map(|r| {
                                    let (a, b) = r.lower_pct();
                                    view! {
                                        <span class="badge teal" title="The lower mech is steered to this part of its track (0% = top of the lower section, 100% = bottom)">
                                            {format!("Lower at {a}–{b}%")}
                                        </span>
                                    }
                                })}
                                {step.recline.map(|pose| {
                                    let (back, legs) = pose.pct();
                                    view! {
                                        <span class="badge teal" title="The recline pose held during this stage. The backrest is moved first, then the legrest. Back: 0% upright, 100% flat. Legs: 0% down, 100% raised.">
                                            {format!("Recline: back {back}% · legs {legs}%")}
                                        </span>
                                    }
                                })}
                                <span class="badge">{format!("Foot Rollers {}/3", step.foot_rollers)}</span>
                                <span class="badge">{format!("Calf Rollers {}/3", step.calf_rollers)}</span>
                            </div>
                        </div>
                    }
                })
                .collect_view()}
        </section>
    }
}

#[component]
fn RoutineEditor(
    session: EditorSession,
    set_mode: WriteSignal<RoutineViewMode>,
) -> impl IntoView {
    let initial = session.routine;
    let is_new_or_clone = session.is_new_or_clone;
    let routine_id = initial.id;
    let name = RwSignal::new(initial.name);
    let description = RwSignal::new(initial.description);
    let power_off_at_end = RwSignal::new(initial.power_off_at_end);

    let initial_stages: Vec<(u64, RwSignal<RoutineStep>)> = initial
        .steps
        .into_iter()
        .enumerate()
        .map(|(i, step)| (i as u64 + 1, RwSignal::new(step)))
        .collect();
    let next_uid = RwSignal::new(initial_stages.len() as u64 + 1);
    let stages = RwSignal::new(initial_stages);
    let target_window_mins = RwSignal::new(30u32);

    let total_mins = Memo::new(move |_| {
        stages.with(|list| {
            let secs: u32 = list
                .iter()
                .map(|(_, sig)| sig.with(|s| s.duration_secs))
                .sum();
            (secs + 59) / 60
        })
    });

    let scale_to_window = move |target: u32| {
        let clamped_target = target.clamp(1, 180);
        target_window_mins.set(clamped_target);
        let list = stages.get_untracked();
        if list.is_empty() {
            return;
        }
        let mut current: Vec<RoutineStep> = list.iter().map(|(_, s)| s.get_untracked()).collect();
        scale_step_durations_to_minutes(&mut current, clamped_target);
        for ((_, sig), updated) in list.into_iter().zip(current) {
            let new_secs = updated.duration_secs;
            sig.update(|s| s.duration_secs = new_secs);
        }
    };

    let selected_template = RwSignal::new(String::from("builtin:neck-back-recovery"));

    let apply_template = move |_| {
        let key = selected_template.get_untracked();
        let template_opt = if let Some(bid) = key.strip_prefix("builtin:") {
            default_starter_routines()
                .into_iter()
                .find(|r| r.id == bid)
                .map(|mut r| {
                    r.name = format!("{} (Copy)", r.name);
                    r
                })
        } else if let Some(pid_str) = key.strip_prefix("auto:") {
            pid_str
                .parse::<u8>()
                .ok()
                .and_then(routine_from_auto_program)
        } else {
            None
        };

        if let Some(tpl) = template_opt {
            name.set(tpl.name);
            description.set(tpl.description);
            power_off_at_end.set(tpl.power_off_at_end);
            let mut uid = next_uid.get_untracked();
            let new_stages: Vec<(u64, RwSignal<RoutineStep>)> = tpl
                .steps
                .into_iter()
                .map(|step| {
                    let id = uid;
                    uid += 1;
                    (id, RwSignal::new(step))
                })
                .collect();
            next_uid.set(uid);
            stages.set(new_stages);
        }
    };

    let on_save = move |_| {
        let steps: Vec<RoutineStep> = stages
            .get_untracked()
            .into_iter()
            .map(|(_, sig)| sig.get_untracked())
            .collect();
        let routine = Routine {
            id: routine_id.clone(),
            name: name.get_untracked(),
            description: description.get_untracked(),
            power_off_at_end: power_off_at_end.get_untracked(),
            steps,
        };
        send_action(ClientAction::SaveRoutine { routine });
        set_mode.set(RoutineViewMode::List);
    };

    let starters = default_starter_routines();

    view! {
        <section class="card">
            <div class="card-header">
                <div>
                    <h2 class="card-title">
                        {if is_new_or_clone { "Routine Builder (New Copy)" } else { "Routine Builder" }}
                    </h2>
                    <p class="card-sub">
                        "Original built-in routines stay untouched — saving writes only this custom routine."
                    </p>
                </div>
                <div style="display:flex;gap:8px;flex-shrink:0">
                    <button class="btn sm" on:click=move |_| set_mode.set(RoutineViewMode::List)>
                        "Cancel"
                    </button>
                    <button class="btn primary sm" on:click=on_save>
                        "💾 Save Routine"
                    </button>
                </div>
            </div>

            {if is_new_or_clone {
                view! {
                    <div class="card" style="background:rgba(56,189,248,0.06);border-color:rgba(56,189,248,0.25);padding:12px">
                        <div class="field">
                            <label>"Clone from Built-in Routine or Chair Auto Program"</label>
                            <div style="display:flex;gap:8px;flex-wrap:wrap">
                                <select
                                    class="select"
                                    style="flex:1;min-width:220px"
                                    prop:value=move || selected_template.get()
                                    on:change=move |ev| selected_template.set(event_target_value(&ev))
                                >
                                    <optgroup label="Built-in Choreographed Routines">
                                        {starters
                                            .into_iter()
                                            .map(|r| {
                                                let val = format!("builtin:{}", r.id);
                                                let label = format!("{} ({} stages)", r.name, r.steps.len());
                                                view! { <option value=val>{label}</option> }
                                            })
                                            .collect_view()}
                                    </optgroup>
                                    <optgroup label="Chair Built-in Auto Programs (12)">
                                        {ULTRA_IMPERIAL_AUTO_PROGRAMS
                                            .iter()
                                            .map(|p| {
                                                let val = format!("auto:{}", p.id);
                                                let label = format!("{} — {}", p.name, p.category);
                                                view! { <option value=val>{label}</option> }
                                            })
                                            .collect_view()}
                                    </optgroup>
                                </select>
                                <button class="btn sm teal" on:click=apply_template>
                                    "📋 Load Template"
                                </button>
                            </div>
                        </div>
                    </div>
                }
                .into_any()
            } else {
                view! { <div></div> }.into_any()
            }}

            <div class="grid-2">
                <div class="field">
                    <label>"Routine Name"</label>
                    <input
                        class="input"
                        prop:value=move || name.get()
                        on:input=move |ev| name.set(event_target_value(&ev))
                    />
                </div>
                <div class="field">
                    <label>"Description"</label>
                    <input
                        class="input"
                        prop:value=move || description.get()
                        on:input=move |ev| description.set(event_target_value(&ev))
                    />
                </div>
            </div>

            <label style="display:flex;align-items:center;gap:8px;font-size:0.84rem;cursor:pointer">
                <input
                    type="checkbox"
                    prop:checked=move || power_off_at_end.get()
                    on:change=move |ev| power_off_at_end.set(event_target_checked(&ev))
                />
                "Power off and return chair upright when routine completes"
            </label>

            <div class="card" style="background:rgba(45,212,191,0.06);border-color:rgba(45,212,191,0.25);padding:12px">
                <div class="row-between" style="flex-wrap:wrap;gap:8px">
                    <div>
                        <div style="font-size:0.84rem;font-weight:700">"Fit All Stages to Time Window"</div>
                        <div class="card-sub">
                            "Proportionally scales every stage so the full routine fits your exact session length."
                        </div>
                    </div>
                    <span class="badge teal">{move || format!("Total: {} min", total_mins.get())}</span>
                </div>
                <div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center">
                    {[10u32, 15, 20, 30, 45, 60]
                        .into_iter()
                        .map(|preset| {
                            view! {
                                <button
                                    class=move || {
                                        if total_mins.get() == preset {
                                            "btn sm active"
                                        } else {
                                            "btn sm"
                                        }
                                    }
                                    on:click=move |_| scale_to_window(preset)
                                >
                                    {format!("{preset}m")}
                                </button>
                            }
                        })
                        .collect_view()}
                    <div style="display:flex;gap:6px;align-items:center;margin-left:auto">
                        <input
                            class="input"
                            style="width:78px;padding:7px 10px"
                            type="number"
                            min="1"
                            max="180"
                            aria-label="Target window minutes"
                            prop:value=move || target_window_mins.get().to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                    target_window_mins.set(v.clamp(1, 180));
                                }
                            }
                        />
                        <button
                            class="btn sm teal"
                            on:click=move |_| scale_to_window(target_window_mins.get_untracked())
                        >
                            "⚖️ Fit"
                        </button>
                    </div>
                </div>
            </div>

            <div class="row-between" style="margin-top:6px">
                <h3 class="card-title">"Stages"</h3>
                <button
                    class="btn sm teal"
                    on:click=move |_| {
                        let uid = next_uid.get_untracked();
                        next_uid.set(uid + 1);
                        let n = stages.with_untracked(|v| v.len() + 1);
                        stages.update(|v| v.push((uid, RwSignal::new(blank_step(n as u32)))));
                    }
                >
                    "+ Add Stage"
                </button>
            </div>

            <For
                each=move || stages.get()
                key=|(uid, _)| *uid
                children=move |(uid, step_sig)| {
                    view! {
                        <StageCard uid=uid step_sig=step_sig stages=stages />
                    }
                }
            />
        </section>
    }
}

#[component]
fn StageCard(
    uid: u64,
    step_sig: RwSignal<RoutineStep>,
    stages: RwSignal<Vec<(u64, RwSignal<RoutineStep>)>>,
) -> impl IntoView {
    let position = Memo::new(move |_| {
        stages.with(|list| {
            let len = list.len();
            let idx = list.iter().position(|(id, _)| *id == uid).unwrap_or(0);
            (idx, len)
        })
    });

    let is_auto = Memo::new(move |_| step_sig.with(|s| matches!(s.mode, StepMode::Auto { .. })));

    view! {
        <div class="card" style="background:rgba(10,16,29,0.65)">
            <div class="row-between">
                <strong>{move || format!("Stage {}", position.get().0 + 1)}</strong>
                <div style="display:flex;gap:6px">
                    <button
                        class="btn sm"
                        disabled=move || position.get().0 == 0
                        on:click=move |_| {
                            stages.update(|list| {
                                if let Some(idx) = list.iter().position(|(id, _)| *id == uid) {
                                    if idx > 0 {
                                        list.swap(idx, idx - 1);
                                    }
                                }
                            });
                        }
                    >
                        "↑"
                    </button>
                    <button
                        class="btn sm"
                        disabled=move || {
                            let (idx, len) = position.get();
                            idx + 1 >= len
                        }
                        on:click=move |_| {
                            stages.update(|list| {
                                if let Some(idx) = list.iter().position(|(id, _)| *id == uid) {
                                    if idx + 1 < list.len() {
                                        list.swap(idx, idx + 1);
                                    }
                                }
                            });
                        }
                    >
                        "↓"
                    </button>
                    <button
                        class="btn sm danger"
                        disabled=move || position.get().1 <= 1
                        on:click=move |_| {
                            stages.update(|list| {
                                if list.len() > 1 {
                                    if let Some(idx) = list.iter().position(|(id, _)| *id == uid) {
                                        list.remove(idx);
                                    }
                                }
                            });
                        }
                    >
                        "✕"
                    </button>
                </div>
            </div>

            <div class="grid-2">
                <div class="field">
                    <label>"Stage Title"</label>
                    <input
                        class="input"
                        prop:value=move || step_sig.with(|s| s.title.clone())
                        on:input=move |ev| {
                            let v = event_target_value(&ev);
                            step_sig.update(|s| s.title = v);
                        }
                    />
                </div>
                <div class="field">
                    <label>"Duration (minutes)"</label>
                    <input
                        class="input"
                        type="number"
                        min="1"
                        max="120"
                        prop:value=move || step_sig.with(|s| ((s.duration_secs / 60).max(1)).to_string())
                        on:input=move |ev| {
                            if let Ok(mins) = event_target_value(&ev).parse::<u32>() {
                                step_sig.update(|s| s.duration_secs = mins.clamp(1, 120) * 60);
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
                        prop:value=move || if is_auto.get() { "auto" } else { "manual" }
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            step_sig.update(|s| {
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
                            });
                        }
                    >
                        <option value="manual" selected=move || !is_auto.get()>"Manual Syner-D"</option>
                        <option value="auto" selected=move || is_auto.get()>"Auto Program"</option>
                    </select>
                </div>

                {move || {
                    if is_auto.get() {
                        view! {
                            <div class="field">
                                <label>"Auto Program"</label>
                                <select
                                    class="select"
                                    prop:value=move || {
                                        step_sig.with(|s| match s.mode {
                                            StepMode::Auto { program_id } => program_id.to_string(),
                                            _ => "1".to_string(),
                                        })
                                    }
                                    on:change=move |ev| {
                                        if let Ok(id) = event_target_value(&ev).parse::<u8>() {
                                            step_sig.update(|s| s.mode = StepMode::Auto { program_id: id });
                                        }
                                    }
                                >
                                    {ULTRA_IMPERIAL_AUTO_PROGRAMS
                                        .iter()
                                        .map(|p| {
                                            let pid = p.id;
                                            view! {
                                                <option
                                                    value=pid.to_string()
                                                    selected=move || {
                                                        step_sig.with(|s| matches!(s.mode, StepMode::Auto { program_id } if program_id == pid))
                                                    }
                                                >
                                                    {p.name}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="field">
                                <label>"Technique"</label>
                                <select
                                    class="select"
                                    title="What the upper mech does. Off lets it rest, so only the lower mech works during this stage."
                                    prop:value=move || {
                                        step_sig.with(|s| match s.mode {
                                            _ if s.upper_off => "off".to_string(),
                                            StepMode::Manual { upper_technique, .. } => {
                                                tech_to_str(upper_technique).to_string()
                                            }
                                            _ => "knead".to_string(),
                                        })
                                    }
                                    on:change=move |ev| {
                                        let value = event_target_value(&ev);
                                        step_sig.update(|s| {
                                            s.upper_off = value == "off";
                                            if !s.upper_off {
                                                if let StepMode::Manual { upper_technique, .. } = &mut s.mode {
                                                    *upper_technique = str_to_tech(&value);
                                                }
                                            }
                                        });
                                    }
                                >
                                    {[
                                        ("off", "Off (upper mech rests)"),
                                        ("knead", "Knead"),
                                        ("tap", "Tap"),
                                        ("knock", "Knock"),
                                        ("shiatsu", "Shiatsu"),
                                        ("sync", "Sync"),
                                        ("shiatsu_4d", "4D Shiatsu"),
                                        ("knead_reverse", "Reverse Knead"),
                                        ("knead_rub", "Knead & Rub"),
                                        ("tapping_rhythm", "Rhythm Tap"),
                                        ("tuina", "Tuina"),
                                    ]
                                        .into_iter()
                                        .map(|(val, label)| {
                                            view! {
                                                <option
                                                    value=val
                                                    selected=move || {
                                                        step_sig.with(|s| match s.mode {
                                                            _ if s.upper_off => val == "off",
                                                            StepMode::Manual { upper_technique, .. } => {
                                                                tech_to_str(upper_technique) == val
                                                            }
                                                            _ => val == "knead",
                                                        })
                                                    }
                                                >
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </div>
                        }
                        .into_any()
                    }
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
                        prop:value=move || step_sig.with(|s| s.zero_gravity.to_string())
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                step_sig.update(|s| s.zero_gravity = v.min(2));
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
                        prop:value=move || step_sig.with(|s| s.heat_back.to_string())
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                step_sig.update(|s| s.heat_back = v.min(3));
                            }
                        }
                    />
                </div>
                <div class="field">
                    <label title="One level for every zone, or set each zone separately">"Airbags"</label>
                    <select
                        class="input"
                        title="All zones: one pressure everywhere. Per zone: choose which zones squeeze and how hard; the chair cycles between the chosen zones."
                        on:change=move |ev| {
                            let per_zone = event_target_value(&ev) == "zones";
                            step_sig.update(|s| {
                                if per_zone && s.airbags.is_none() {
                                    let l = s.air_all.min(5);
                                    s.airbags = Some(AirbagLevels { shoulder: l, back: l, hips: l, calf_leg: l, foot: l });
                                } else if !per_zone {
                                    s.airbags = None;
                                }
                            });
                        }
                    >
                        <option value="all" selected=move || step_sig.with(|s| s.airbags.is_none())>"All zones"</option>
                        <option value="zones" selected=move || step_sig.with(|s| s.airbags.is_some())>"Per zone"</option>
                    </select>
                </div>
                <Show when=move || step_sig.with(|s| s.airbags.is_none())>
                    <div class="field">
                        <label>"Airbags, all zones (0-5)"</label>
                        <input
                            class="input"
                            type="number"
                            min="0"
                            max="5"
                            prop:value=move || step_sig.with(|s| s.air_all.to_string())
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                    step_sig.update(|s| s.air_all = v.min(5));
                                }
                            }
                        />
                    </div>
                </Show>
                {AirbagLevels::ZONES
                    .into_iter()
                    .map(|(zone, name)| {
                        view! {
                            <Show when=move || step_sig.with(|s| s.airbags.is_some())>
                                <div class="field">
                                    <label>{format!("{name} airbag (0-5)")}</label>
                                    <input
                                        class="input"
                                        type="number"
                                        min="0"
                                        max="5"
                                        title="0 = off for this zone"
                                        prop:value=move || step_sig.with(|s| s.airbags.map(|a| a.get(zone)).unwrap_or(0).to_string())
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                step_sig.update(|s| {
                                                    if let Some(a) = s.airbags.as_mut() {
                                                        a.set(zone, v);
                                                    }
                                                });
                                            }
                                        }
                                    />
                                </div>
                            </Show>
                        }
                    })
                    .collect_view()}
                {[true, false]
                    .into_iter()
                    .map(|upper| {
                        let name = if upper { "Upper" } else { "Lower" };
                        let get = move |s: &RoutineStep| if upper { s.upper_range } else { s.lower_range };
                        let pct = move |r: TrackRange| if upper { r.upper_pct() } else { r.lower_pct() };
                        let make = move |a: u8, b: u8| {
                            if upper { TrackRange::upper_from_pct(a, b) } else { TrackRange::lower_from_pct(a, b) }
                        };
                        let set = move |s: &mut RoutineStep, r: Option<TrackRange>| {
                            if upper { s.upper_range = r } else { s.lower_range = r }
                        };
                        view! {
                            <div class="field">
                                <label title="Where on its track this mech works during the stage">
                                    {format!("{name} mech position")}
                                </label>
                                <select
                                    class="input"
                                    title="Focus zone: the mech follows the stage's Whole / Partial / Point setting. Steer to a range: the app moves the mech to the part of the track you choose and keeps it there. 0% is the top of its travel."
                                    on:change=move |ev| {
                                        let steer = event_target_value(&ev) == "range";
                                        step_sig.update(|s| {
                                            let cur = get(s);
                                            if steer && cur.is_none() {
                                                set(s, Some(make(30, 60)));
                                            } else if !steer {
                                                set(s, None);
                                            }
                                        });
                                    }
                                >
                                    <option value="zone" selected=move || step_sig.with(|s| get(s).is_none())>"Focus zone"</option>
                                    <option value="range" selected=move || step_sig.with(|s| get(s).is_some())>"Steer to a range"</option>
                                </select>
                            </div>
                            <Show when=move || step_sig.with(|s| get(s).is_some())>
                                <div class="field">
                                    <label>{format!("{name} from (%)")}</label>
                                    <input
                                        class="input"
                                        type="number"
                                        min="0"
                                        max="100"
                                        title="Top of the range. 0% is the top of this mech's travel."
                                        prop:value=move || step_sig.with(|s| get(s).map(|r| pct(r).0).unwrap_or(0).to_string())
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                step_sig.update(|s| {
                                                    if let Some(r) = get(s) {
                                                        set(s, Some(make(v.min(100), pct(r).1)));
                                                    }
                                                });
                                            }
                                        }
                                    />
                                </div>
                                <div class="field">
                                    <label>{format!("{name} to (%)")}</label>
                                    <input
                                        class="input"
                                        type="number"
                                        min="0"
                                        max="100"
                                        title="Bottom of the range. A narrow range holds the mech at one spot; a wide one lets it travel."
                                        prop:value=move || step_sig.with(|s| get(s).map(|r| pct(r).1).unwrap_or(0).to_string())
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                step_sig.update(|s| {
                                                    if let Some(r) = get(s) {
                                                        set(s, Some(make(pct(r).0, v.min(100))));
                                                    }
                                                });
                                            }
                                        }
                                    />
                                </div>
                            </Show>
                        }
                    })
                    .collect_view()}
                <div class="field">
                    <label title="The lower mech can run at its own speed">"Lower mech speed"</label>
                    <select
                        class="input"
                        title="Same as the stage: one speed for both mechs. A level: the lower mech runs at that speed while the upper one keeps the stage's."
                        on:change=move |ev| {
                            let level = event_target_value(&ev).parse::<u8>().ok().filter(|l| (1..=5).contains(l));
                            step_sig.update(|s| s.lower_speed = level);
                        }
                    >
                        <option value="same" selected=move || step_sig.with(|s| s.lower_speed.is_none())>"Same as the stage"</option>
                        {(1u8..=5)
                            .map(|level| {
                                view! {
                                    <option
                                        value=level.to_string()
                                        selected=move || step_sig.with(|s| s.lower_speed == Some(level))
                                    >
                                        {format!("Level {level}")}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                </div>
                <div class="field">
                    <label title="The chair's posture during this stage">"Recline"</label>
                    <select
                        class="input"
                        title="Zero-gravity preset: the stage sends the preset above and leaves the angles to the chair. Hold a pose: the app moves the backrest, then the legrest, to the angles you choose and keeps them there."
                        on:change=move |ev| {
                            let hold = event_target_value(&ev) == "pose";
                            step_sig.update(|s| {
                                if hold && s.recline.is_none() {
                                    s.recline = Some(ReclinePose::from_pct(35, 100));
                                } else if !hold {
                                    s.recline = None;
                                }
                            });
                        }
                    >
                        <option value="preset" selected=move || step_sig.with(|s| s.recline.is_none())>"Zero-gravity preset"</option>
                        <option value="pose" selected=move || step_sig.with(|s| s.recline.is_some())>"Hold a pose"</option>
                    </select>
                </div>
                <Show when=move || step_sig.with(|s| s.recline.is_some())>
                    {[true, false]
                        .into_iter()
                        .map(|back| {
                            view! {
                                <div class="field">
                                    <label>{if back { "Backrest (%)" } else { "Legrest (%)" }}</label>
                                    <input
                                        class="input"
                                        type="number"
                                        min="0"
                                        max="100"
                                        title=if back {
                                            "0% is upright, 100% is fully reclined. The built-in programs rest at about 35%."
                                        } else {
                                            "0% is down, 100% is fully raised. The built-in programs rest at 100%."
                                        }
                                        prop:value=move || step_sig.with(|s| {
                                            s.recline.map(|p| if back { p.pct().0 } else { p.pct().1 }).unwrap_or(0).to_string()
                                        })
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                                step_sig.update(|s| {
                                                    if let Some(p) = s.recline {
                                                        let (b, l) = p.pct();
                                                        s.recline = Some(if back {
                                                            ReclinePose::from_pct(v.min(100), l)
                                                        } else {
                                                            ReclinePose::from_pct(b, v.min(100))
                                                        });
                                                    }
                                                });
                                            }
                                        }
                                    />
                                </div>
                            }
                        })
                        .collect_view()}
                </Show>
                <div class="field">
                    <label>"Foot Rollers (0-3)"</label>
                    <input
                        class="input"
                        type="number"
                        min="0"
                        max="3"
                        prop:value=move || step_sig.with(|s| s.foot_rollers.to_string())
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                step_sig.update(|s| s.foot_rollers = v.min(3));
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
                        prop:value=move || step_sig.with(|s| s.calf_rollers.to_string())
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                step_sig.update(|s| s.calf_rollers = v.min(3));
                            }
                        }
                    />
                </div>
                <div class="field">
                    <label>{move || if is_auto.get() { "Foot Heat (0-3)" } else { "Speed / 4D (1-5)" }}</label>
                    {move || {
                        if is_auto.get() {
                            view! {
                                <input
                                    class="input"
                                    type="number"
                                    min="0"
                                    max="3"
                                    prop:value=move || step_sig.with(|s| s.heat_foot.to_string())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                            step_sig.update(|s| s.heat_foot = v.min(3));
                                        }
                                    }
                                />
                            }
                            .into_any()
                        } else {
                            view! {
                                <input
                                    class="input"
                                    type="number"
                                    min="1"
                                    max="5"
                                    prop:value=move || {
                                        step_sig.with(|s| match s.mode {
                                            StepMode::Manual { speed, strength_4d, .. } => {
                                                strength_4d.max(speed).to_string()
                                            }
                                            _ => "3".to_string(),
                                        })
                                    }
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                            let clamped = v.clamp(1, 5);
                                            step_sig.update(|s| {
                                                if let StepMode::Manual { speed, strength_4d, .. } = &mut s.mode {
                                                    *speed = clamped;
                                                    *strength_4d = clamped;
                                                }
                                            });
                                        }
                                    }
                                />
                            }
                            .into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
