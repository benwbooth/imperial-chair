//! End-to-end checks of what the server's routine sequencer does on the chair (EMPTY, clear
//! all round). Each gets past the body scan with a built-in, then runs a temporary routine
//! and reports what the chair really did. The routine is deleted afterwards.
//!
//!   [`steering`]  stages that each use one position-steering mode: where each mech was
//!                 against its target (read from the recording afterwards)
//!   [`recline`]   stages that each hold a different recline pose: how long the chair took
//!                 to get there and where it ended up

use crate::chair::{abort, hands_off, Chair, Res};
use crate::session::Session;
use imperial_protocol::{ClientAction, Routine};
use serde_json::{json, Value};

pub const STEERING_ROUTINE: &str = "zz-steering-check";
pub const RECLINE_ROUTINE: &str = "zz-recline-check";

/// A manual stage as the web app would save it.
fn stage(title: &str, secs: u32, lower_on: bool) -> Value {
    json!({
        "title": title,
        "duration_secs": secs,
        "mode": {
            "kind": "manual",
            "upper_technique": "knead",
            "lower_technique": if lower_on { json!("knead") } else { Value::Null },
            "focus_zone": "whole",
            "width": "medium",
            "speed": 2,
            "strength_4d": 2,
        },
        "zero_gravity": 0,
        "heat_back": 0,
        "heat_foot": 0,
        "air_all": 0,
        "foot_rollers": 0,
        "calf_rollers": 0,
    })
}

fn steering_stage(title: &str, secs: u32, upper: (u8, u8), lower: Option<(u8, u8)>) -> Value {
    let mut step = stage(title, secs, lower.is_some());
    step["upper_range"] = json!({ "min": upper.0, "max": upper.1 });
    if let Some(lower) = lower {
        step["lower_range"] = json!({ "min": lower.0, "max": lower.1 });
    }
    step
}

fn recline_stage(title: &str, secs: u32, back: u8, legs: u8) -> Value {
    let mut step = stage(title, secs, false);
    step["recline"] = json!({ "backrest": back, "legrest": legs });
    step
}

fn routine(id: &str, name: &str, steps: Vec<Value>) -> Routine {
    serde_json::from_value(json!({ "id": id, "name": name, "description": "temporary", "power_off_at_end": false, "steps": steps }))
        .expect("the check's own routine is well-formed")
}

pub fn steering_routine() -> Routine {
    routine(
        STEERING_ROUTINE,
        "zz steering check",
        vec![
            steering_stage("upper point 150, lower point 40", 50, (148, 152), Some((30, 50))),
            steering_stage("upper sweep 110-150, lower whole", 75, (110, 150), Some((0, 80))),
            steering_stage("upper partial 180, lower point 20", 55, (170, 190), Some((10, 30))),
            steering_stage("upper whole, lower off", 35, (70, 240), None),
        ],
    )
}

/// The poses Rest & Restore alternates between, then a mid pose and back.
pub fn recline_routine() -> Routine {
    routine(
        RECLINE_ROUTINE,
        "zz recline check",
        vec![
            recline_stage("massage posture 70/200", 45, 70, 200),
            recline_stage("stretch posture 200/5", 70, 200, 5),
            recline_stage("mid 130/97", 50, 130, 97),
            recline_stage("massage posture again 70/200", 55, 70, 200),
        ],
    )
}

/// Save and start `routine`; the caller follows it stage by stage.
fn start<C: Chair>(s: &mut Session<C>, tag: &str, routine: &Routine) -> Res<()> {
    s.power_on_and_scan(tag, 1)?;
    s.sleep(3.0)?;
    s.act(ClientAction::SaveRoutine { routine: routine.clone() })?;
    s.act(ClientAction::StartRoutine { routine_id: routine.id.clone() })
}

pub fn steering<C: Chair>(s: &mut Session<C>) -> Res<()> {
    let routine = steering_routine();
    start(s, "S", &routine)?;
    let mut last: Option<u32> = None;
    let t0 = s.now();
    while s.now() - t0 < routine.total_secs() as f64 + 60.0 {
        let run = s.c.snapshot()?.routine_run;
        if !run.active {
            if last.is_some() {
                break;
            }
        } else if last != Some(run.step_index) {
            last = Some(run.step_index);
            s.mark(&format!("S stage {}: {}", run.step_index + 1, run.step_title))?;
        }
        s.sleep(0.5)?;
    }
    s.mark("end")?;
    let targets: Vec<Value> = routine.steps.iter().map(|st| json!([st.title, st.upper_range, st.lower_range])).collect();
    s.say(&format!("targets: {}", Value::Array(targets)));
    if last.is_none() {
        return abort("the routine never started");
    }
    Ok(())
}

/// One stage of the recline check.
#[derive(Debug, Clone, PartialEq)]
pub struct Reached {
    pub stage: String,
    pub want: (u8, u8),
    pub start: (u8, u8),
    /// Seconds until the chair was within 6 units of the pose with both motors at rest.
    pub arrived_s: Option<f64>,
    pub end: (u8, u8),
}

pub fn recline<C: Chair>(s: &mut Session<C>) -> Res<Vec<Reached>> {
    let routine = recline_routine();
    start(s, "C", &routine)?;
    let mut results: Vec<Reached> = Vec::new();
    let mut last: Option<u32> = None;
    let mut t_stage = s.now();
    let t0 = s.now();
    let outcome = loop {
        if s.now() - t0 >= routine.total_secs() as f64 + 60.0 {
            break Ok(());
        }
        let snap = match s.c.snapshot() {
            Ok(snap) => snap,
            Err(stop) => break Err(stop),
        };
        let (run, m) = (&snap.routine_run, &snap.status.mechs);
        let here = (m.backrest, m.legrest);
        if snap.status.pinch.any_triggered() {
            break hands_off("a pinch sensor triggered");
        }
        if !run.active {
            if last.is_some() {
                break Ok(());
            }
        } else if last != Some(run.step_index) {
            last = Some(run.step_index);
            t_stage = s.now();
            let Some(step) = routine.steps.get(run.step_index as usize) else {
                break abort(format!("the server reports stage {} of a {}-stage routine", run.step_index + 1, routine.steps.len()));
            };
            let want = step.recline.map(|p| (p.backrest, p.legrest)).unwrap_or(here);
            results.push(Reached { stage: step.title.clone(), want, start: here, arrived_s: None, end: here });
            if let Err(stop) = s.mark(&format!("C stage {}: {}", run.step_index + 1, run.step_title)) {
                break Err(stop);
            }
        }
        if let Some(r) = results.last_mut() {
            let at_rest = m.backrest_dir == 0 && m.legrest_dir == 0;
            if r.arrived_s.is_none() && here.0.abs_diff(r.want.0) <= 6 && here.1.abs_diff(r.want.1) <= 6 && at_rest {
                r.arrived_s = Some(((s.now() - t_stage) * 10.0).round() / 10.0);
            }
            r.end = here;
        }
        if let Err(stop) = s.sleep(0.4) {
            break Err(stop);
        }
    };
    if outcome.is_ok() {
        s.mark("end")?;
    }
    for r in &results {
        s.say(&json!({ "stage": r.stage, "want": [r.want.0, r.want.1], "start": [r.start.0, r.start.1], "arrived_s": r.arrived_s, "end": [r.end.0, r.end.1] }).to_string());
    }
    outcome.map(|_| results)
}
