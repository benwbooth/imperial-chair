//! Words for the UI, shared by the web app and the iOS app (acorn) so both
//! name techniques, zones and programs the same way.

use crate::commands::{
    FocusZone, LowerMechTechnique, MassageTechnique, MassageWidth, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};

#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn technique_label(t: MassageTechnique) -> String {
    match t {
        MassageTechnique::Knead => "Knead",
        MassageTechnique::Tap => "Tap",
        MassageTechnique::Knock => "Knock",
        MassageTechnique::Shiatsu => "Shiatsu",
        MassageTechnique::Sync => "Sync (Knead + Tap)",
        MassageTechnique::Shiatsu4D => "4D Shiatsu",
        MassageTechnique::KneadReverse => "Reverse Knead",
        MassageTechnique::KneadRub => "Knead & Rub",
        MassageTechnique::TappingRhythm => "Rhythm Tap",
        MassageTechnique::TappingVariable => "Variable Tap",
        MassageTechnique::Tuina => "Tuina",
        MassageTechnique::BoneRelax => "Bone Relax",
    }
    .into()
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn lower_technique_label(t: Option<LowerMechTechnique>) -> String {
    match t {
        Some(LowerMechTechnique::Knead) => "Knead",
        Some(LowerMechTechnique::Tap) => "Tap",
        Some(LowerMechTechnique::Knock) => "Knock",
        Some(LowerMechTechnique::Sync) => "Sync",
        None => "Off",
    }
    .into()
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn focus_zone_label(z: FocusZone) -> String {
    match z {
        FocusZone::Whole => "Whole Track",
        FocusZone::Partial => "Partial Zone",
        FocusZone::Point => "Point Focus",
    }
    .into()
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn width_label(w: MassageWidth) -> String {
    match w {
        MassageWidth::Narrow => "Narrow",
        MassageWidth::Medium => "Medium",
        MassageWidth::Wide => "Wide",
    }
    .into()
}

/// The chair's built-in program's name ("Morning"), "Auto Program" if unknown.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn auto_program_name(id: u8) -> String {
    ULTRA_IMPERIAL_AUTO_PROGRAMS
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.name)
        .unwrap_or("Auto Program")
        .into()
}

/// "04:05"
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn format_mmss(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// A built-in program, for lists (AutoProgramMeta with owned strings).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct AutoProgram {
    pub id: u8,
    pub name: String,
    pub subtitle: String,
    pub category: String,
    pub target_zones: String,
    pub techniques: String,
    pub intensity: String,
    pub default_mins: u8,
}

/// The chair's built-in programs, in the owner's manual's order.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn auto_programs() -> Vec<AutoProgram> {
    ULTRA_IMPERIAL_AUTO_PROGRAMS
        .iter()
        .map(|p| AutoProgram {
            id: p.id,
            name: p.name.into(),
            subtitle: p.subtitle.into(),
            category: p.category.into(),
            target_zones: p.target_zones.into(),
            techniques: p.techniques.into(),
            intensity: p.intensity.into(),
            default_mins: p.default_mins,
        })
        .collect()
}

/// A routine's total length in seconds.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn routine_total_secs(routine: crate::routine::Routine) -> u32 {
    routine.total_secs()
}

/// One of the server's built-in routines (not deletable).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn routine_is_builtin(id: &str) -> bool {
    crate::routine::is_builtin_routine_id(id)
}

/// The upper mech's technique from the status frame's mode code (None: not a
/// manual technique).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn upper_technique_from_code(code: u8) -> Option<MassageTechnique> {
    crate::capture::decode_upper_mode(code)
}

/// The lower mech's technique from its mode code (None: off / not manual).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn lower_technique_from_code(code: u8) -> Option<LowerMechTechnique> {
    crate::capture::decode_lower_mode(code)
}

/// A focus zone from its status code (1 whole, 2 partial, 3 point).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn focus_zone_from_code(code: u8) -> Option<FocusZone> {
    match code {
        1 => Some(FocusZone::Whole),
        2 => Some(FocusZone::Partial),
        3 => Some(FocusZone::Point),
        _ => None,
    }
}

/// The roller width from its status code (1 narrow, 2 medium, 3 wide).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn width_from_code(code: u8) -> Option<MassageWidth> {
    match code {
        1 => Some(MassageWidth::Narrow),
        2 => Some(MassageWidth::Medium),
        3 => Some(MassageWidth::Wide),
        _ => None,
    }
}

/// Every upper technique, in the web app's order.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn upper_techniques() -> Vec<MassageTechnique> {
    use MassageTechnique::*;
    vec![Knead, Tap, Knock, Shiatsu, Sync, Shiatsu4D, KneadReverse, KneadRub, TappingRhythm, TappingVariable, Tuina, BoneRelax]
}

/// Every lower technique, in the web app's order.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn lower_techniques() -> Vec<LowerMechTechnique> {
    use LowerMechTechnique::*;
    vec![Knead, Tap, Knock, Sync]
}

/// The session length the chair is set to, in minutes.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn session_minutes(status: crate::status::ChairStatus) -> u8 {
    status.timer_minutes()
}

/// Any anti-pinch sensor triggered (the chair stops moving).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn pinch_triggered(pinch: crate::status::PinchSensors) -> bool {
    pinch.any_triggered()
}

/// Any airbag zone inflating right now.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn airbags_inflating(air: crate::status::LiveAirbags) -> bool {
    air.any()
}
