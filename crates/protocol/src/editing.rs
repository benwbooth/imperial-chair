//! Building routines: new steps and routines, copies (shared by the web app
//! and the iOS app so both make them the same way).

use crate::commands::{FocusZone, LowerMechTechnique, MassageTechnique, MassageWidth};
use crate::routine::{is_builtin_routine_id, Routine, RoutineStep, StepMode};

/// A new manual stage, numbered `n` ("Stage 3").
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn blank_step(n: u32) -> RoutineStep {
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
        airbags: None,
        upper_range: None,
        lower_range: None,
        recline: None,
        lower_speed: None,
        upper_off: false,
    }
}

/// A new two-stage routine with an id and name none of `existing` has.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn new_routine_template(existing: Vec<Routine>) -> Routine {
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

/// A copy of `source` with a new id and a "(Copy)" name.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn clone_routine(source: Routine, existing: Vec<Routine>) -> Routine {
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

/// The steps stretched or shrunk to last `minutes` in all.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn fit_steps_to_minutes(steps: Vec<RoutineStep>, minutes: u32) -> Vec<RoutineStep> {
    let mut steps = steps;
    crate::routine::scale_step_durations_to_minutes(&mut steps, minutes);
    steps
}
