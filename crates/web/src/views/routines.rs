use crate::app::{format_mmss, send_action};
use imperial_protocol::{
    default_starter_routines, is_builtin_routine_id, routine_from_auto_program,
    scale_step_durations_to_minutes, AppSnapshot, ClientAction, FocusZone, LowerMechTechnique,
    MassageTechnique, MassageWidth, Routine, RoutineStep, StepMode, ULTRA_IMPERIAL_AUTO_PROGRAMS,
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

fn new_routine_template(existing: &[Routine]) -> Routine {
    let mut n = 1usize;
    let id = loop {
        let candidate = format!("custom-{n}");
        if !is_builtin_routine_id(&candidate) && !existing.iter().any(|r| r.id == candidate) {
            break candidate;
        }
        n += 1;
    };
    Routine {
        id,
        name: format!("Custom Program {n}"),
        description: "Multi-stage custom massage sequence".into(),
        power_off_at_end: false,
        steps: vec![blank_step(1), blank_step(2)],
    }
}

fn clone_routine(source: &Routine, existing: &[Routine]) -> Routine {
    let id_stem = source
        .id
        .split("-copy-")
        .next()
        .unwrap_or(&source.id)
        .trim_end_matches("-copy");
    let mut n = 1usize;
    let id = loop {
        let candidate = format!("{id_stem}-copy-{n}");
        if !is_builtin_routine_id(&candidate) && !existing.iter().any(|r| r.id == candidate) {
            break candidate;
        }
        n += 1;
    };

    let base_name = source
        .name
        .split(" (Copy")
        .next()
        .unwrap_or(&source.name)
        .trim();
    let name = {
        let first = format!("{base_name} (Copy)");
        if !existing.iter().any(|r| r.name == first) {
            first
        } else {
            let mut k = 2usize;
            loop {
                let candidate = format!("{base_name} (Copy {k})");
                if !existing.iter().any(|r| r.name == candidate) {
                    break candidate;
                }
                k += 1;
            }
        }
    };

    Routine {
        id,
        name,
        description: source.description.clone(),
        power_off_at_end: source.power_off_at_end,
        steps: source.steps.clone(),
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

#[derive(Debug, Clone)]
struct EditorSession {
    routine: Routine,
    is_new_or_clone: bool,
}

#[component]
pub fn RoutinesView(snapshot: ReadSignal<AppSnapshot>) -> impl IntoView {
    let (editing, set_editing) = signal::<Option<EditorSession>>(None);

    view! {
        {move || match editing.get() {
            None => view! {
                <RoutineList snapshot=snapshot set_editing=set_editing />
            }
            .into_any(),
            Some(session) => view! {
                <RoutineEditor session=session set_editing=set_editing />
            }
            .into_any(),
        }}
    }
}

#[component]
fn RoutineList(
    snapshot: ReadSignal<AppSnapshot>,
    set_editing: WriteSignal<Option<EditorSession>>,
) -> impl IntoView {
    view! {
        <section class="card">
            <div class="card-header">
                <div>
                    <h2 class="card-title">"Custom Choreographed Routines"</h2>
                    <p class="card-sub">
                        "Multi-stage timed sequences run in the Rust server — built-ins are protected; clone any routine to customize it."
                    </p>
                </div>
                <button
                    class="btn primary sm"
                    on:click=move |_| {
                        let routine = snapshot.with_untracked(|s| new_routine_template(&s.routines));
                        set_editing.set(Some(EditorSession {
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
                    let routine_for_edit = routine.clone();
                    let routine_for_clone = routine.clone();
                    let total = routine.total_secs();
                    let steps = routine.steps.clone();
                    view! {
                        <div class="card" style="background:rgba(10,16,29,0.55)">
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
                                    on:click=move |_| {
                                        send_action(ClientAction::StartRoutine { routine_id: rid_run.clone() });
                                    }
                                >
                                    "▶ Run Routine"
                                </button>

                                {if is_builtin {
                                    view! {
                                        <button
                                            class="btn sm"
                                            on:click=move |_| {
                                                let cloned = snapshot.with_untracked(|s| {
                                                    clone_routine(&routine_for_clone, &s.routines)
                                                });
                                                set_editing.set(Some(EditorSession {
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
                                                set_editing.set(Some(EditorSession {
                                                    routine: routine_for_edit.clone(),
                                                    is_new_or_clone: false,
                                                }));
                                            }
                                        >
                                            "✏️ Edit"
                                        </button>
                                        <button
                                            class="btn sm"
                                            on:click=move |_| {
                                                let cloned = snapshot.with_untracked(|s| {
                                                    clone_routine(&routine_for_clone, &s.routines)
                                                });
                                                set_editing.set(Some(EditorSession {
                                                    routine: cloned,
                                                    is_new_or_clone: true,
                                                }));
                                            }
                                        >
                                            "📋 Clone"
                                        </button>
                                        <button
                                            class="btn sm danger"
                                            on:click=move |_| {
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
fn RoutineEditor(
    session: EditorSession,
    set_editing: WriteSignal<Option<EditorSession>>,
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
        set_editing.set(None);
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
                    <button class="btn sm" on:click=move |_| set_editing.set(None)>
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
                        stages.update(|v| v.push((uid, RwSignal::new(blank_step(n)))));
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
                                    prop:value=move || {
                                        step_sig.with(|s| match s.mode {
                                            StepMode::Manual { upper_technique, .. } => {
                                                tech_to_str(upper_technique).to_string()
                                            }
                                            _ => "knead".to_string(),
                                        })
                                    }
                                    on:change=move |ev| {
                                        let t = str_to_tech(&event_target_value(&ev));
                                        step_sig.update(|s| {
                                            if let StepMode::Manual { upper_technique, .. } = &mut s.mode {
                                                *upper_technique = t;
                                            }
                                        });
                                    }
                                >
                                    {[
                                        ("knead", "Knead"),
                                        ("tap", "Tap"),
                                        ("knock", "Knock"),
                                        ("shiatsu", "Shiatsu"),
                                        ("sync", "Sync"),
                                        ("shiatsu_4d", "4D Shiatsu"),
                                    ]
                                        .into_iter()
                                        .map(|(val, label)| {
                                            view! {
                                                <option
                                                    value=val
                                                    selected=move || {
                                                        step_sig.with(|s| match s.mode {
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
                    <label>"Airbags (0-5)"</label>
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
