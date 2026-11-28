use crate::app::{format_mmss, send_action, send_cmd, Tab};
use imperial_protocol::{
    routine_from_auto_program, AppSnapshot, AutoProgramMeta, ChairCommand, ClientAction, Routine,
    ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use leptos::prelude::*;

fn preset_program_ids(preset: &str) -> Vec<u8> {
    match preset {
        "demo" => vec![199],
        "core4" => vec![3, 7, 11, 6],
        _ => ULTRA_IMPERIAL_AUTO_PROGRAMS.iter().map(|p| p.id).collect(),
    }
}

fn estimate_batch_minutes(ids: &[u8], per_mins: u8, cooldown_mins: u8) -> u32 {
    if ids.is_empty() {
        return 0;
    }
    let run_mins: u32 = ids
        .iter()
        .map(|&pid| {
            if pid == 199 {
                (per_mins.min(8)) as u32
            } else {
                per_mins as u32
            }
        })
        .sum();
    let cool_total = ((ids.len().saturating_sub(1)) as u32) * (cooldown_mins as u32);
    run_mins + cool_total
}

fn format_hours_mins(total_mins: u32) -> String {
    let h = total_mins / 60;
    let m = total_mins % 60;
    if h == 0 {
        format!("{m}m")
    } else if m == 0 {
        format!("{h}h")
    } else {
        format!("{h}h {m}m")
    }
}

#[component]
pub fn AutoView(
    snapshot: ReadSignal<AppSnapshot>,
    set_tab: WriteSignal<Tab>,
    pending_draft: RwSignal<Option<Routine>>,
) -> impl IntoView {
    let status = move || snapshot.get().status;
    let (inspecting, set_inspecting) = signal::<Option<AutoProgramMeta>>(None);

    let batch_preset = RwSignal::new(String::from("all12"));
    let per_program_mins = RwSignal::new(30u8);
    let cooldown_mins = RwSignal::new(5u8);

    view! {
        {move || match inspecting.get() {
            Some(prog) => view! {
                <AutoProgramInspector
                    prog=prog
                    snapshot=snapshot
                    set_inspecting=set_inspecting
                    set_tab=set_tab
                    pending_draft=pending_draft
                />
            }
            .into_any(),
            None => view! {
                <section class="card">
                    <div class="card-header">
                        <div>
                            <h2 class="card-title">"12 Ultra Imperial Auto Programs"</h2>
                            <p class="card-sub">
                                "Tap any chair preset to inspect its read-only program details, launch it, or clone it into a custom routine."
                            </p>
                        </div>
                    </div>

                    <div class="grid-auto">
                        {ULTRA_IMPERIAL_AUTO_PROGRAMS
                            .iter()
                            .copied()
                            .map(|prog| {
                                let id = prog.id;
                                view! {
                                    <button
                                        class=move || if status().auto_program_id == id { "prog-card active" } else { "prog-card" }
                                        on:click=move |_| set_inspecting.set(Some(prog))
                                    >
                                        <div class="row-between">
                                            <span class="prog-name">{prog.name}</span>
                                            <span class="badge">{prog.category}</span>
                                        </div>
                                        <div class="prog-desc">{prog.subtitle}</div>
                                        <div style="display:flex;justify-content:space-between;align-items:center;margin-top:4px;font-size:0.72rem;color:var(--accent)">
                                            <span>
                                                {move || {
                                                    let has_cap = snapshot
                                                        .get()
                                                        .captures
                                                        .iter()
                                                        .any(|c| c.program_id == id);
                                                    if has_cap {
                                                        format!("✓ Captured · {}", prog.intensity)
                                                    } else {
                                                        prog.intensity.to_string()
                                                    }
                                                }}
                                            </span>
                                            <span>"Inspect →"</span>
                                        </div>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                <section class="card">
                    <div class="card-header" style="flex-wrap:wrap">
                        <div>
                            <h2 class="card-title">"Auto-Program Telemetry Capture & Routine Extractor"</h2>
                            <p class="card-sub">
                                "Records all 128-byte BLE frames (including hidden firmware bytes) while built-in Auto Programs run, then faithfully converts each into an inspectable Custom Routine. You do not need to sit in the chair — keep the backrest & legrest clear."
                            </p>
                        </div>
                        <div style="display:flex;gap:8px;flex-wrap:wrap;flex-shrink:0">
                            <button
                                class=move || {
                                    if snapshot.get().capture_run.auto_passive {
                                        "btn sm teal"
                                    } else {
                                        "btn sm"
                                    }
                                }
                                on:click=move |_| {
                                    let next = !snapshot.get_untracked().capture_run.auto_passive;
                                    send_action(ClientAction::SetAutoCapture { enabled: next });
                                }
                            >
                                {move || {
                                    if snapshot.get().capture_run.auto_passive {
                                        "🟢 Auto-Record: ON"
                                    } else {
                                        "⚪ Auto-Record: OFF"
                                    }
                                }}
                            </button>
                            <Show
                                when=move || snapshot.get().capture_run.active
                                fallback=move || {
                                    view! {
                                        <button
                                            class="btn sm"
                                            on:click=move |_| send_action(ClientAction::StartPassiveCapture)
                                        >
                                            "🔴 Record Current"
                                        </button>
                                    }
                                }
                            >
                                <button
                                    class="btn sm danger"
                                    on:click=move |_| send_action(ClientAction::StopCapture)
                                >
                                    "⏹ Stop & Save Now"
                                </button>
                            </Show>
                        </div>
                    </div>

                    <Show when=move || snapshot.get().capture_run.active>
                        <div class="banner info" style="flex-wrap:wrap">
                            <div>
                                <div style="font-weight:700">
                                    {move || {
                                        let c = snapshot.get().capture_run;
                                        if c.cooling_down {
                                            format!(
                                                "❄️ Motor Cool-Down ({}/{}) — Next: {} in {}",
                                                c.queue_index + 1,
                                                c.queue_total,
                                                c.current_program_name.unwrap_or_default(),
                                                format_mmss(c.cooldown_remaining_secs)
                                            )
                                        } else if c.mode == "batch" {
                                            format!(
                                                "🔴 Capturing {}/{}: {} ({} / {})",
                                                c.queue_index + 1,
                                                c.queue_total,
                                                c.current_program_name.unwrap_or_default(),
                                                format_mmss(c.elapsed_secs),
                                                format_mmss(c.target_secs)
                                            )
                                        } else {
                                            format!(
                                                "🔴 Recording Live: {} ({})",
                                                c.current_program_name.unwrap_or_else(|| "Active Session".into()),
                                                format_mmss(c.elapsed_secs)
                                            )
                                        }
                                    }}
                                </div>
                                <div style="font-size:0.78rem;opacity:0.9;margin-top:2px">
                                    {move || {
                                        let c = snapshot.get().capture_run;
                                        format!(
                                            "{} live frames captured · {} distinct phases detected · 16 pinch sensors monitored",
                                            c.frames_recorded, c.phases_detected
                                        )
                                    }}
                                </div>
                            </div>
                        </div>
                    </Show>

                    <div class="card" style="background:rgba(10,16,29,0.55)">
                        <div style="font-size:0.86rem;font-weight:700">"Guided Batch Capture Queue (with Motor Cool-Downs)"</div>
                        <div class="grid-3">
                            <div class="field">
                                <label>"Programs to Capture"</label>
                                <select
                                    class="select"
                                    prop:value=move || batch_preset.get()
                                    on:change=move |ev| batch_preset.set(event_target_value(&ev))
                                >
                                    <option value="all12" selected=move || batch_preset.get() == "all12">
                                        "All 12 Built-in Auto Programs"
                                    </option>
                                    <option value="demo" selected=move || batch_preset.get() == "demo">
                                        "Demo Only (8m quick test)"
                                    </option>
                                    <option value="core4" selected=move || batch_preset.get() == "core4">
                                        "Neck + Back + Glutes + Vigor (4)"
                                    </option>
                                </select>
                            </div>
                            <div class="field">
                                <label>"Capture Length / Program"</label>
                                <select
                                    class="select"
                                    prop:value=move || per_program_mins.get().to_string()
                                    on:change=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                            per_program_mins.set(v);
                                        }
                                    }
                                >
                                    <option value="5" selected=move || per_program_mins.get() == 5>"5 min sample"</option>
                                    <option value="10" selected=move || per_program_mins.get() == 10>"10 min"</option>
                                    <option value="15" selected=move || per_program_mins.get() == 15>"15 min"</option>
                                    <option value="20" selected=move || per_program_mins.get() == 20>"20 min"</option>
                                    <option value="30" selected=move || per_program_mins.get() == 30>"30 min (full program; Demo 8m)"</option>
                                </select>
                            </div>
                            <div class="field">
                                <label>"Motor Cool-Down Between"</label>
                                <select
                                    class="select"
                                    prop:value=move || cooldown_mins.get().to_string()
                                    on:change=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                            cooldown_mins.set(v);
                                        }
                                    }
                                >
                                    <option value="0" selected=move || cooldown_mins.get() == 0>"None (0 min)"</option>
                                    <option value="3" selected=move || cooldown_mins.get() == 3>"3 min"</option>
                                    <option value="5" selected=move || cooldown_mins.get() == 5>"5 min (Recommended)"</option>
                                    <option value="10" selected=move || cooldown_mins.get() == 10>"10 min"</option>
                                </select>
                            </div>
                        </div>

                        <div class="row-between" style="flex-wrap:wrap;gap:10px">
                            <div class="card-sub">
                                {move || {
                                    let ids = preset_program_ids(&batch_preset.get());
                                    let est = estimate_batch_minutes(&ids, per_program_mins.get(), cooldown_mins.get());
                                    format!(
                                        "{} program(s) · Est. total {} · Chair powers off upright during cool-downs & at completion. Saves to /data/captures/ & converts each into a Custom Routine.",
                                        ids.len(),
                                        format_hours_mins(est)
                                    )
                                }}
                            </div>
                            <button
                                class="btn primary sm"
                                disabled=move || snapshot.get().capture_run.active
                                on:click=move |_| {
                                    let ids = preset_program_ids(&batch_preset.get_untracked());
                                    send_action(ClientAction::StartBatchCapture {
                                        program_ids: ids,
                                        per_program_mins: per_program_mins.get_untracked(),
                                        cooldown_mins: cooldown_mins.get_untracked(),
                                    });
                                }
                            >
                                "🤖 Start Batch Capture"
                            </button>
                        </div>
                    </div>

                    <Show when=move || !snapshot.get().captures.is_empty()>
                        <div style="display:flex;flex-direction:column;gap:8px">
                            <div style="font-size:0.84rem;font-weight:700">
                                {move || format!("Captured Telemetry Logs ({})", snapshot.get().captures.len())}
                            </div>
                            <For
                                each=move || snapshot.get().captures
                                key=|c| (c.id.clone(), c.sample_count, c.stage_count)
                                children=move |cap| {
                                    let cid_re = cap.id.clone();
                                    let cid_del = cap.id.clone();
                                    let offsets_str = if cap.unmapped_offsets.is_empty() {
                                        "none".to_string()
                                    } else {
                                        cap.unmapped_offsets
                                            .iter()
                                            .map(|o| o.to_string())
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    };
                                    view! {
                                        <div class="card" style="background:rgba(10,16,29,0.55);padding:12px">
                                            <div class="row-between" style="flex-wrap:wrap">
                                                <div>
                                                    <div style="font-weight:700;font-size:0.92rem">
                                                        {format!("{} ({}s)", cap.program_name, cap.duration_secs)}
                                                    </div>
                                                    <div class="card-sub">
                                                        {format!(
                                                            "{} frames · {} stages extracted · Track {}–{}% · {} hidden firmware bytes [{}]",
                                                            cap.sample_count,
                                                            cap.stage_count,
                                                            cap.min_walk_pct,
                                                            cap.max_walk_pct,
                                                            cap.unmapped_bytes_changed,
                                                            offsets_str
                                                        )}
                                                    </div>
                                                </div>
                                                <div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center">
                                                    <span class=if cap.exposed_manual_telemetry { "badge success" } else { "badge accent" }>
                                                        {if cap.exposed_manual_telemetry { "Manual Techs Exposed" } else { "Firmware-Internal" }}
                                                    </span>
                                                    <button
                                                        class="btn sm"
                                                        on:click=move |_| send_action(ClientAction::TransformCapture { capture_id: cid_re.clone() })
                                                    >
                                                        "🔄 Rebuild Routine"
                                                    </button>
                                                    <button
                                                        class="btn sm danger"
                                                        on:click=move |_| send_action(ClientAction::DeleteCapture { capture_id: cid_del.clone() })
                                                    >
                                                        "🗑"
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                    </Show>
                </section>

                <div class="desktop-cols-2">
                    <section class="card">
                        <div class="card-header">
                            <h2 class="card-title">"Session Duration"</h2>
                            <span class="badge">{move || format!("{} min", status().timer_minutes())}</span>
                        </div>
                        <div class="seg-row">
                            {[10u8, 20, 30].into_iter().map(|mins| {
                                view! {
                                    <button
                                        class=move || if status().timer_minutes() == mins { "seg-btn active" } else { "seg-btn" }
                                        on:click=move |_| send_cmd(ChairCommand::SessionTimer { minutes: mins })
                                    >
                                        {format!("{mins} min")}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </section>

                    <section class="card">
                        <div class="card-header">
                            <h2 class="card-title">"Maximum 4D Intensity"</h2>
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
                    </section>
                </div>
            }
            .into_any(),
        }}
    }
}

#[component]
fn AutoProgramInspector(
    prog: AutoProgramMeta,
    snapshot: ReadSignal<AppSnapshot>,
    set_inspecting: WriteSignal<Option<AutoProgramMeta>>,
    set_tab: WriteSignal<Tab>,
    pending_draft: RwSignal<Option<Routine>>,
) -> impl IntoView {
    let id = prog.id;

    view! {
        <section class="card">
            <div class="card-header" style="flex-wrap:wrap">
                <div>
                    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                        <h2 class="card-title">{prog.name}</h2>
                        <span class="badge accent">"Chair Firmware · Read-Only"</span>
                        <span class="badge">{prog.category}</span>
                    </div>
                    <p class="card-sub" style="margin-top:4px">{prog.subtitle}</p>
                </div>
                <div style="display:flex;gap:8px;flex-wrap:wrap;flex-shrink:0">
                    <button class="btn sm" on:click=move |_| set_inspecting.set(None)>
                        "← Back"
                    </button>
                    <button
                        class=move || {
                            if snapshot.get().status.auto_program_id == id {
                                "btn teal sm"
                            } else {
                                "btn primary sm"
                            }
                        }
                        on:click=move |_| send_cmd(ChairCommand::AutoProgram { program_id: id })
                    >
                        {move || {
                            if snapshot.get().status.auto_program_id == id {
                                "▶ Running on Chair"
                            } else {
                                "▶ Launch on Chair"
                            }
                        }}
                    </button>
                    <button
                        class="btn teal sm"
                        on:click=move |_| {
                            if let Some(tpl) = routine_from_auto_program(id) {
                                pending_draft.set(Some(tpl));
                                set_tab.set(Tab::Routines);
                            }
                        }
                    >
                        "📋 Clone to Custom Routine"
                    </button>
                </div>
            </div>

            <div class="banner info">
                <span>
                    "This preset lives inside the chair's onboard firmware and cannot be modified. Run a Telemetry Capture on the Auto tab to record its exact live phases and convert it into an inspectable Custom Routine."
                </span>
            </div>

            <div class="card" style="background:rgba(10,16,29,0.65)">
                <div class="grid-2">
                    <div class="field">
                        <label>"Target Body Zones"</label>
                        <div style="font-size:0.9rem;font-weight:600">{prog.target_zones}</div>
                    </div>
                    <div class="field">
                        <label>"Primary Techniques"</label>
                        <div style="font-size:0.9rem;font-weight:600">{prog.techniques}</div>
                    </div>
                    <div class="field">
                        <label>"Intensity Profile"</label>
                        <div style="font-size:0.9rem;font-weight:600">{prog.intensity}</div>
                    </div>
                    <div class="field">
                        <label>"Chair Firmware Preset"</label>
                        <div style="font-size:0.9rem;font-weight:600">
                            {format!("Program #{} · BLE Key 0x{:04X} · Default {} min", prog.id, prog.ble_code, prog.default_mins)}
                        </div>
                    </div>
                </div>
            </div>

            {move || {
                let snap = snapshot.get();
                let cap_opt = snap.captures.into_iter().find(|c| c.program_id == id);
                let captured_routine = snap
                    .routines
                    .into_iter()
                    .find(|r| r.id == format!("captured-auto-{id}"));
                match cap_opt {
                    Some(cap) => view! {
                        <div class="card" style="background:rgba(45,212,191,0.06);border-color:rgba(45,212,191,0.28)">
                            <div class="row-between" style="flex-wrap:wrap">
                                <div>
                                    <div style="font-weight:700;font-size:0.92rem">"✓ Captured Live Telemetry"</div>
                                    <div class="card-sub">
                                        {format!(
                                            "{}s recorded · {} samples · Track {}–{}% · {} hidden firmware bytes changed",
                                            cap.duration_secs,
                                            cap.sample_count,
                                            cap.min_walk_pct,
                                            cap.max_walk_pct,
                                            cap.unmapped_bytes_changed
                                        )}
                                    </div>
                                </div>
                                <button
                                    class="btn sm teal"
                                    on:click=move |_| set_tab.set(Tab::Routines)
                                >
                                    "Open Captured Routine →"
                                </button>
                            </div>
                            {captured_routine.map(|r| {
                                view! {
                                    <div style="display:flex;flex-wrap:wrap;gap:6px">
                                        {r.steps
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
                                }
                            })}
                        </div>
                    }
                    .into_any(),
                    None => view! { <div></div> }.into_any(),
                }
            }}
        </section>
    }
}
