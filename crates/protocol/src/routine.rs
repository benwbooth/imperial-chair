//! Multi-stage custom choreographed massage routine model.
//! Routines run safely in the Rust backend by sending verified runtime `0x2001` commands on a timer.

use crate::commands::{
    AirbagZone, ChairCommand, FocusZone, HeatZone, LowerMechTechnique, MassageTechnique,
    MassageWidth, MechSelector, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use crate::position::TrackRange;
use serde::{Deserialize, Serialize};

/// Per-zone airbag levels for a stage (0 = off, 1–5). Zones combine on the chair, and each
/// keeps its own pressure. Shoulder includes the arm bags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct AirbagLevels {
    pub shoulder: u8,
    pub back: u8,
    pub hips: u8,
    pub calf_leg: u8,
    pub foot: u8,
}

impl AirbagLevels {
    pub const ZONES: [(AirbagZone, &'static str); 5] = [
        (AirbagZone::Shoulder, "Shoulder/Arm"),
        (AirbagZone::Back, "Back"),
        (AirbagZone::Hips, "Hips"),
        (AirbagZone::CalfLeg, "Calf/Leg"),
        (AirbagZone::Foot, "Foot"),
    ];

    pub fn as_array(&self) -> [u8; 5] {
        [self.shoulder, self.back, self.hips, self.calf_leg, self.foot]
    }

    pub fn get(&self, zone: AirbagZone) -> u8 {
        match zone {
            AirbagZone::Shoulder | AirbagZone::Arm => self.shoulder,
            AirbagZone::Back => self.back,
            AirbagZone::Hips => self.hips,
            AirbagZone::CalfLeg => self.calf_leg,
            AirbagZone::Foot => self.foot,
            AirbagZone::All => 0,
        }
    }

    pub fn set(&mut self, zone: AirbagZone, level: u8) {
        let level = level.min(5);
        match zone {
            AirbagZone::Shoulder | AirbagZone::Arm => self.shoulder = level,
            AirbagZone::Back => self.back = level,
            AirbagZone::Hips => self.hips = level,
            AirbagZone::CalfLeg => self.calf_leg = level,
            AirbagZone::Foot => self.foot = level,
            AirbagZone::All => {}
        }
    }

    /// Short label like "Shoulder/Arm 5 · Back 3", or "off".
    pub fn summary(&self) -> String {
        let parts: Vec<String> = Self::ZONES
            .iter()
            .filter(|(z, _)| self.get(*z) > 0)
            .map(|(z, name)| format!("{name} {}", self.get(*z)))
            .collect();
        if parts.is_empty() {
            "off".into()
        } else {
            parts.join(" · ")
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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
    /// Per-zone airbags. When set it replaces `air_all` for this stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airbags: Option<AirbagLevels>,
    /// Where the upper / lower mech should work during this stage. When set, the sequencer
    /// steers that mech there instead of using the stage's focus zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upper_range: Option<TrackRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lower_range: Option<TrackRange>,
    /// The recline pose to hold during this stage. When set, the sequencer steers the
    /// backrest and legrest there and the zero-gravity preset is not sent (the preset key
    /// would drive the chair to its own posture, upright for preset 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recline: Option<crate::recline::ReclinePose>,
    /// The lower mech's speed (1–5) when it is to differ from the stage's speed, which
    /// otherwise applies to both mechs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lower_speed: Option<u8>,
    /// The upper mech rests during this stage: only the lower mech works (or neither, for a
    /// pause). The stage's upper technique is then ignored.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub upper_off: bool,
}

impl RoutineStep {
    /// Expand a stage into an ordered list of warranty-safe runtime commands.
    pub fn to_commands(&self) -> Vec<ChairCommand> {
        let mut cmds = Vec::new();
        if self.recline.is_none() {
            cmds.push(ChairCommand::ZeroGravity {
                position: self.zero_gravity.min(2),
            });
        }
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
                // An upper mech that is to rest gets no technique here; the sequencer switches
                // off whatever it is running (the technique keys toggle).
                if !self.upper_off {
                    cmds.push(ChairCommand::UpperTechnique {
                        technique: *upper_technique,
                    });
                }
                if let Some(lower) = lower_technique {
                    cmds.push(ChairCommand::LowerTechnique { technique: *lower });
                }
                // A mech with a position target gets its zone from the position controller.
                match (self.upper_range.is_some(), self.lower_range.is_some()) {
                    (false, false) => cmds.push(ChairCommand::FocusZone {
                        mech: MechSelector::Both,
                        zone: *focus_zone,
                    }),
                    (false, true) => cmds.push(ChairCommand::FocusZone {
                        mech: MechSelector::Upper,
                        zone: *focus_zone,
                    }),
                    (true, false) if lower_technique.is_some() => cmds.push(ChairCommand::FocusZone {
                        mech: MechSelector::Lower,
                        zone: *focus_zone,
                    }),
                    _ => {}
                }
                cmds.push(ChairCommand::Width { width: *width });
                match self.lower_speed.filter(|_| lower_technique.is_some()) {
                    Some(lower) if lower.clamp(1, 5) != (*speed).clamp(1, 5) => {
                        cmds.push(ChairCommand::Speed {
                            mech: MechSelector::Upper,
                            level: (*speed).clamp(1, 5),
                        });
                        cmds.push(ChairCommand::Speed {
                            mech: MechSelector::Lower,
                            level: lower.clamp(1, 5),
                        });
                    }
                    _ => cmds.push(ChairCommand::Speed {
                        mech: MechSelector::Both,
                        level: (*speed).clamp(1, 5),
                    }),
                }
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
        if let Some(air) = &self.airbags {
            // 0x250F clears every zone; each zone toggle then adds to the set.
            cmds.push(ChairCommand::AirbagToggle {
                zone: AirbagZone::All,
                on: false,
            });
            for (zone, _) in AirbagLevels::ZONES {
                let level = air.get(zone);
                if level > 0 {
                    cmds.push(ChairCommand::AirbagToggle { zone, on: true });
                    cmds.push(ChairCommand::AirbagStrength { zone, level });
                }
            }
        } else if self.air_all == 0 {
            // Strength 0 (0x251D) leaves the zones enabled, and an enabled leg zone has the
            // chair working the legrest by itself; 0x250F is what switches them off.
            cmds.push(ChairCommand::AirbagToggle {
                zone: AirbagZone::All,
                on: false,
            });
        } else {
            cmds.push(ChairCommand::AirbagStrength {
                zone: AirbagZone::All,
                level: self.air_all.min(5),
            });
        }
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct RoutineRunState {
    pub active: bool,
    pub paused: bool,
    pub routine_id: Option<String>,
    pub routine_name: Option<String>,
    pub step_index: u32,
    pub total_steps: u32,
    pub step_title: String,
    pub step_remaining_secs: u32,
    pub total_remaining_secs: u32,
}

#[allow(clippy::too_many_arguments)]
fn manual_step(
    title: &str,
    mins: u32,
    upper_technique: MassageTechnique,
    lower_technique: Option<LowerMechTechnique>,
    focus_zone: FocusZone,
    width: MassageWidth,
    speed: u8,
    strength_4d: u8,
    zero_gravity: u8,
    heat_back: u8,
    heat_foot: u8,
    air_all: u8,
    foot_rollers: u8,
    calf_rollers: u8,
) -> RoutineStep {
    RoutineStep {
        title: title.into(),
        duration_secs: mins * 60,
        mode: StepMode::Manual {
            upper_technique,
            lower_technique,
            focus_zone,
            width,
            speed,
            strength_4d,
        },
        zero_gravity,
        heat_back,
        heat_foot,
        air_all,
        foot_rollers,
        calf_rollers,
        airbags: None,
        upper_range: None,
        lower_range: None,
        recline: None,
        lower_speed: None,
        upper_off: false,
    }
}

#[allow(clippy::too_many_arguments)]
fn auto_step(
    title: &str,
    mins: u32,
    program_id: u8,
    zero_gravity: u8,
    heat_back: u8,
    heat_foot: u8,
    air_all: u8,
    foot_rollers: u8,
    calf_rollers: u8,
) -> RoutineStep {
    RoutineStep {
        title: title.into(),
        duration_secs: mins * 60,
        mode: StepMode::Auto { program_id },
        zero_gravity,
        heat_back,
        heat_foot,
        air_all,
        foot_rollers,
        calf_rollers,
        airbags: None,
        upper_range: None,
        lower_range: None,
        recline: None,
        lower_speed: None,
        upper_off: false,
    }
}

/// Built-in 30-minute example routines:
/// - The 3 original reference routines (30 min each)
/// - 10 creative deep-tissue intense 30-minute routines with wide variation
///   across neck/shoulders, lower back/lumbar, Syner-D dual-mech, and recovery.
pub fn default_starter_routines() -> Vec<Routine> {
    vec![
        // --- Original 3 Reference Routines (30 min each) ---
        Routine {
            id: "neck-back-recovery".into(),
            name: "Deep Neck & Back Recovery".into(),
            description: "Warm up with gentle kneading, transition into focused Syner-D shiatsu, and finish with decompression.".into(),
            power_off_at_end: false,
            steps: vec![
                manual_step("Warm-Up Full Back Knead", 8, MassageTechnique::Knead, Some(LowerMechTechnique::Knead), FocusZone::Whole, MassageWidth::Medium, 2, 2, 1, 2, 1, 2, 1, 1),
                manual_step("Deep 4D Shiatsu Focus", 15, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Narrow, 3, 4, 2, 3, 2, 3, 2, 2),
                auto_step("Gentle Cool-Down", 7, 10, 1, 1, 1, 1, 0, 1),
            ],
        },
        Routine {
            id: "post-workout-stretch".into(),
            name: "Post-Workout Full Stretch".into(),
            description: "Combines Extension stretch, Waist & Glutes mobility, and intense calf/foot reflexology.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Full-Body Extension Stretch", 11, 4, 2, 2, 2, 4, 2, 3),
                auto_step("Waist, Hips & Lower Body", 11, 11, 2, 3, 3, 4, 3, 3),
                auto_step("Deep Vigor Finish", 8, 6, 1, 2, 2, 3, 2, 2),
            ],
        },
        Routine {
            id: "evening-wind-down".into(),
            name: "Evening Wind-Down".into(),
            description: "Slow rhythmic breathing program followed by Night mode with soothing warmth.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Breathe & Decompress", 12, 2, 1, 2, 2, 2, 1, 1),
                auto_step("Night Relaxation", 18, 9, 2, 1, 2, 1, 0, 0),
            ],
        },

        // --- 10 New Creative Deep-Tissue Intense Routines + Glute Hammer (30 min each) ---
        Routine {
            id: "neck-trap-crusher".into(),
            name: "Neck & Trap Trigger-Point Crusher".into(),
            description: "Heavy upper-back, traps, and cervical release with narrow max-4D shiatsu, intense sync work, and percussive trap knocking.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Upper Back Heat Prep", 4, 3, 1, 3, 1, 3, 1, 1),
                manual_step("Narrow 4D Shiatsu — Neck & Traps", 8, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Knead), FocusZone::Partial, MassageWidth::Narrow, 3, 5, 2, 3, 1, 4, 1, 1),
                manual_step("High-Pressure Shoulder Blade Sync", 7, MassageTechnique::Sync, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Medium, 4, 5, 2, 3, 2, 5, 2, 2),
                manual_step("Deep Percussive Trap Knock", 7, MassageTechnique::Knock, Some(LowerMechTechnique::Knead), FocusZone::Point, MassageWidth::Narrow, 4, 5, 2, 3, 1, 4, 1, 1),
                auto_step("Cervical Deep Flush & Release", 4, 3, 1, 2, 1, 2, 1, 1),
            ],
        },
        Routine {
            id: "lumbar-ironwork".into(),
            name: "Lumbar & Lower Back Ironwork".into(),
            description: "Relentless deep-tissue pressure targeting lumbar erectors, sacrum, hips, and glutes with full back heat and airbag anchoring.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Heated Spinal Mobilization", 5, 7, 2, 3, 2, 3, 1, 2),
                manual_step("Deep 4D Shiatsu — Lower Back", 9, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Narrow, 3, 5, 2, 3, 2, 4, 2, 2),
                auto_step("Heavy Waist, Hips & Glutes", 7, 11, 2, 3, 2, 5, 2, 3),
                manual_step("Syner-D Knead & Knock — Sacrum", 6, MassageTechnique::KneadRub, Some(LowerMechTechnique::Knock), FocusZone::Point, MassageWidth::Medium, 4, 5, 2, 3, 2, 4, 2, 2),
                auto_step("Lumbar Decompression Finish", 3, 4, 1, 2, 1, 3, 1, 2),
            ],
        },
        Routine {
            id: "dual-zone-neck-lumbar".into(),
            name: "Dual-Zone Assault: Neck + Lower Back".into(),
            description: "Alternates maximum-depth 4D work between upper neck/shoulders and lower lumbar/glutes for total spine relief.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Neck & Shoulder Deep Lock-In", 5, 3, 2, 3, 1, 4, 1, 2),
                manual_step("Intense Upper Neck & Shoulders 4D", 7, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Knead), FocusZone::Partial, MassageWidth::Narrow, 4, 5, 2, 3, 2, 4, 2, 2),
                auto_step("Deep Back & Spine Lock-In", 5, 7, 2, 3, 2, 4, 2, 2),
                manual_step("Intense Lower Back & Lumbar 4D", 7, MassageTechnique::Tuina, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Narrow, 4, 5, 2, 3, 2, 5, 2, 2),
                manual_step("Full-Spine Sync Hammer Finish", 6, MassageTechnique::Sync, Some(LowerMechTechnique::Knock), FocusZone::Whole, MassageWidth::Medium, 5, 5, 2, 3, 2, 4, 2, 2),
            ],
        },
        Routine {
            id: "desk-warrior-rescue".into(),
            name: "Desk-Warrior Tech-Neck & Lumbar Rescue".into(),
            description: "Counteracts hours of sitting: base-of-skull shiatsu, chest-opening stretch, and deep hip/lumbar decompression.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Neck & Shoulder Tension Opener", 5, 3, 1, 3, 1, 3, 1, 1),
                manual_step("Narrow Scapula & Cervical Shiatsu", 7, MassageTechnique::Shiatsu, Some(LowerMechTechnique::Knead), FocusZone::Point, MassageWidth::Narrow, 2, 5, 2, 3, 1, 4, 1, 2),
                auto_step("Chest & Spine Extension Stretch", 6, 4, 2, 3, 2, 5, 2, 2),
                manual_step("Wide-Track Glute & Lumbar Knead", 7, MassageTechnique::KneadReverse, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Wide, 3, 5, 2, 3, 2, 5, 2, 2),
                auto_step("Waist & Glutes Mobility Flush", 5, 11, 1, 2, 2, 3, 2, 2),
            ],
        },
        Routine {
            id: "zerog-shiatsu-slowburn".into(),
            name: "Zero-G 4D Shiatsu Slow Burn".into(),
            description: "Deliberate, ultra-slow maximum-depth 4D acupressure in full Zero-G 2 so bodyweight maximizes roller penetration.".into(),
            power_off_at_end: false,
            steps: vec![
                manual_step("Slow Heated Full-Track Knead", 5, MassageTechnique::Knead, Some(LowerMechTechnique::Knead), FocusZone::Whole, MassageWidth::Medium, 2, 4, 2, 3, 2, 3, 1, 1),
                manual_step("Ultra-Slow Deep 4D Trigger Hold", 8, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Knead), FocusZone::Point, MassageWidth::Narrow, 1, 5, 2, 3, 2, 4, 1, 2),
                manual_step("Ultra-Slow Full-Spine 4D Shiatsu", 9, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Sync), FocusZone::Whole, MassageWidth::Narrow, 2, 5, 2, 3, 3, 4, 2, 2),
                manual_step("Deep Partial Acupressure Hold", 8, MassageTechnique::Shiatsu, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Medium, 1, 5, 2, 3, 3, 5, 2, 2),
            ],
        },
        Routine {
            id: "synerd-percussive-flush".into(),
            name: "Syner-D Percussive Rhythm & Flush".into(),
            description: "High-tempo tapping, heavy knocking, and synchronized dual-mech percussion to break up dense muscle knots and fascia.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Energizing Vigor Warm-Up", 4, 6, 1, 2, 1, 3, 2, 2),
                manual_step("Rapid Dual-Mech Tapping Blitz", 7, MassageTechnique::TappingRhythm, Some(LowerMechTechnique::Knock), FocusZone::Whole, MassageWidth::Wide, 5, 4, 1, 2, 2, 4, 2, 2),
                manual_step("Heavy Partial-Zone Knocking", 7, MassageTechnique::Knock, Some(LowerMechTechnique::Knead), FocusZone::Partial, MassageWidth::Narrow, 5, 5, 2, 3, 2, 4, 2, 2),
                manual_step("Deep Synced Knead+Tap Full Back", 7, MassageTechnique::Sync, Some(LowerMechTechnique::Sync), FocusZone::Whole, MassageWidth::Medium, 4, 5, 2, 3, 2, 5, 3, 3),
                auto_step("Post-Workout Circulation Flush", 5, 8, 1, 2, 2, 3, 2, 2),
            ],
        },
        Routine {
            id: "athletic-leg-crusher".into(),
            name: "Athletic Recovery & Leg Crusher".into(),
            description: "Built for heavy training days: max airbag compression, intense calf/foot reflexology, and deep glute/lumbar recovery.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Post-Workout Full Activation", 6, 8, 2, 2, 3, 4, 3, 3),
                manual_step("Max Compression & Calf/Foot Drive", 8, MassageTechnique::Knead, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Wide, 4, 5, 2, 3, 3, 5, 3, 3),
                auto_step("Deep Vigor Total-Body Drive", 8, 6, 2, 3, 3, 5, 3, 3),
                auto_step("Waist, Glutes & Leg Stretch", 8, 11, 2, 3, 2, 4, 3, 3),
            ],
        },
        Routine {
            id: "spinal-traction-deep".into(),
            name: "Heavy-Duty Spinal Traction & Stretch".into(),
            description: "Pairs aggressive airbag-anchored full-body stretching with deep narrow paraspinal 4D roller tracking.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Anchored Extension Stretch", 7, 4, 2, 3, 2, 5, 2, 3),
                manual_step("Narrow Paraspinal 4D Shiatsu", 8, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Sync), FocusZone::Whole, MassageWidth::Narrow, 3, 5, 2, 3, 2, 4, 2, 2),
                auto_step("Deep Back & Spine Decompression", 8, 7, 2, 3, 2, 5, 2, 2),
                manual_step("Wide-Track Sync & Final Unwind", 7, MassageTechnique::Sync, Some(LowerMechTechnique::Knead), FocusZone::Whole, MassageWidth::Wide, 3, 5, 1, 2, 2, 4, 2, 2),
            ],
        },
        Routine {
            id: "hot-stone-deep-melt".into(),
            name: "Hot-Stone Deep Tissue Melt".into(),
            description: "Maximum back and foot heat throughout, progressively ramping from wide warm kneading to max-4D shiatsu and deep vigor.".into(),
            power_off_at_end: false,
            steps: vec![
                manual_step("Thermal Saturation — Wide Knead", 6, MassageTechnique::Knead, Some(LowerMechTechnique::Knead), FocusZone::Whole, MassageWidth::Wide, 2, 3, 2, 3, 3, 3, 1, 1),
                manual_step("Hot Deep 4D — Narrow Focus", 8, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Knead), FocusZone::Partial, MassageWidth::Narrow, 2, 5, 2, 3, 3, 4, 2, 2),
                manual_step("Hot Deep Tuina — Medium Track", 8, MassageTechnique::Tuina, Some(LowerMechTechnique::Sync), FocusZone::Whole, MassageWidth::Medium, 2, 5, 2, 3, 3, 5, 2, 2),
                auto_step("Heated Vigor Full-Body Integration", 8, 6, 2, 3, 3, 4, 2, 2),
            ],
        },
        Routine {
            id: "synerd-contrast-wave".into(),
            name: "Syner-D Contrast Wave (Fast / Slow)".into(),
            description: "Alternates brisk wide-track flushing waves with slow max-depth 4D pressure so muscles stay responsive across the full 30 minutes.".into(),
            power_off_at_end: false,
            steps: vec![
                manual_step("Brisk Wide-Track Sync Flush", 5, MassageTechnique::Sync, Some(LowerMechTechnique::Sync), FocusZone::Whole, MassageWidth::Wide, 5, 4, 1, 2, 2, 4, 2, 2),
                manual_step("Slow Max-4D Trigger Shiatsu", 6, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Knead), FocusZone::Point, MassageWidth::Narrow, 2, 5, 2, 3, 2, 4, 2, 2),
                manual_step("Fast Percussive Full-Back Knock", 5, MassageTechnique::Knock, Some(LowerMechTechnique::Knock), FocusZone::Whole, MassageWidth::Medium, 5, 4, 1, 3, 2, 3, 2, 2),
                manual_step("Slow Max-4D Partial Shiatsu", 6, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Narrow, 2, 5, 2, 3, 2, 5, 2, 2),
                auto_step("Deep Extension Reset", 4, 4, 2, 3, 2, 5, 2, 3),
                auto_step("High-Energy Vigor Finale", 4, 6, 1, 2, 2, 4, 2, 2),
            ],
        },
        Routine {
            id: "glute-hammer-intense".into(),
            name: "Glute & Hip Hammer (Max Lower-Mech)".into(),
            description: "All-out 30-minute glute, piriformis, and hip assault in Zero-G 2 using max lower-mech 4D shiatsu, heavy knocking, wide kneading, and max hip airbag compression.".into(),
            power_off_at_end: false,
            steps: vec![
                auto_step("Heated Hip & Glute Opener", 5, 11, 2, 3, 2, 4, 2, 2),
                manual_step("Max-4D Glute & Piriformis Shiatsu", 7, MassageTechnique::Shiatsu4D, Some(LowerMechTechnique::Sync), FocusZone::Partial, MassageWidth::Narrow, 3, 5, 2, 3, 2, 5, 2, 3),
                manual_step("Heavy Lower-Mech Glute Knocking", 6, MassageTechnique::Knock, Some(LowerMechTechnique::Knock), FocusZone::Point, MassageWidth::Medium, 5, 5, 2, 3, 2, 5, 2, 3),
                manual_step("Wide-Track Crushing Glute Knead", 7, MassageTechnique::Sync, Some(LowerMechTechnique::Knead), FocusZone::Partial, MassageWidth::Wide, 4, 5, 2, 3, 2, 5, 3, 3),
                auto_step("Waist, Hips & Glutes Power Finish", 5, 11, 2, 3, 2, 5, 2, 3),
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
    let duration_secs = if prog.id == 199 { 480 } else { 1800 };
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
            airbags: None,
            upper_range: None,
            lower_range: None,
            recline: None,
            lower_speed: None,
            upper_off: false,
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
    fn all_builtin_routines_are_30_minutes_and_unique() {
        let starters = default_starter_routines();
        assert_eq!(starters.len(), 14);
        let mut ids = std::collections::HashSet::new();
        for r in &starters {
            assert!(ids.insert(r.id.clone()), "duplicate built-in id {}", r.id);
            assert_eq!(
                r.total_secs(),
                30 * 60,
                "built-in '{}' should be 30 min, got {}s",
                r.name,
                r.total_secs()
            );
            assert!(!r.steps.is_empty());
        }
    }

    #[test]
    fn builtin_routines_are_protected_and_preserved() {
        assert!(is_builtin_routine_id("neck-back-recovery"));
        assert!(is_builtin_routine_id("post-workout-stretch"));
        assert!(is_builtin_routine_id("evening-wind-down"));
        assert!(is_builtin_routine_id("neck-trap-crusher"));
        assert!(is_builtin_routine_id("lumbar-ironwork"));
        assert!(!is_builtin_routine_id("neck-back-recovery-copy-1"));

        let mut tampered_builtin = default_starter_routines().remove(0);
        tampered_builtin.name = "Corrupted".into();

        let mut custom = tampered_builtin.clone();
        custom.id = "neck-back-recovery-copy-1".into();
        custom.name = "My Custom Clone".into();

        let merged = ensure_builtin_routines(vec![tampered_builtin, custom.clone()]);
        assert_eq!(merged.len(), 15);
        assert_eq!(merged[0].name, "Deep Neck & Back Recovery");
        assert_eq!(merged[14].id, "neck-back-recovery-copy-1");
        assert_eq!(merged[14].name, "My Custom Clone");
    }

    #[test]
    fn auto_program_template_builds_valid_routine() {
        let r = routine_from_auto_program(4).expect("Extension auto program");
        assert!(!is_builtin_routine_id(&r.id));
        assert_eq!(r.steps.len(), 1);
        assert_eq!(r.total_secs(), 30 * 60);
        assert_eq!(r.steps[0].mode, StepMode::Auto { program_id: 4 });
    }

    #[test]
    fn proportional_scaling_hits_exact_window() {
        // 8m + 15m + 7m (30m) -> 20m => 5m + 10m + 5m = 20m
        let mut r = default_starter_routines().remove(0);
        scale_step_durations_to_minutes(&mut r.steps, 20);
        let mins: Vec<u32> = r.steps.iter().map(|s| s.duration_secs / 60).collect();
        assert_eq!(mins, vec![5, 10, 5]);
        assert_eq!(r.total_secs(), 20 * 60);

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

#[cfg(test)]
mod airbag_tests {
    use super::*;

    #[test]
    fn a_stage_without_airbags_switches_the_zones_off() {
        // Strength 0 alone (0x251D) leaves the zones enabled; 0x250F is what clears them.
        let mut step = crate::editing::blank_step(1);
        step.air_all = 0;
        let codes: Vec<u16> = step.to_commands().iter().filter_map(|c| c.to_key_code()).collect();
        assert!(codes.contains(&0x250F), "{codes:04x?}");
        assert!(!codes.contains(&0x251D), "{codes:04x?}");
        step.air_all = 3;
        let codes: Vec<u16> = step.to_commands().iter().filter_map(|c| c.to_key_code()).collect();
        assert!(codes.contains(&0x2512) && !codes.contains(&0x250F), "{codes:04x?}");
    }

    #[test]
    fn an_upper_mech_that_rests_gets_no_technique_and_no_steering() {
        let mut step = crate::editing::blank_step(1);
        step.upper_off = true;
        step.upper_range = Some(crate::position::TrackRange::new(100, 104));
        assert!(!step.to_commands().iter().any(|c| matches!(c, ChairCommand::UpperTechnique { .. })));
        assert!(step.to_commands().iter().any(|c| matches!(c, ChairCommand::LowerTechnique { .. })));
        assert!(crate::position::StageSteering::for_step(&step).is_none(), "nothing to steer");
        step.upper_off = false;
        assert!(crate::position::StageSteering::for_step(&step).is_some());
    }

    #[test]
    fn per_zone_airbags_clear_then_add_each_zone() {
        let mut step = routine_from_auto_program(3).unwrap().steps[0].clone();
        step.airbags = Some(AirbagLevels { shoulder: 5, back: 0, hips: 2, calf_leg: 0, foot: 0 });
        let air: Vec<ChairCommand> = step
            .to_commands()
            .into_iter()
            .filter(|c| matches!(c, ChairCommand::AirbagToggle { .. } | ChairCommand::AirbagStrength { .. }))
            .collect();
        assert_eq!(
            air,
            vec![
                ChairCommand::AirbagToggle { zone: AirbagZone::All, on: false },
                ChairCommand::AirbagToggle { zone: AirbagZone::Shoulder, on: true },
                ChairCommand::AirbagStrength { zone: AirbagZone::Shoulder, level: 5 },
                ChairCommand::AirbagToggle { zone: AirbagZone::Hips, on: true },
                ChairCommand::AirbagStrength { zone: AirbagZone::Hips, level: 2 },
            ]
        );
        assert_eq!(step.airbags.unwrap().summary(), "Shoulder/Arm 5 · Hips 2");
    }
}
