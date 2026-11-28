//! Multi-stage custom choreographed massage routine model.
//! Routines run safely in the Rust backend by sending verified runtime `0x2001` commands on a timer.

use crate::commands::{
    AirbagZone, ChairCommand, FocusZone, HeatZone, LowerMechTechnique, MassageTechnique,
    MassageWidth, MechSelector,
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
