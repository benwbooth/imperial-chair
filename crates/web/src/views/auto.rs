use crate::app::send_cmd;
use imperial_protocol::{AppSnapshot, ChairCommand, ULTRA_IMPERIAL_AUTO_PROGRAMS};
use leptos::prelude::*;

#[component]
pub fn AutoView(snapshot: ReadSignal<AppSnapshot>) -> impl IntoView {
    let status = move || snapshot.get().status;

    view! {
        <section class="card">
            <div class="card-header">
                <div>
                    <h2 class="card-title">"12 Ultra Imperial Auto Programs"</h2>
                    <p class="card-sub">"Tap any preset to launch over standard BLE control"</p>
                </div>
            </div>

            <div class="grid-auto">
                {ULTRA_IMPERIAL_AUTO_PROGRAMS
                    .iter()
                    .map(|prog| {
                        let id = prog.id;
                        view! {
                            <button
                                class=move || if status().auto_program_id == id { "prog-card active" } else { "prog-card" }
                                on:click=move |_| send_cmd(ChairCommand::AutoProgram { program_id: id })
                            >
                                <div class="row-between">
                                    <span class="prog-name">{prog.name}</span>
                                    <span class="badge">{prog.category}</span>
                                </div>
                                <div class="prog-desc">{prog.subtitle}</div>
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
}
