use crate::app::{format_mmss, send_action, send_cmd, Tab};
use imperial_protocol::{
    auto_program_display_name, routine_from_auto_program, AppSnapshot, AutoProgramMeta,
    CaptureSummary, ChairCommand, ClientAction, Routine, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use leptos::prelude::*;

fn is_program_captured(captures: &[CaptureSummary], pid: u8, per_mins: u8) -> bool {
    let prog_mins = if pid == 199 { per_mins.min(8) } else { per_mins };
    // Require at least 75% of target duration so an aborted short sample doesn't skip a full capture.
    let min_complete_secs = ((prog_mins as u32) * 60 * 3) / 4;
    captures
        .iter()
        .any(|c| c.program_id == pid && c.duration_secs >= min_complete_secs)
}

fn preset_program_ids(preset: &str, captures: &[CaptureSummary], per_mins: u8) -> Vec<u8> {
    match preset {
        "remaining" => ULTRA_IMPERIAL_AUTO_PROGRAMS
            .iter()
            .filter(|p| !is_program_captured(captures, p.id, per_mins))
            .map(|p| p.id)
            .collect(),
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
    // Initial chair auto-adjust (~3m) runs once on power-on; subsequent programs stay reclined during paused cool-down.
    run_mins + cool_total + 3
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

    let batch_preset = RwSignal::new(String::from("remaining"));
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
                                                    let caps = snapshot.get().captures;
                                                    let complete = is_program_captured(&caps, id, per_program_mins.get());
                                                    let partial = caps.iter().any(|c| c.program_id == id);
                                                    if complete {
                                                        format!("✓ Captured · {}", prog.intensity)
                                                    } else if partial {
                                                        format!("◐ Partial · {}", prog.intensity)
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
                            <Show when=move || snapshot.get().capture_run.active>
                                <button
                                    class="btn sm danger"
                                    on:click=move |_| send_action(ClientAction::StopCapture)
                                >
                                    "⏹ Stop & Save Now"
                                </button>
                            </Show>
                            <Show when=move || {
                                let c = snapshot.get().capture_run;
                                !c.active && !c.auto_passive
                            }>
                                <button
                                    class="btn sm"
                                    on:click=move |_| send_action(ClientAction::StartPassiveCapture)
                                >
                                    "🔴 Manual Record"
                                </button>
                            </Show>
                        </div>
                    </div>

                    <Show when=move || snapshot.get().capture_run.active>
                        <div class=move || {
                            let c = snapshot.get().capture_run;
                            if c.cooling_down {
                                "capture-live-card cooling"
                            } else if c.adjusting {
                                "capture-live-card adjusting"
                            } else {
                                "capture-live-card"
                            }
                        }>
                            <div class="row-between" style="flex-wrap:wrap">
                                <div style="display:flex;align-items:center;gap:8px;min-width:0">
                                    {move || {
                                        let c = snapshot.get().capture_run;
                                        if c.cooling_down {
                                            view! { <span style="font-size:1rem">"❄️"</span> }.into_any()
                                        } else if c.adjusting {
                                            view! { <span style="font-size:1rem">"⚙️"</span> }.into_any()
                                        } else {
                                            view! { <span class="rec-dot"></span> }.into_any()
                                        }
                                    }}
                                    <div style="font-weight:700;font-size:0.94rem">
                                        {move || {
                                            let c = snapshot.get().capture_run;
                                            if c.cooling_down {
                                                format!(
                                                    "Paused Motor Cool-Down ({}/{}) — Next: {} in {}",
                                                    c.queue_index + 1,
                                                    c.queue_total.max(1),
                                                    c.current_program_name.unwrap_or_default(),
                                                    format_mmss(c.cooldown_remaining_secs)
                                                )
                                            } else if c.adjusting {
                                                format!(
                                                    "Auto-Adjust / Skipping Scan ({}/{}): {}",
                                                    c.queue_index + 1,
                                                    c.queue_total.max(1),
                                                    c.current_program_name.unwrap_or_default()
                                                )
                                            } else if c.mode == "batch" || c.mode == "probe" {
                                                format!(
                                                    "Capturing {}/{}: {}",
                                                    c.queue_index + 1,
                                                    c.queue_total.max(1),
                                                    c.current_program_name.unwrap_or_default()
                                                )
                                            } else {
                                                format!(
                                                    "Recording Live: {}",
                                                    c.current_program_name.unwrap_or_else(|| "Active Session".into())
                                                )
                                            }
                                        }}
                                    </div>
                                </div>
                                <div style="display:flex;align-items:center;gap:8px;flex-shrink:0">
                                    <span class=move || {
                                        let c = snapshot.get().capture_run;
                                        if c.cooling_down || c.adjusting { "badge accent" } else { "badge danger" }
                                    }>
                                        {move || {
                                            let c = snapshot.get().capture_run;
                                            if c.cooling_down {
                                                let total = c.cooldown_total_secs.max(1);
                                                let done = total.saturating_sub(c.cooldown_remaining_secs);
                                                let pct = ((done as f64 / total as f64) * 100.0).clamp(0.0, 100.0);
                                                format!("COOL · {:.0}%", pct)
                                            } else if c.adjusting {
                                                format!("ADJUSTING · {} (timer paused)", format_mmss(c.elapsed_secs))
                                            } else if (c.mode == "batch" || c.mode == "probe") && c.target_secs > 0 {
                                                let pct = ((c.elapsed_secs as f64 / c.target_secs as f64) * 100.0).clamp(0.0, 100.0);
                                                format!("{} / {} · {:.0}%", format_mmss(c.elapsed_secs), format_mmss(c.target_secs), pct)
                                            } else {
                                                format!("REC · {}", format_mmss(c.elapsed_secs))
                                            }
                                        }}
                                    </span>
                                    <button
                                        class="btn sm danger"
                                        on:click=move |_| send_action(ClientAction::StopCapture)
                                    >
                                        "⏹ Stop & Save Now"
                                    </button>
                                </div>
                            </div>

                            <div class="progress-track">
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

                            <Show when=move || {
                                let c = snapshot.get().capture_run;
                                (c.mode == "batch" || c.mode == "probe") && c.queue_total > 1
                            }>
                                <div style="display:flex;flex-direction:column;gap:5px">
                                    <div class="row-between" style="font-size:0.76rem;color:var(--muted)">
                                        <span>
                                            {move || {
                                                let c = snapshot.get().capture_run;
                                                format!("Overall Batch Queue: {} of {} completed", c.queue_index, c.queue_total)
                                            }}
                                        </span>
                                        <span>
                                            {move || {
                                                let c = snapshot.get().capture_run;
                                                let total = c.queue_total.max(1) as f64;
                                                let step_frac = if c.cooling_down || c.adjusting {
                                                    0.0
                                                } else if c.target_secs > 0 {
                                                    (c.elapsed_secs as f64 / c.target_secs as f64).clamp(0.0, 1.0)
                                                } else {
                                                    0.0
                                                };
                                                let overall = (((c.queue_index as f64) + step_frac) / total * 100.0).clamp(0.0, 100.0);
                                                format!("{overall:.0}% total")
                                            }}
                                        </span>
                                    </div>
                                    <div class="progress-track sm">
                                        <div
                                            class="progress-fill"
                                            style=move || {
                                                let c = snapshot.get().capture_run;
                                                let total = c.queue_total.max(1) as f64;
                                                let step_frac = if c.cooling_down || c.adjusting {
                                                    0.0
                                                } else if c.target_secs > 0 {
                                                    (c.elapsed_secs as f64 / c.target_secs as f64).clamp(0.0, 1.0)
                                                } else {
                                                    0.0
                                                };
                                                let overall = (((c.queue_index as f64) + step_frac) / total * 100.0).clamp(0.0, 100.0);
                                                format!("width:{overall:.1}%")
                                            }
                                        ></div>
                                    </div>
                                    <div class="queue-chips">
                                        {move || {
                                            let c = snapshot.get().capture_run;
                                            let qidx = c.queue_index;
                                            let cooling = c.cooling_down;
                                            c.queue_program_ids
                                                .into_iter()
                                                .enumerate()
                                                .map(|(idx, pid)| {
                                                    let idx = idx as u32;
                                                    let name = auto_program_display_name(pid);
                                                    let (cls, icon) = if idx < qidx {
                                                        ("queue-chip done", "✓")
                                                    } else if idx == qidx && cooling {
                                                        ("queue-chip cool", "❄️")
                                                    } else if idx == qidx {
                                                        ("queue-chip active", "●")
                                                    } else {
                                                        ("queue-chip", "⏳")
                                                    };
                                                    view! {
                                                        <span class=cls>{format!("{icon} {name}")}</span>
                                                    }
                                                })
                                                .collect_view()
                                        }}
                                    </div>
                                </div>
                            </Show>

                            <Show when=move || {
                                let s = snapshot.get();
                                s.capture_run.mode == "passive" && !s.status.powered_on
                            }>
                                <div style="font-size:0.78rem;color:#fde68a">
                                    "Chair is currently in standby — start an Auto Program on the chair, or click 🤖 Start Batch Capture below to automatically power on and run the full queue."
                                </div>
                            </Show>

                            <div style="font-size:0.78rem;color:var(--muted)">
                                {move || {
                                    let c = snapshot.get().capture_run;
                                    format!(
                                        "{} live BLE frames captured · {} distinct phases detected · 16 pinch sensors monitored",
                                        c.frames_recorded, c.phases_detected
                                    )
                                }}
                            </div>
                        </div>
                    </Show>

                    <div class="card" style="background:rgba(10,16,29,0.55)">
                        <div class="row-between" style="flex-wrap:wrap">
                            <div style="font-size:0.86rem;font-weight:700">"Guided Batch Capture Queue (with Paused Motor Cool-Downs)"</div>
                            <span class="badge teal">
                                {move || {
                                    let caps = snapshot.get().captures;
                                    let mins = per_program_mins.get();
                                    let done = ULTRA_IMPERIAL_AUTO_PROGRAMS
                                        .iter()
                                        .filter(|p| is_program_captured(&caps, p.id, mins))
                                        .count();
                                    format!("{done} / 12 fully captured")
                                }}
                            </span>
                        </div>
                        <div class="grid-3">
                            <div class="field">
                                <label>"Programs to Capture"</label>
                                <select
                                    class="select"
                                    prop:value=move || batch_preset.get()
                                    on:change=move |ev| batch_preset.set(event_target_value(&ev))
                                >
                                    <option value="remaining" selected=move || batch_preset.get() == "remaining">
                                        {move || {
                                            let rem = preset_program_ids("remaining", &snapshot.get().captures, per_program_mins.get()).len();
                                            if rem == 12 {
                                                "All 12 Remaining (Auto-Resume)".to_string()
                                            } else if rem == 0 {
                                                "Remaining Uncaptured (0 left — All Done!)".to_string()
                                            } else {
                                                format!("Resume Remaining ({rem} of 12 left)")
                                            }
                                        }}
                                    </option>
                                    <option value="all12" selected=move || batch_preset.get() == "all12">
                                        "All 12 Built-in Auto Programs (Re-run All)"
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
                                    let caps = snapshot.get().captures;
                                    let mins = per_program_mins.get();
                                    let ids = preset_program_ids(&batch_preset.get(), &caps, mins);
                                    if ids.is_empty() {
                                        "All 12 built-in Auto Programs are already captured! Switch to 'Re-run All' if you want to capture them again.".to_string()
                                    } else {
                                        let est = estimate_batch_minutes(&ids, mins, cooldown_mins.get());
                                        let first_name = auto_program_display_name(ids[0]);
                                        format!(
                                            "{} program(s) starting at {} · Est. total {} · Each session saves immediately to /data/captures/ so you can stop & resume anytime. Detects & skips shoulder auto-adjust and uses paused reclined cool-downs.",
                                            ids.len(),
                                            first_name,
                                            format_hours_mins(est)
                                        )
                                    }
                                }}
                            </div>
                            <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
                                <Show when=move || snapshot.get().read_only>
                                    <button
                                        class="btn sm"
                                        on:click=move |_| send_action(ClientAction::SetReadOnly { read_only: false })
                                    >
                                        "🔓 Unlock Control First"
                                    </button>
                                </Show>
                                <button
                                    class="btn primary sm"
                                    disabled=move || {
                                        let snap = snapshot.get();
                                        let ids = preset_program_ids(&batch_preset.get(), &snap.captures, per_program_mins.get());
                                        (snap.capture_run.active && snap.capture_run.mode == "batch") || ids.is_empty()
                                    }
                                    on:click=move |_| {
                                        let snap = snapshot.get_untracked();
                                        let mins = per_program_mins.get_untracked();
                                        let ids = preset_program_ids(&batch_preset.get_untracked(), &snap.captures, mins);
                                        if !ids.is_empty() {
                                            send_action(ClientAction::StartBatchCapture {
                                                program_ids: ids,
                                                per_program_mins: mins,
                                                cooldown_mins: cooldown_mins.get_untracked(),
                                            });
                                        }
                                    }
                                >
                                    {move || {
                                        let snap = snapshot.get();
                                        let ids = preset_program_ids(&batch_preset.get(), &snap.captures, per_program_mins.get());
                                        if snap.capture_run.active && snap.capture_run.mode == "batch" {
                                            "🤖 Batch Capture Running...".to_string()
                                        } else if ids.is_empty() {
                                            "✓ All 12 Captured".to_string()
                                        } else if batch_preset.get() == "remaining" && ids.len() < 12 {
                                            format!("▶ Resume Batch ({} left)", ids.len())
                                        } else {
                                            "🤖 Start Batch Capture".to_string()
                                        }
                                    }}
                                </button>
                                <button
                                    class="btn sm"
                                    title="Runs ~7 min: each airbag zone alone, then all together, recording every status frame with a label so the live airbag valves can be checked against the zone that inflated. Safe with nobody in the chair."
                                    disabled=move || {
                                        let snap = snapshot.get();
                                        snap.read_only || snap.capture_run.active
                                    }
                                    on:click=move |_| send_action(ClientAction::StartTelemetryProbe)
                                >
                                    {move || {
                                        let snap = snapshot.get();
                                        if snap.capture_run.active && snap.capture_run.mode == "probe" {
                                            "🧭 Mapping Airbags…".to_string()
                                        } else {
                                            "🧭 Map Airbag Telemetry (~7 min)".to_string()
                                        }
                                    }}
                                </button>
                            </div>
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
