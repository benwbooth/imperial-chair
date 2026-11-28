//! Multi-stage custom choreographed massage routine model.
//! Routines run safely in the Rust backend by sending verified runtime `0x2001` commands on a timer.

use crate::commands::{
    AirbagZone, ChairCommand, FocusZone, HeatZone, LowerMechTechnique, MassageTechnique,
    MassageWidth, MechSelector, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepMode {
    Auto {
        program_id: u8,
    },
    Manual {
        upper_technique: MassageTechnique,
        lower_technique: Option<LowerMechTechnique>,
        focus_zone: FocusZone,
        width: MassageWidth,
        speed: u8,
        strength_4d: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineStep {
    pub title: String,
    pub duration_secs: u32,
    pub mode: StepMode,
    pub zero_gravity: u8,
    pub heat_back: u8,
    pub heat_foot: u8,
    pub air_all: u8,
    pub foot_rollers: u8,
    pub calf_rollers: u8,
}

impl RoutineStep {
    /// Expand a stage into an ordered list of warranty-safe runtime commands.
    pub fn to_commands(&self) -> Vec<ChairCommand> {
        let mut cmds = Vec::new();
        cmds.push(ChairCommand::ZeroGravity {
            position: self.zero_gravity.min(2),
        });
        match &self.mode {
            StepMode::Auto { program_id } => {
                cmds.push(ChairCommand::AutoProgram {
                    program_id: *program_id,
                });
            }
            StepMode::Manual {
                upper_technique,
                lower_technique,
                focus_zone,
                width,
                speed,
                strength_4d,
            } => {
                cmds.push(ChairCommand::UpperTechnique {
                    technique: *upper_technique,
                });
                if let Some(lower) = lower_technique {
                    cmds.push(ChairCommand::LowerTechnique { technique: *lower });
                }
                cmds.push(ChairCommand::FocusZone {
                    mech: MechSelector::Both,
                    zone: *focus_zone,
                });
                cmds.push(ChairCommand::Width { width: *width });
                cmds.push(ChairCommand::Speed {
                    mech: MechSelector::Both,
                    level: (*speed).clamp(1, 5),
                });
                cmds.push(ChairCommand::Strength4D {
                    level: (*strength_4d).min(5),
                });
            }
        }
        cmds.push(ChairCommand::Heat {
            zone: HeatZone::Back,
            level: self.heat_back.min(3),
        });
        cmds.push(ChairCommand::Heat {
            zone: HeatZone::Foot,
            level: self.heat_foot.min(3),
        });
        cmds.push(ChairCommand::AirbagStrength {
            zone: AirbagZone::All,
            level: self.air_all.min(5),
        });
        cmds.push(ChairCommand::FootRollers {
            speed: self.foot_rollers.min(3),
        });
        cmds.push(ChairCommand::CalfRollers {
            speed: self.calf_rollers.min(3),
        });
        cmds
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routine {
    pub id: String,
    pub name: String,
    pub description: String,
    pub power_off_at_end: bool,
    pub steps: Vec<RoutineStep>,
}

impl Routine {
    pub fn total_secs(&self) -> u32 {
        self.steps.iter().map(|s| s.duration_secs).sum()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineRunState {
    pub active: bool,
    pub paused: bool,
    pub routine_id: Option<String>,
    pub routine_name: Option<String>,
    pub step_index: usize,
    pub total_steps: usize,
    pub step_title: String,
    pub step_remaining_secs: u32,
    pub total_remaining_secs: u32,
}

pub fn default_starter_routines() -> Vec<Routine> {
    vec![
        Routine {
            id: "neck-back-recovery".into(),
            name: "Deep Neck & Back Recovery".into(),
            description: "Warm up with gentle kneading, transition into focused Syner-D shiatsu, and finish with decompression.".into(),
            power_off_at_end: false,
            steps: vec![
                RoutineStep {
                    title: "Warm-Up Full Back Knead".into(),
                    duration_secs: 180,
                    mode: StepMode::Manual {
                        upper_technique: MassageTechnique::Knead,
                        lower_technique: Some(LowerMechTechnique::Knead),
                        focus_zone: FocusZone::Whole,
                        width: MassageWidth::Medium,
                        speed: 2,
                        strength_4d: 2,
                    },
                    zero_gravity: 1,
                    heat_back: 2,
                    heat_foot: 1,
                    air_all: 2,
                    foot_rollers: 1,
                    calf_rollers: 1,
                },
                RoutineStep {
                    title: "Deep 4D Shiatsu Focus".into(),
                    duration_secs: 360,
                    mode: StepMode::Manual {
                        upper_technique: MassageTechnique::Shiatsu4D,
                        lower_technique: Some(LowerMechTechnique::Sync),
                        focus_zone: FocusZone::Partial,
                        width: MassageWidth::Narrow,
                        speed: 3,
                        strength_4d: 4,
                    },
                    zero_gravity: 2,
                    heat_back: 3,
                    heat_foot: 2,
                    air_all: 3,
                    foot_rollers: 2,
                    calf_rollers: 2,
                },
                RoutineStep {
                    title: "Gentle Cool-Down".into(),
                    duration_secs: 180,
                    mode: StepMode::Auto { program_id: 10 }, // Rest & Restore
                    zero_gravity: 1,
                    heat_back: 1,
                    heat_foot: 1,
                    air_all: 1,
                    foot_rollers: 0,
                    calf_rollers: 1,
                },
            ],
        },
        Routine {
            id: "post-workout-stretch".into(),
            name: "Post-Workout Full Stretch".into(),
            description: "Combines Extension stretch, Waist & Glutes mobility, and intense calf/foot reflexology.".into(),
            power_off_at_end: false,
            steps: vec![
                RoutineStep {
                    title: "Full-Body Extension Stretch".into(),
                    duration_secs: 300,
                    mode: StepMode::Auto { program_id: 4 }, // Extension
                    zero_gravity: 2,
                    heat_back: 2,
                    heat_foot: 2,
                    air_all: 4,
                    foot_rollers: 2,
                    calf_rollers: 3,
                },
                RoutineStep {
                    title: "Waist, Hips & Lower Body".into(),
                    duration_secs: 300,
                    mode: StepMode::Auto { program_id: 11 }, // Waist & Glutes
                    zero_gravity: 2,
                    heat_back: 3,
                    heat_foot: 3,
                    air_all: 4,
                    foot_rollers: 3,
                    calf_rollers: 3,
                },
                RoutineStep {
                    title: "Deep Vigor Finish".into(),
                    duration_secs: 240,
                    mode: StepMode::Auto { program_id: 6 }, // Vigor
                    zero_gravity: 1,
                    heat_back: 2,
                    heat_foot: 2,
                    air_all: 3,
                    foot_rollers: 2,
                    calf_rollers: 2,
                },
            ],
        },
        Routine {
            id: "evening-wind-down".into(),
            name: "Evening Wind-Down".into(),
            description: "Slow rhythmic breathing program followed by Night mode with soothing warmth.".into(),
            power_off_at_end: false,
            steps: vec![
                RoutineStep {
                    title: "Breathe & Decompress".into(),
                    duration_secs: 300,
                    mode: StepMode::Auto { program_id: 2 }, // Breathe
                    zero_gravity: 1,
                    heat_back: 2,
                    heat_foot: 2,
                    air_all: 2,
                    foot_rollers: 1,
                    calf_rollers: 1,
                },
                RoutineStep {
                    title: "Night Relaxation".into(),
                    duration_secs: 420,
                    mode: StepMode::Auto { program_id: 9 }, // Night
                    zero_gravity: 2,
                    heat_back: 1,
                    heat_foot: 2,
                    air_all: 1,
                    foot_rollers: 0,
                    calf_rollers: 0,
                },
            ],
        },
    ]
}

/// Returns true if `id` belongs to one of the immutable built-in starter routines.
pub fn is_builtin_routine_id(id: &str) -> bool {
    default_starter_routines().iter().any(|r| r.id == id)
}

/// Always keeps all built-in starter routines intact and pristine at the top,
/// followed by any user-created or cloned custom routines.
pub fn ensure_builtin_routines(saved: Vec<Routine>) -> Vec<Routine> {
    let mut out = default_starter_routines();
    for r in saved {
        if !is_builtin_routine_id(&r.id) {
            out.push(r);
        }
    }
    out
}

/// Creates a customizable routine template seeded from one of the chair's 12 built-in Auto Programs.
pub fn routine_from_auto_program(program_id: u8) -> Option<Routine> {
    let prog = ULTRA_IMPERIAL_AUTO_PROGRAMS
        .iter()
        .find(|p| p.id == program_id)?;
    let duration_secs = if prog.id == 199 { 480 } else { 900 };
    Some(Routine {
        id: format!("auto-{}-copy", prog.id),
        name: format!("{} (Custom)", prog.name),
        description: prog.subtitle.to_string(),
        power_off_at_end: false,
        steps: vec![RoutineStep {
            title: prog.name.to_string(),
            duration_secs,
            mode: StepMode::Auto {
                program_id: prog.id,
            },
            zero_gravity: 1,
            heat_back: 2,
            heat_foot: 1,
            air_all: 3,
            foot_rollers: 2,
            calf_rollers: 2,
        }],
    })
}

/// Proportionally scales all stage durations (in whole minutes, >= 1 min per stage)
/// so their sum equals `target_total_mins` (clamped up to `steps.len()` if smaller).
/// Uses iterative floor-clamping + Largest Remainder (Hamilton) apportionment for exact totals.
pub fn scale_step_durations_to_minutes(steps: &mut [RoutineStep], target_total_mins: u32) {
    let n = steps.len();
    if n == 0 {
        return;
    }
    let target = target_total_mins.max(n as u32);
    let weights: Vec<u64> = steps
        .iter()
        .map(|s| (s.duration_secs.max(60)) as u64)
        .collect();

    let mut locked = vec![false; n];
    let mut mins = vec![0u32; n];
    let mut remaining = target;

    loop {
        let free_weight: u64 = weights
            .iter()
            .enumerate()
            .filter(|(i, _)| !locked[*i])
            .map(|(_, &w)| w)
            .sum();

        if free_weight == 0 {
            break;
        }

        let mut clamped_any = false;
        for i in 0..n {
            if !locked[i] {
                let exact = (remaining as f64) * (weights[i] as f64) / (free_weight as f64);
                if exact < 1.0 {
                    locked[i] = true;
                    mins[i] = 1;
                    remaining = remaining.saturating_sub(1);
                    clamped_any = true;
                }
            }
        }
        if clamped_any {
            continue;
        }

        // Every remaining free stage has exact share >= 1.0; apply Largest Remainder method.
        let mut remainders: Vec<(usize, f64)> = Vec::new();
        let mut assigned = 0u32;
        for i in 0..n {
            if !locked[i] {
                let exact = (remaining as f64) * (weights[i] as f64) / (free_weight as f64);
                let base = (exact.floor() as u32).max(1);
                mins[i] = base;
                assigned += base;
                remainders.push((i, exact - (base as f64)));
            }
        }

        let mut leftover = remaining.saturating_sub(assigned);
        remainders.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        for (idx, _) in remainders {
            if leftover == 0 {
                break;
            }
            mins[idx] += 1;
            leftover -= 1;
        }
        break;
    }

    for (step, m) in steps.iter_mut().zip(mins) {
        step.duration_secs = m.max(1) * 60;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_routines_are_protected_and_preserved() {
        assert!(is_builtin_routine_id("neck-back-recovery"));
        assert!(is_builtin_routine_id("post-workout-stretch"));
        assert!(is_builtin_routine_id("evening-wind-down"));
        assert!(!is_builtin_routine_id("neck-back-recovery-copy-1"));

        let mut tampered_builtin = default_starter_routines().remove(0);
        tampered_builtin.name = "Corrupted".into();

        let mut custom = tampered_builtin.clone();
        custom.id = "neck-back-recovery-copy-1".into();
        custom.name = "My Custom Clone".into();

        let merged = ensure_builtin_routines(vec![tampered_builtin, custom.clone()]);
        assert_eq!(merged.len(), 4);
        assert_eq!(merged[0].name, "Deep Neck & Back Recovery");
        assert_eq!(merged[3].id, "neck-back-recovery-copy-1");
        assert_eq!(merged[3].name, "My Custom Clone");
    }

    #[test]
    fn auto_program_template_builds_valid_routine() {
        let r = routine_from_auto_program(4).expect("Extension auto program");
        assert!(!is_builtin_routine_id(&r.id));
        assert_eq!(r.steps.len(), 1);
        assert_eq!(r.steps[0].mode, StepMode::Auto { program_id: 4 });
    }

    #[test]
    fn proportional_scaling_hits_exact_window() {
        // 3m + 6m + 3m (12m) -> 30m => 8m + 15m + 7m = 30m
        let mut r = default_starter_routines().remove(0);
        scale_step_durations_to_minutes(&mut r.steps, 30);
        let mins: Vec<u32> = r.steps.iter().map(|s| s.duration_secs / 60).collect();
        assert_eq!(mins, vec![8, 15, 7]);
        assert_eq!(r.total_secs(), 30 * 60);

        // Exact 1:3 ratio (1m + 3m -> 20m => 5m + 15m)
        let mut two = default_starter_routines().remove(2);
        two.steps[0].duration_secs = 60;
        two.steps[1].duration_secs = 180;
        scale_step_durations_to_minutes(&mut two.steps, 20);
        let mins2: Vec<u32> = two.steps.iter().map(|s| s.duration_secs / 60).collect();
        assert_eq!(mins2, vec![5, 15]);

        // Extreme ratio clamping (1m + 100m -> 5m => 1m + 4m)
        two.steps[0].duration_secs = 60;
        two.steps[1].duration_secs = 6000;
        scale_step_durations_to_minutes(&mut two.steps, 5);
        let mins3: Vec<u32> = two.steps.iter().map(|s| s.duration_secs / 60).collect();
        assert_eq!(mins3, vec![1, 4]);

        // Minimum 1 min per stage when target < stage count
        scale_step_durations_to_minutes(&mut r.steps, 1);
        let mins4: Vec<u32> = r.steps.iter().map(|s| s.duration_secs / 60).collect();
        assert_eq!(mins4, vec![1, 1, 1]);
    }
}
