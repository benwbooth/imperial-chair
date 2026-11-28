use crate::app::{send_cmd, Tab};
use imperial_protocol::{
    routine_from_auto_program, AppSnapshot, AutoProgramMeta, ChairCommand, Routine,
    ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use leptos::prelude::*;

#[component]
pub fn AutoView(
    snapshot: ReadSignal<AppSnapshot>,
    set_tab: WriteSignal<Tab>,
    pending_draft: RwSignal<Option<Routine>>,
) -> impl IntoView {
    let status = move || snapshot.get().status;
    let (inspecting, set_inspecting) = signal::<Option<AutoProgramMeta>>(None);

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
                                            <span>{prog.intensity}</span>
                                            <span>"Inspect →"</span>
                                        </div>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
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
                    "This preset lives inside the chair's onboard firmware and cannot be modified. To customize timing, heat, airbags, rollers, or add follow-up stages, click \"Clone to Custom Routine\"."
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
        </section>
    }
}
