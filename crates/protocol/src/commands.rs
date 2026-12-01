//! Verified runtime `0x2001` command table extracted from Rongtai `Standard.json`.
//! Every variant corresponds to a standard user-facing remote/app control action.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum AirbagZone {
    All,
    Shoulder,
    Arm,
    Back,
    Hips,
    CalfLeg,
    Foot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum HeatZone {
    All,
    Back,
    Calf,
    Foot,
    Core,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum MechSelector {
    Both,
    Upper,
    Lower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum FocusZone {
    Whole,
    Partial,
    Point,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum MassageWidth {
    Narrow,
    Medium,
    Wide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum MassageTechnique {
    Knead,
    Tap,
    Knock,
    Shiatsu,
    Sync,
    Shiatsu4D,
    KneadReverse,
    KneadRub,
    TappingRhythm,
    TappingVariable,
    Tuina,
    BoneRelax,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum LowerMechTechnique {
    Knead,
    Tap,
    Knock,
    Sync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ActuatorDirection {
    Stop,
    UpOrExtend,
    DownOrRetract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ActuatorAxis {
    Backrest,
    Footrest,
    LegExtension,
    MechPosition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ChairCommand {
    Power { on: bool },
    Pause { paused: bool },
    AutoProgram { program_id: u8 },
    UpperTechnique { technique: MassageTechnique },
    LowerTechnique { technique: LowerMechTechnique },
    FocusZone { mech: MechSelector, zone: FocusZone },
    Width { width: MassageWidth },
    Speed { mech: MechSelector, level: u8 },
    Strength4D { level: u8 },
    AirbagToggle { zone: AirbagZone, on: bool },
    AirbagStrength { zone: AirbagZone, level: u8 },
    Heat { zone: HeatZone, level: u8 },
    FootRollers { speed: u8 },
    CalfRollers { speed: u8 },
    ZeroGravity { position: u8 },
    Actuator { axis: ActuatorAxis, direction: ActuatorDirection },
    SessionTimer { minutes: u8 },
    LedLights { on: bool },
    SleepMode { on: bool },
    VoiceControl { on: bool },
    VoiceSpeech { on: bool },
    ChildLock { on: bool },
    RockingChair { on: bool },
    Volume { level: u8 },
    SkipShoulderAdjust,
}

impl ChairCommand {
    /// Convert to the official 16-bit Rongtai `Standard.json` key code.
    pub fn to_key_code(&self) -> Option<u16> {
        let code = match *self {
            Self::Power { on: true } => 0x0001,
            Self::Power { on: false } => 0x0002,
            Self::Pause { paused: true } => 0x0005,
            Self::Pause { paused: false } => 0x0006,

            Self::AutoProgram { program_id } => match program_id {
                1..=29 => 0x1000 | (program_id as u16),
                199 => 0x10C7, // Demo
                _ => return None,
            },

            Self::UpperTechnique { technique } => match technique {
                MassageTechnique::Knead => 0x2041,
                MassageTechnique::KneadReverse => 0x2042,
                MassageTechnique::Tap => 0x2043,
                MassageTechnique::Knock => 0x2044,
                MassageTechnique::Sync => 0x2045,
                MassageTechnique::KneadRub => 0x2047,
                MassageTechnique::Shiatsu => 0x204A,
                MassageTechnique::BoneRelax => 0x204B,
                MassageTechnique::TappingRhythm => 0x204D,
                MassageTechnique::Tuina => 0x204E,
                MassageTechnique::TappingVariable => 0x2059,
                MassageTechnique::Shiatsu4D => 0x205A,
            },

            Self::LowerTechnique { technique } => match technique {
                LowerMechTechnique::Knead => 0x2081,
                LowerMechTechnique::Tap => 0x2083,
                LowerMechTechnique::Knock => 0x2084,
                LowerMechTechnique::Sync => 0x2085,
            },

            Self::FocusZone { mech, zone } => match (mech, zone) {
                (MechSelector::Both, FocusZone::Whole) => 0x2100,
                (MechSelector::Both, FocusZone::Partial) => 0x2101,
                (MechSelector::Both, FocusZone::Point) => 0x2102,
                (MechSelector::Upper, FocusZone::Whole) => 0x2110,
                (MechSelector::Upper, FocusZone::Partial) => 0x2111,
                (MechSelector::Upper, FocusZone::Point) => 0x2112,
                (MechSelector::Lower, FocusZone::Whole) => 0x2120,
                (MechSelector::Lower, FocusZone::Partial) => 0x2121,
                (MechSelector::Lower, FocusZone::Point) => 0x2122,
            },

            Self::Width { width } => match width {
                MassageWidth::Wide => 0x2130,
                MassageWidth::Medium => 0x2131,
                MassageWidth::Narrow => 0x2132,
            },

            Self::Speed { mech, level } => {
                let lvl = level.clamp(1, 6) - 1;
                match mech {
                    MechSelector::Both => 0x2160 + (lvl as u16),
                    MechSelector::Upper => 0x2170 + (lvl as u16),
                    MechSelector::Lower => 0x2180 + (lvl as u16),
                }
            }

            Self::Strength4D { level } => 0x2200 + (level.min(5) as u16),

            Self::AirbagToggle { zone, on } => {
                if !on {
                    0x250F
                } else {
                    match zone {
                        AirbagZone::All => 0x2500,
                        AirbagZone::Shoulder => 0x2501,
                        AirbagZone::Arm => 0x2502,
                        AirbagZone::Back => 0x2503,
                        AirbagZone::Hips => 0x2504,
                        AirbagZone::CalfLeg => 0x2505,
                        AirbagZone::Foot => 0x2506,
                    }
                }
            }

            Self::AirbagStrength { zone, level } => {
                if level == 0 {
                    match zone {
                        AirbagZone::All => 0x251D,
                        AirbagZone::Foot => 0x257D,
                        _ => 0x250F,
                    }
                } else {
                    let lvl = level.clamp(1, 5) - 1;
                    match zone {
                        AirbagZone::All => 0x2510 + (lvl as u16),
                        AirbagZone::Shoulder => 0x2520 + (lvl as u16),
                        AirbagZone::Arm => 0x2530 + (lvl as u16),
                        AirbagZone::Back => 0x2540 + (lvl as u16),
                        AirbagZone::Hips => 0x2550 + (lvl as u16),
                        AirbagZone::CalfLeg => 0x2560 + (lvl as u16),
                        AirbagZone::Foot => 0x2570 + (lvl as u16),
                    }
                }
            }

            Self::Heat { zone, level } => {
                let lvl = level.min(3) as u16;
                match zone {
                    HeatZone::All => 0x2300 + lvl,
                    HeatZone::Back => 0x2310 + lvl,
                    HeatZone::Calf => 0x2320 + lvl,
                    HeatZone::Foot => 0x2330 + lvl,
                    HeatZone::Core => 0x2340 + lvl,
                }
            }

            Self::FootRollers { speed } => 0x2400 + (speed.min(3) as u16),
            Self::CalfRollers { speed } => 0x2420 + (speed.min(3) as u16),
            Self::ZeroGravity { position } => 0x2440 + (position.min(2) as u16),

            Self::Actuator { axis, direction } => match (axis, direction) {
                (ActuatorAxis::Backrest, ActuatorDirection::UpOrExtend) => 0x2E10,
                (ActuatorAxis::Backrest, ActuatorDirection::DownOrRetract) => 0x2E11,
                (ActuatorAxis::Backrest, ActuatorDirection::Stop) => 0x2E12,
                (ActuatorAxis::Footrest, ActuatorDirection::UpOrExtend) => 0x2E20,
                (ActuatorAxis::Footrest, ActuatorDirection::DownOrRetract) => 0x2E21,
                (ActuatorAxis::Footrest, ActuatorDirection::Stop) => 0x2E22,
                (ActuatorAxis::LegExtension, ActuatorDirection::UpOrExtend) => 0x2E30,
                (ActuatorAxis::LegExtension, ActuatorDirection::DownOrRetract) => 0x2E31,
                (ActuatorAxis::LegExtension, ActuatorDirection::Stop) => 0x2E32,
                // 0x21F0 raises status byte 8, i.e. moves the mech toward the low back
                // (position probe, 2026-11-30: small values are the neck end).
                (ActuatorAxis::MechPosition, ActuatorDirection::UpOrExtend) => 0x21F1,
                (ActuatorAxis::MechPosition, ActuatorDirection::DownOrRetract) => 0x21F0,
                (ActuatorAxis::MechPosition, ActuatorDirection::Stop) => 0x21F2,
            },

            Self::SessionTimer { minutes } => match minutes {
                10 => 0x3660,
                15 => 0x3668,
                20 => 0x3661,
                25 => 0x3669,
                30 => 0x3662,
                _ => 0x3661,
            },

            Self::LedLights { on: true } => 0x3620,
            Self::LedLights { on: false } => 0x3621,
            Self::SleepMode { on: true } => 0x3701,
            Self::SleepMode { on: false } => 0x3702,
            Self::VoiceControl { on: true } => 0x3710,
            Self::VoiceControl { on: false } => 0x3711,
            Self::VoiceSpeech { on: true } => 0x3720,
            Self::VoiceSpeech { on: false } => 0x3721,
            Self::ChildLock { on: true } => 0x364D,
            Self::ChildLock { on: false } => 0x364E,
            Self::RockingChair { on: true } => 0x2451,
            Self::RockingChair { on: false } => 0x2450,
            Self::Volume { level } => 0x3B00 + (level.min(9) as u16),
            Self::SkipShoulderAdjust => 0x21FE,
        };
        Some(code)
    }

    pub fn label(&self) -> String {
        format!("{self:?}")
    }
}

/// Official Ultra Imperial 12 Auto Programs from Owner's Manual (pp. 12–13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoProgramMeta {
    pub id: u8,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub category: &'static str,
    pub target_zones: &'static str,
    pub techniques: &'static str,
    pub intensity: &'static str,
    pub default_mins: u8,
    pub ble_code: u16,
}

pub const ULTRA_IMPERIAL_AUTO_PROGRAMS: &[AutoProgramMeta] = &[
    AutoProgramMeta {
        id: 1,
        name: "Morning",
        subtitle: "Thai-inspired grab, hold & stretch to energize stiff muscles",
        category: "Energize",
        target_zones: "Full Body · Spine, Shoulders & Hips",
        techniques: "Thai Stretch, Kneading & Airbag Hold",
        intensity: "Moderate–Firm",
        default_mins: 30,
        ble_code: 0x2010,
    },
    AutoProgramMeta {
        id: 2,
        name: "Breathe",
        subtitle: "Rhythmic relaxation to clear the mind and improve circulation",
        category: "Relax",
        target_zones: "Upper Back, Chest & Full Body",
        techniques: "Rhythmic Kneading, Gentle Airbags & Decompression",
        intensity: "Gentle–Moderate",
        default_mins: 30,
        ble_code: 0x2011,
    },
    AutoProgramMeta {
        id: 3,
        name: "Neck & Shoulder",
        subtitle: "Targeted kneading & pressing for upper back and neck tension",
        category: "Targeted",
        target_zones: "Cervical Neck, Upper Traps & Shoulder Blades",
        techniques: "Deep Kneading, Shiatsu Pressing & Shoulder Airbags",
        intensity: "Firm–Deep",
        default_mins: 30,
        ble_code: 0x2012,
    },
    AutoProgramMeta {
        id: 4,
        name: "Extension",
        subtitle: "Full-body airbag compression stretch with dual-mech activation",
        category: "Stretch",
        target_zones: "Full Spine, Shoulders, Hips & Legs",
        techniques: "Anchored Airbag Traction, Recline Stretch & Dual-Mech Push",
        intensity: "Firm",
        default_mins: 30,
        ble_code: 0x2013,
    },
    AutoProgramMeta {
        id: 5,
        name: "Mid-day",
        subtitle: "Revitalizing full-body kneading for a midday reset",
        category: "Energize",
        target_zones: "Full Back, Shoulders & Legs",
        techniques: "Brisk Kneading, Tapping & Circulation Airbags",
        intensity: "Moderate",
        default_mins: 30,
        ble_code: 0x2014,
    },
    AutoProgramMeta {
        id: 6,
        name: "Vigor",
        subtitle: "Deep, penetrating intensity for post-activity recovery",
        category: "Deep",
        target_zones: "Full Spine, Upper Back, Lumbar & Glutes",
        techniques: "Deep 4D Shiatsu, Heavy Knead+Tap & Strong Airbags",
        intensity: "Intense / Deep Tissue",
        default_mins: 30,
        ble_code: 0x2015,
    },
    AutoProgramMeta {
        id: 7,
        name: "Back & Spine",
        subtitle: "Lumbar & spinal focus to loosen rigid back muscles",
        category: "Targeted",
        target_zones: "Thoracic Spine, Lower Back & Lumbar",
        techniques: "Paraspinal Shiatsu, Deep Kneading & Spinal Decompression",
        intensity: "Firm–Deep",
        default_mins: 30,
        ble_code: 0x2016,
    },
    AutoProgramMeta {
        id: 8,
        name: "Post Workout",
        subtitle: "Varying intensities to boost circulation and reduce recovery time",
        category: "Deep",
        target_zones: "Full Body · Back, Glutes, Calves & Feet",
        techniques: "Alternating Deep Knead, Percussion & Calf/Foot Reflexology",
        intensity: "Firm–Intense",
        default_mins: 30,
        ble_code: 0x2017,
    },
    AutoProgramMeta {
        id: 9,
        name: "Night",
        subtitle: "Mild progression of movements to prepare for restful sleep",
        category: "Relax",
        target_zones: "Full Back, Shoulders & Calves",
        techniques: "Slow Gentle Kneading, Swaying & Soft Compression",
        intensity: "Gentle",
        default_mins: 30,
        ble_code: 0x2018,
    },
    AutoProgramMeta {
        id: 10,
        name: "Rest & Restore",
        subtitle: "Lowest-intensity gentle kneading on back, waist, and hips",
        category: "Relax",
        target_zones: "Back, Waist & Hips",
        techniques: "Light Continuous Kneading & Soft Airbags",
        intensity: "Very Gentle",
        default_mins: 30,
        ble_code: 0x2019,
    },
    AutoProgramMeta {
        id: 11,
        name: "Waist & Glutes",
        subtitle: "Hip mobility & lower-back relief via targeted airbag & roller work",
        category: "Targeted",
        target_zones: "Lower Back, Waist, Hips & Glutes",
        techniques: "Lower-Mech Glute Knead/Sync & Hip Airbag Compression",
        intensity: "Firm–Deep",
        default_mins: 30,
        ble_code: 0x201A,
    },
    AutoProgramMeta {
        id: 199,
        name: "Demo",
        subtitle: "8-minute quick tour of techniques and chair movements",
        category: "Demo",
        target_zones: "Full Body Showcase",
        techniques: "Sampling of Knead, Tap, Shiatsu, Stretch & Zero-G",
        intensity: "Moderate",
        default_mins: 8,
        ble_code: 0x201B,
    },
];
