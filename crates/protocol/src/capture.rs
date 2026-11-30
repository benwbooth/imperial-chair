//! Full 128-byte BLE telemetry capture & automatic transformation into editable Custom Routines.
//! Also tracks which unmapped bytes in the chair's `0x2001` status frame change during built-in
//! Auto Programs so you can inspect whether onboard firmware uses internal behaviors beyond BLE manual controls.

use crate::commands::{
    FocusZone, LowerMechTechnique, MassageTechnique, MassageWidth, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use crate::routine::{AirbagLevels, Routine, RoutineStep, StepMode};
use crate::status::{ChairStatus, LiveAirbags};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Known mapped byte indices in the 128-byte `0x2001` status payload (`ChairStatus::decode_standard_payload`).
const MAPPED_OFFSETS: &[usize] = &[
    2, 3, 4, 5, 6, 8, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 27, 28, 32, 33, 34, 35, 37,
    40, 41, 42, 44, 100, 101, 108, 109, 114, 115, 116, 117, 118, 119,
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedFrame {
    /// Milliseconds elapsed since capture started.
    pub t_ms: u64,
    pub status: ChairStatus,
    /// Raw 128-byte `0x2001` payload hex for deep offline inspection.
    pub raw_hex: String,
}

/// One raw `0x2001` status payload exactly as received: `[t_ms, "hex"]` (no spaces).
/// Every received frame is kept so fast-cycling airbag / lower-mech bytes are never lost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawFrame(pub u64, pub String);

impl RawFrame {
    pub fn new(t_ms: u64, payload: &[u8]) -> Self {
        Self(t_ms, payload.iter().map(|b| format!("{b:02x}")).collect())
    }

    pub fn t_ms(&self) -> u64 {
        self.0
    }

    pub fn bytes(&self) -> Vec<u8> {
        (0..self.1.len() / 2)
            .filter_map(|i| u8::from_str_radix(self.1.get(i * 2..i * 2 + 2)?, 16).ok())
            .collect()
    }
}

/// A labeled stretch of a capture (e.g. a telemetry-map probe step "Airbag: Shoulder").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureSegment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnmappedByteDelta {
    pub offset: usize,
    pub values: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureRecord {
    pub id: String,
    pub program_id: u8,
    pub program_name: String,
    pub started_at_ms: u64,
    pub duration_secs: u32,
    pub sample_count: u32,
    pub exposed_manual_telemetry: bool,
    pub min_walk_pct: u8,
    pub max_walk_pct: u8,
    pub unmapped_byte_changes: Vec<UnmappedByteDelta>,
    pub frames: Vec<CapturedFrame>,
    pub generated_routine_id: Option<String>,
    /// Status poll period used while recording (0 = older capture, ~600 ms).
    #[serde(default)]
    pub poll_interval_ms: u32,
    /// Every received status payload (older captures only kept deduplicated `frames`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raw_frames: Vec<RawFrame>,
    /// Labeled stretches (telemetry-map probe steps).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segments: Vec<CaptureSegment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureSummary {
    pub id: String,
    pub program_id: u8,
    pub program_name: String,
    pub started_at_ms: u64,
    pub duration_secs: u32,
    pub sample_count: u32,
    pub stage_count: usize,
    pub exposed_manual_telemetry: bool,
    pub min_walk_pct: u8,
    pub max_walk_pct: u8,
    pub unmapped_bytes_changed: usize,
    pub unmapped_offsets: Vec<usize>,
    pub generated_routine_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureRunState {
    pub active: bool,
    /// "idle", "passive", or "batch"
    pub mode: String,
    /// When true, passively records any built-in Auto Program whenever it runs on the chair.
    pub auto_passive: bool,
    pub current_program_id: Option<u8>,
    pub current_program_name: Option<String>,
    pub queue_program_ids: Vec<u8>,
    pub queue_index: usize,
    pub queue_total: usize,
    pub adjusting: bool,
    pub cooling_down: bool,
    pub cooldown_remaining_secs: u32,
    pub cooldown_total_secs: u32,
    pub elapsed_secs: u32,
    pub target_secs: u32,
    pub frames_recorded: u32,
    pub phases_detected: usize,
}

impl CaptureRecord {
    pub fn to_summary(&self) -> CaptureSummary {
        let routine = capture_to_routine(self);
        CaptureSummary {
            id: self.id.clone(),
            program_id: self.program_id,
            program_name: self.program_name.clone(),
            started_at_ms: self.started_at_ms,
            duration_secs: self.duration_secs,
            sample_count: self.sample_count,
            stage_count: routine.steps.len(),
            exposed_manual_telemetry: self.exposed_manual_telemetry,
            min_walk_pct: self.min_walk_pct,
            max_walk_pct: self.max_walk_pct,
            unmapped_bytes_changed: self.unmapped_byte_changes.len(),
            unmapped_offsets: self
                .unmapped_byte_changes
                .iter()
                .take(12)
                .map(|d| d.offset)
                .collect(),
            generated_routine_id: self.generated_routine_id.clone(),
        }
    }
}

pub fn auto_program_display_name(program_id: u8) -> String {
    ULTRA_IMPERIAL_AUTO_PROGRAMS
        .iter()
        .find(|p| p.id == program_id)
        .map(|p| p.name.to_string())
        .unwrap_or_else(|| {
            if program_id == 0 {
                "Manual / Live Session".into()
            } else {
                format!("Auto Program #{program_id}")
            }
        })
}

/// Computes which unmapped byte offsets in the 128-byte payload changed across captured payloads.
pub fn compute_unmapped_byte_deltas(payloads: &[Vec<u8>]) -> Vec<UnmappedByteDelta> {
    if payloads.len() < 2 {
        return Vec::new();
    }
    let max_len = payloads.iter().map(|p| p.len()).min().unwrap_or(0).min(128);
    let mut out = Vec::new();
    for offset in 0..max_len {
        if MAPPED_OFFSETS.contains(&offset) {
            continue;
        }
        let first = payloads[0][offset];
        let mut distinct = vec![first];
        for p in &payloads[1..] {
            let v = p[offset];
            if !distinct.contains(&v) {
                if distinct.len() < 16 {
                    distinct.push(v);
                }
            }
        }
        if distinct.len() > 1 {
            out.push(UnmappedByteDelta {
                offset,
                values: distinct,
            });
        }
    }
    out
}

pub fn decode_upper_mode(code: u8) -> Option<MassageTechnique> {
    // Vendor StandardBleOrderConsumer reads byte 18 as the skill value.
    // Values match the skill portion of our Standard.json 0x2040+N commands,
    // not the ordinal position in the Rust enum. See docs/telemetry-analysis.md.
    match code {
        1 => Some(MassageTechnique::Knead),
        2 => Some(MassageTechnique::KneadReverse),
        3 => Some(MassageTechnique::Tap),
        4 => Some(MassageTechnique::Knock),
        5 => Some(MassageTechnique::Sync),
        7 => Some(MassageTechnique::KneadRub),
        10 => Some(MassageTechnique::Shiatsu),
        11 => Some(MassageTechnique::BoneRelax),
        13 => Some(MassageTechnique::TappingRhythm),
        14 => Some(MassageTechnique::Tuina),
        25 => Some(MassageTechnique::TappingVariable),
        26 => Some(MassageTechnique::Shiatsu4D),
        _ => None,
    }
}

/// True when `cmd` would re-select what the chair is already doing. Technique keys toggle on
/// the RT8801A: sending the running technique again switches it off (seen for upper and lower
/// in the lower-mech probe), so a sequencer must skip these.
pub fn command_already_active(status: &ChairStatus, cmd: &crate::commands::ChairCommand) -> bool {
    use crate::commands::ChairCommand;
    if !status.powered_on {
        return false;
    }
    match cmd {
        ChairCommand::UpperTechnique { technique } => {
            decode_upper_mode(status.upper_manual_mode) == Some(*technique)
        }
        ChairCommand::LowerTechnique { technique } => {
            decode_lower_mode(status.lower_manual_mode) == Some(*technique)
        }
        ChairCommand::AutoProgram { program_id } => {
            status.auto_program_id == *program_id && status.running_state >= 2 && !status.paused
        }
        _ => false,
    }
}

pub fn decode_lower_mode(code: u8) -> Option<LowerMechTechnique> {
    match code {
        1 => Some(LowerMechTechnique::Knead),
        3 => Some(LowerMechTechnique::Tap),
        4 => Some(LowerMechTechnique::Knock),
        5 => Some(LowerMechTechnique::Sync),
        _ => None,
    }
}

fn decode_focus_zone(code: u8) -> FocusZone {
    match code {
        2 => FocusZone::Partial,
        3 => FocusZone::Point,
        _ => FocusZone::Whole,
    }
}

fn decode_width(code: u8) -> MassageWidth {
    match code {
        1 => MassageWidth::Narrow,
        3 => MassageWidth::Wide,
        _ => MassageWidth::Medium,
    }
}

fn effective_air_level(st: &ChairStatus) -> u8 {
    // Per-zone pressure cannot be reproduced with one global strength command.
    st.air_all_level.min(5)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseSignature {
    pub upper_mode: u8,
    pub lower_mode: u8,
    pub focus_zone: u8,
    pub width: u8,
    pub speed: u8,
    pub strength_4d: u8,
    pub zero_gravity: u8,
    pub heat_back: u8,
    pub heat_foot: u8,
    pub air_all: u8,
    pub foot_rollers: u8,
    pub calf_rollers: u8,
}

impl PhaseSignature {
    pub fn from_status(st: &ChairStatus) -> Self {
        Self {
            upper_mode: st.upper_manual_mode,
            lower_mode: st.lower_manual_mode,
            focus_zone: st.upper_focus_zone,
            width: st.width_level,
            speed: st.upper_speed,
            strength_4d: st.strength_4d,
            zero_gravity: st.zero_gravity.min(2),
            heat_back: st.heat_back.max(st.heat_all).min(3),
            heat_foot: st.heat_foot.min(3),
            air_all: effective_air_level(st),
            foot_rollers: st.foot_roller_speed.min(3),
            calf_rollers: st.calf_roller_speed.min(3),
        }
    }
}

/// Counts distinct debounced phases currently observed in a list of frames.
pub fn count_detected_phases(frames: &[CapturedFrame]) -> usize {
    build_raw_phases(frames, &[]).len()
}

struct RawPhase {
    sig: PhaseSignature,
    duration_ms: u64,
    min_walk: u8,
    max_walk: u8,
    /// Live-airbag samples in this phase where each zone was inflating, and total samples.
    air_on: [u32; 5],
    air_n: u32,
    /// Configured pressure per zone (shoulder, back, hips, calf/leg, foot) at phase start.
    air_levels: [u8; 5],
}

impl RawPhase {
    fn absorb(&mut self, other: &RawPhase) {
        self.duration_ms += other.duration_ms;
        self.min_walk = self.min_walk.min(other.min_walk);
        self.max_walk = self.max_walk.max(other.max_walk);
        for z in 0..5 {
            self.air_on[z] += other.air_on[z];
        }
        self.air_n += other.air_n;
    }

    /// Zones that inflated in at least 10% of this phase's samples, at their configured level.
    fn airbags(&self) -> Option<AirbagLevels> {
        if self.air_n == 0 {
            return None;
        }
        let lvl = |z: usize| {
            if self.air_on[z] * 10 >= self.air_n {
                if self.air_levels[z] == 0 { 3 } else { self.air_levels[z].min(5) }
            } else {
                0
            }
        };
        Some(AirbagLevels {
            shoulder: lvl(0),
            back: lvl(1),
            hips: lvl(2),
            calf_leg: lvl(3),
            foot: lvl(4),
        })
    }
}

/// Time-ordered live-airbag samples: every raw frame when the capture kept them, otherwise
/// the raw payload stored with each (deduplicated) frame of older captures.
fn airbag_samples(rec: &CaptureRecord) -> Vec<(u64, [bool; 5])> {
    if !rec.raw_frames.is_empty() {
        return rec
            .raw_frames
            .iter()
            .map(|f| (f.t_ms(), LiveAirbags::decode(&f.bytes()).as_array()))
            .collect();
    }
    rec.frames
        .iter()
        .filter_map(|f| {
            let bytes: Vec<u8> = f
                .raw_hex
                .split_whitespace()
                .filter_map(|h| u8::from_str_radix(h, 16).ok())
                .collect();
            (bytes.len() >= 72).then(|| (f.t_ms, LiveAirbags::decode(&bytes).as_array()))
        })
        .collect()
}

fn build_raw_phases(frames: &[CapturedFrame], air: &[(u64, [bool; 5])]) -> Vec<RawPhase> {
    if frames.is_empty() {
        return Vec::new();
    }

    // Exclude initial/final auto-adjust & shoulder-scan frames
    // so extracted routine stages start cleanly at massage time 00:00.
    // On RT8801A, running_state is 2 or 3 during active massage (0=standby, 1=resetting).
    let mut spans: Vec<RawPhase> = Vec::new();
    for i in 0..frames.len() {
        let st = &frames[i].status;
        if !st.powered_on || st.paused {
            continue;
        }
        if st.running_state < 2 || st.shoulder_scanning > 0 || st.shoulder_adjust_countdown > 0 {
            continue;
        }
        let sig = PhaseSignature::from_status(st);
        let dt = if i + 1 < frames.len() {
            frames[i + 1]
                .t_ms
                .saturating_sub(frames[i].t_ms)
                .min(15_000)
        } else {
            600
        };
        // Airbag samples recorded between this frame and the next.
        let t0 = frames[i].t_ms;
        let lo = air.partition_point(|s| s.0 < t0);
        let hi = air.partition_point(|s| s.0 < t0 + dt.max(1));
        let mut air_on = [0u32; 5];
        for s in &air[lo..hi] {
            for z in 0..5 {
                air_on[z] += s.1[z] as u32;
            }
        }
        let span = RawPhase {
            sig,
            duration_ms: dt,
            min_walk: st.walk_percent,
            max_walk: st.walk_percent,
            air_on,
            air_n: (hi - lo) as u32,
            air_levels: [
                st.air_shoulder_level,
                st.air_back_level,
                st.air_hip_level,
                st.air_leg_level,
                st.air_foot_level,
            ],
        };
        if let Some(last) = spans.last_mut() {
            if last.sig == sig {
                last.absorb(&span);
                continue;
            }
        }
        spans.push(span);
    }

    // Merge brief transient spikes (< 12s) into their neighbor when multiple phases exist.
    let mut merged: Vec<RawPhase> = Vec::new();
    for phase in spans {
        if phase.duration_ms < 12_000 {
            if let Some(prev) = merged.last_mut() {
                prev.absorb(&phase);
                continue;
            }
        }
        if let Some(prev) = merged.last_mut() {
            if prev.sig == phase.sig {
                prev.absorb(&phase);
                continue;
            }
        }
        merged.push(phase);
    }

    // Cap at 16 cleanest stages by merging shortest adjacent pairs if noisy.
    while merged.len() > 16 {
        let mut min_idx = 0;
        for i in 1..merged.len() {
            if merged[i].duration_ms < merged[min_idx].duration_ms {
                min_idx = i;
            }
        }
        let removed = merged.remove(min_idx);
        let target = if min_idx > 0 { min_idx - 1 } else { 0 };
        merged[target].absorb(&removed);
    }

    merged
}

fn lower_short_name(t: LowerMechTechnique) -> &'static str {
    match t {
        LowerMechTechnique::Knead => "Knead",
        LowerMechTechnique::Tap => "Tap",
        LowerMechTechnique::Knock => "Knock",
        LowerMechTechnique::Sync => "Sync",
    }
}

/// Built-in programs never report their lower-mech technique (byte 19 stays 0), and no live
/// telemetry separates the lower mech from the upper (lower-mech probe, 2026-11-30). This fills
/// it in from the owner's manual program descriptions (pp. 12–13):
/// - Neck & Shoulder targets neck, shoulders and upper back only → lower mech off.
/// - Night ("mild") and Rest & Restore ("light kneading on the back, waist and hips") → Knead.
/// - Everything else uses both mechs "in choreographed rhythm" (Syner-D, p. 14) → the lower
///   mech mirrors the stage's upper technique family.
pub fn infer_lower_from_manual(program_id: u8, upper: MassageTechnique) -> Option<LowerMechTechnique> {
    match program_id {
        0 | 3 => None,
        9 | 10 => Some(LowerMechTechnique::Knead),
        _ => Some(match upper {
            MassageTechnique::Tap | MassageTechnique::TappingRhythm | MassageTechnique::TappingVariable => {
                LowerMechTechnique::Tap
            }
            MassageTechnique::Knock => LowerMechTechnique::Knock,
            MassageTechnique::Sync => LowerMechTechnique::Sync,
            MassageTechnique::Knead
            | MassageTechnique::KneadReverse
            | MassageTechnique::KneadRub
            | MassageTechnique::Shiatsu
            | MassageTechnique::Shiatsu4D
            | MassageTechnique::Tuina
            | MassageTechnique::BoneRelax => LowerMechTechnique::Knead,
        }),
    }
}

fn tech_short_name(t: MassageTechnique) -> &'static str {
    match t {
        MassageTechnique::Knead => "Knead",
        MassageTechnique::Tap => "Tap",
        MassageTechnique::Knock => "Knock",
        MassageTechnique::Shiatsu => "Shiatsu",
        MassageTechnique::Sync => "Sync",
        MassageTechnique::Shiatsu4D => "4D Shiatsu",
        MassageTechnique::KneadReverse => "Rev Knead",
        MassageTechnique::KneadRub => "Knead & Rub",
        MassageTechnique::TappingRhythm => "Rhythm Tap",
        MassageTechnique::TappingVariable => "Var Tap",
        MassageTechnique::Tuina => "Tuina",
        MassageTechnique::BoneRelax => "Bone Relax",
    }
}

/// Transforms a captured telemetry log into an editable Custom Routine.
pub fn capture_to_routine(rec: &CaptureRecord) -> Routine {
    let air = airbag_samples(rec);
    let phases = build_raw_phases(&rec.frames, &air);
    // Each recording gets its own copy; never replace another recording or a built-in.
    let routine_id = format!("captured-{}", rec.id);

    let mut steps = Vec::new();
    let mut elapsed_ms = 0;
    let mut elapsed_secs = 0;
    for p in &phases {
        // Round cumulative timestamps once, avoiding per-frame or per-minute inflation.
        elapsed_ms += p.duration_ms;
        let rounded_secs = (elapsed_ms + 500) / 1000;
        let duration_secs = rounded_secs.saturating_sub(elapsed_secs) as u32;
        elapsed_secs = rounded_secs;
        if duration_secs == 0 {
            continue;
        }
        let walk_suffix = if p.max_walk <= 100 && p.min_walk <= 100 && p.max_walk > 0 {
            format!(" · Track {}–{}%", p.min_walk, p.max_walk)
        } else {
            String::new()
        };

        let (mode, title) = if let Some(upper_tech) = decode_upper_mode(p.sig.upper_mode) {
            let reported_lower = decode_lower_mode(p.sig.lower_mode);
            let inferred_lower = if reported_lower.is_none() {
                infer_lower_from_manual(rec.program_id, upper_tech)
            } else {
                None
            };
            let lower_tech = reported_lower.or(inferred_lower);
            let lower_suffix = match (reported_lower, inferred_lower) {
                (Some(l), _) => format!(" + Lower {}", lower_short_name(l)),
                (None, Some(l)) => format!(" + Lower {} (inferred)", lower_short_name(l)),
                _ => String::new(),
            };
            let zone = decode_focus_zone(p.sig.focus_zone);
            let width = decode_width(p.sig.width);
            let speed = p.sig.speed.clamp(1, 5);
            let strength_4d = p.sig.strength_4d.min(5);
            (
                StepMode::Manual {
                    upper_technique: upper_tech,
                    lower_technique: lower_tech,
                    focus_zone: zone,
                    width,
                    speed,
                    strength_4d,
                },
                format!(
                    "{}{lower_suffix} (4D {}{walk_suffix})",
                    tech_short_name(upper_tech),
                    strength_4d
                ),
            )
        } else {
            continue;
        };

        steps.push(RoutineStep {
            title,
            duration_secs,
            mode,
            zero_gravity: p.sig.zero_gravity,
            heat_back: p.sig.heat_back,
            heat_foot: p.sig.heat_foot,
            air_all: p.sig.air_all,
            foot_rollers: p.sig.foot_rollers,
            calf_rollers: p.sig.calf_rollers,
            airbags: p.airbags(),
        });
    }

    // Unknown techniques cannot be translated into manual commands. A single native
    // program stage is preferable to repeatedly restarting it for invented phases.
    if !phases.is_empty()
        && phases
            .iter()
            .any(|p| decode_upper_mode(p.sig.upper_mode).is_none())
    {
        steps.clear();
        if rec.program_id > 0 {
            steps.push(RoutineStep {
                title: format!("{} — native program (unmapped telemetry)", rec.program_name),
                duration_secs: elapsed_secs.max(1) as u32,
                mode: StepMode::Auto {
                    program_id: rec.program_id,
                },
                zero_gravity: phases[0].sig.zero_gravity,
                heat_back: phases[0].sig.heat_back,
                heat_foot: phases[0].sig.heat_foot,
                air_all: phases[0].sig.air_all,
                foot_rollers: phases[0].sig.foot_rollers,
                calf_rollers: phases[0].sig.calf_rollers,
                airbags: None,
            });
        }
    }

    let desc = format!(
        "Editable approximation from {} ({} samples, {} unmapped bytes changed{}). Stages are debounced and limited to 16. Airbag zones are those that inflated during each stage (the chair cycles them itself). Built-ins don't report the lower mech, so stages marked '(inferred)' take it from the owner's manual descriptions; track movement, separate lower speed and 3D depth are not reproduced; lower technique 0 leaves the lower mechanism unchanged.",
        rec.program_name,
        rec.sample_count,
        rec.unmapped_byte_changes.len(),
        if rec.exposed_manual_telemetry {
            ", manual techniques exposed"
        } else {
            ", firmware-internal techniques"
        }
    );

    Routine {
        id: routine_id,
        name: format!("Telemetry: {}", rec.program_name),
        description: desc,
        power_off_at_end: false,
        steps,
    }
}

/// Helper to summarize distinct unmapped byte values from an accumulated map.
pub fn finalize_unmapped_map(map: BTreeMap<usize, Vec<u8>>) -> Vec<UnmappedByteDelta> {
    map.into_iter()
        .filter(|(_, vals)| vals.len() > 1)
        .map(|(offset, values)| UnmappedByteDelta { offset, values })
        .collect()
}

pub fn record_unmapped_bytes(map: &mut BTreeMap<usize, Vec<u8>>, payload: &[u8]) {
    let limit = payload.len().min(128);
    for (offset, &byte) in payload.iter().take(limit).enumerate() {
        if MAPPED_OFFSETS.contains(&offset) {
            continue;
        }
        let entry = map.entry(offset).or_default();
        if !entry.contains(&byte) && entry.len() < 16 {
            entry.push(byte);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_frame_round_trips_and_old_captures_still_load() {
        let payload: Vec<u8> = (0..128u8).collect();
        let f = RawFrame::new(1234, &payload);
        assert_eq!(f.t_ms(), 1234);
        assert_eq!(f.bytes(), payload);
        let json = serde_json::to_string(&f).unwrap();
        assert!(json.starts_with("[1234,\"000102"));

        let mut old = serde_json::to_value(record(Vec::new())).unwrap();
        let obj = old.as_object_mut().unwrap();
        obj.remove("poll_interval_ms");
        obj.remove("raw_frames");
        obj.remove("segments");
        let rec: CaptureRecord = serde_json::from_value(old).unwrap();
        assert!(rec.raw_frames.is_empty() && rec.segments.is_empty());
        assert_eq!(rec.poll_interval_ms, 0);
    }

    fn record(frames: Vec<CapturedFrame>) -> CaptureRecord {
        CaptureRecord {
            id: "timing".into(),
            program_id: 3,
            program_name: "Neck & Shoulder".into(),
            started_at_ms: 0,
            duration_secs: 60,
            sample_count: frames.len() as u32,
            exposed_manual_telemetry: true,
            min_walk_pct: 0,
            max_walk_pct: 100,
            unmapped_byte_changes: Vec::new(),
            frames,
            generated_routine_id: None,
            poll_interval_ms: 0,
            raw_frames: Vec::new(),
            segments: Vec::new(),
        }
    }

    #[test]
    fn dense_samples_do_not_inflate_time_and_empty_scans_do_not_invent_a_massage() {
        let frames = (0..600)
            .map(|i| CapturedFrame {
                t_ms: i * 100,
                status: mk_status(if i < 233 { 10 } else { 5 }, 0, 0, 50),
                raw_hex: String::new(),
            })
            .collect();
        let mut rec = record(frames);
        let routine = capture_to_routine(&rec);
        assert_eq!(routine.total_secs(), 61); // 59.9s plus the 600ms final sample tail
        assert_eq!(routine.steps[0].duration_secs, 23);
        assert!(matches!(
            routine.steps[0].mode,
            StepMode::Manual {
                upper_technique: MassageTechnique::Shiatsu,
                ..
            }
        ));
        for frame in &mut rec.frames {
            frame.status.shoulder_scanning = 1;
        }
        assert!(capture_to_routine(&rec).steps.is_empty());
    }

    #[test]
    fn unknown_skill_uses_one_native_program_and_recordings_have_distinct_ids() {
        let frames = (0..60)
            .map(|i| CapturedFrame {
                t_ms: i * 1000,
                status: mk_status(if i < 30 { 1 } else { 255 }, 0, 0, 50),
                raw_hex: String::new(),
            })
            .collect();
        let mut rec = record(frames);
        let routine = capture_to_routine(&rec);
        assert_eq!(routine.steps.len(), 1);
        assert_eq!(routine.total_secs(), 60);
        assert!(matches!(
            routine.steps[0].mode,
            StepMode::Auto { program_id: 3 }
        ));
        rec.id = "another-recording".into();
        assert_ne!(routine.id, capture_to_routine(&rec).id);
        rec.program_id = 0;
        assert!(capture_to_routine(&rec).steps.is_empty());
    }

    #[test]
    fn telemetry_skill_codes_round_trip_to_runtime_commands() {
        use crate::commands::ChairCommand;
        for code in [1, 2, 3, 4, 5, 7, 10, 11, 13, 14, 25, 26] {
            let technique = decode_upper_mode(code).unwrap();
            assert_eq!(
                ChairCommand::UpperTechnique { technique }.to_key_code(),
                Some(0x2040 + code as u16)
            );
        }
        for code in [1, 3, 4, 5] {
            let technique = decode_lower_mode(code).unwrap();
            assert_eq!(
                ChairCommand::LowerTechnique { technique }.to_key_code(),
                Some(0x2080 + code as u16)
            );
        }
        assert_eq!(decode_upper_mode(6), None);
        assert_eq!(decode_upper_mode(0), None);
        assert_eq!(decode_lower_mode(2), None);
    }

    #[test]
    fn independent_fields_do_not_raise_upper_pressure_or_global_air() {
        let st = ChairStatus {
            upper_speed: 1,
            lower_speed: 5,
            strength_4d: 0,
            strength_3d: 5,
            air_shoulder_level: 5,
            ..Default::default()
        };
        let sig = PhaseSignature::from_status(&st);
        assert_eq!(sig.speed, 1);
        assert_eq!(sig.strength_4d, 0);
        assert_eq!(sig.air_all, 0);
    }

    fn mk_status(mode: u8, zg: u8, air: u8, walk: u8) -> ChairStatus {
        ChairStatus {
            running_state: 2,
            powered_on: true,
            paused: false,
            auto_program_id: 3,
            upper_manual_mode: mode,
            lower_manual_mode: if mode > 0 { 1 } else { 0 },
            upper_focus_zone: 2,
            width_level: 1,
            upper_speed: 4,
            strength_4d: 5,
            zero_gravity: zg,
            heat_back: 3,
            air_all_level: air,
            walk_percent: walk,
            ..Default::default()
        }
    }

    #[test]
    fn transforms_multi_phase_capture_and_debounces_glitches() {
        let mut frames = Vec::new();
        // Phase 1: 3 minutes of Knead (mode=1)
        for s in 0..180 {
            frames.push(CapturedFrame {
                t_ms: s * 1000,
                status: mk_status(1, 1, 3, 25),
                raw_hex: String::new(),
            });
        }
        // Brief 3-second transient glitch (should merge into phase 1)
        for s in 180..183 {
            frames.push(CapturedFrame {
                t_ms: s * 1000,
                status: mk_status(3, 1, 3, 50),
                raw_hex: String::new(),
            });
        }
        // Phase 2: 4 minutes of 4D Shiatsu (mode=26)
        for s in 183..423 {
            frames.push(CapturedFrame {
                t_ms: s * 1000,
                status: mk_status(26, 2, 5, 70),
                raw_hex: String::new(),
            });
        }

        let rec = CaptureRecord {
            id: "test-cap".into(),
            program_id: 3,
            program_name: "Neck & Shoulder".into(),
            started_at_ms: 0,
            duration_secs: 423,
            sample_count: frames.len() as u32,
            exposed_manual_telemetry: true,
            min_walk_pct: 25,
            max_walk_pct: 70,
            unmapped_byte_changes: vec![UnmappedByteDelta {
                offset: 50,
                values: vec![0, 1, 2],
            }],
            frames,
            generated_routine_id: None,
            poll_interval_ms: 0,
            raw_frames: Vec::new(),
            segments: Vec::new(),
        };

        let routine = capture_to_routine(&rec);
        assert_eq!(routine.id, "captured-test-cap");
        assert_eq!(routine.steps.len(), 2);
        assert_eq!(routine.steps[0].duration_secs, 183);
        assert_eq!(routine.steps[1].duration_secs, 4 * 60);
        assert!(matches!(
            routine.steps[0].mode,
            StepMode::Manual {
                upper_technique: MassageTechnique::Knead,
                ..
            }
        ));
        assert!(matches!(
            routine.steps[1].mode,
            StepMode::Manual {
                upper_technique: MassageTechnique::Shiatsu4D,
                strength_4d: 5,
                ..
            }
        ));
    }

    #[test]
    fn detects_unmapped_byte_changes() {
        let mut a = vec![0u8; 128];
        let mut b = vec![0u8; 128];
        a[2] = 10; // mapped (remain_seconds) -> ignored
        b[2] = 20;
        a[55] = 0x01; // unmapped -> detected!
        b[55] = 0x09;

        let mut map = BTreeMap::new();
        record_unmapped_bytes(&mut map, &a);
        record_unmapped_bytes(&mut map, &b);
        let deltas = finalize_unmapped_map(map);
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].offset, 55);
        assert_eq!(deltas[0].values, vec![0x01, 0x09]);
    }

    #[test]
    fn skips_auto_adjust_and_shoulder_scan_frames_when_extracting_routine() {
        let mut frames = Vec::new();
        // First 120s: chair auto-adjusting / shoulder scanning (running_state=3, scan=1)
        for s in 0..120 {
            let mut st = mk_status(0, 0, 1, 250);
            st.running_state = 3;
            st.shoulder_scanning = 1;
            st.shoulder_adjust_countdown = 10;
            frames.push(CapturedFrame {
                t_ms: s * 1000,
                status: st,
                raw_hex: String::new(),
            });
        }
        // Next 180s: actual massage (RT8801A uses running_state=3 with scan=0, scan_cd=0)
        for s in 120..300 {
            let mut st = mk_status(1, 1, 4, 40);
            st.running_state = 3;
            frames.push(CapturedFrame {
                t_ms: s * 1000,
                status: st,
                raw_hex: String::new(),
            });
        }

        let rec = CaptureRecord {
            id: "test-scan".into(),
            program_id: 1,
            program_name: "Morning".into(),
            started_at_ms: 0,
            duration_secs: 300,
            sample_count: frames.len() as u32,
            exposed_manual_telemetry: true,
            min_walk_pct: 40,
            max_walk_pct: 40,
            unmapped_byte_changes: Vec::new(),
            frames,
            generated_routine_id: None,
            poll_interval_ms: 0,
            raw_frames: Vec::new(),
            segments: Vec::new(),
        };

        let routine = capture_to_routine(&rec);
        assert_eq!(routine.steps.len(), 1);
        assert_eq!(routine.steps[0].duration_secs, 3 * 60);
    }
}

#[cfg(test)]
mod real_capture_tests {
    use super::*;

    /// `IMPERIAL_CAPTURE=/path/auto-3-....json cargo test -p imperial-protocol -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn print_routine_for_real_capture() {
        let Ok(path) = std::env::var("IMPERIAL_CAPTURE") else { return };
        for p in path.split(':') {
            let rec: CaptureRecord = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
            let r = capture_to_routine(&rec);
            println!("== {} ({} steps)", rec.program_name, r.steps.len());
            for s in &r.steps {
                println!("  {:4}s {:40} air: {}", s.duration_secs, s.title,
                    s.airbags.map(|a| a.summary()).unwrap_or_else(|| format!("all {}", s.air_all)));
            }
        }
    }
}

#[cfg(test)]
mod toggle_tests {
    use super::*;
    use crate::commands::ChairCommand;

    #[test]
    fn running_technique_is_not_resent() {
        let mut st = ChairStatus { powered_on: true, running_state: 3, upper_manual_mode: 1, lower_manual_mode: 3, ..Default::default() };
        assert!(command_already_active(&st, &ChairCommand::UpperTechnique { technique: MassageTechnique::Knead }));
        assert!(!command_already_active(&st, &ChairCommand::UpperTechnique { technique: MassageTechnique::Tap }));
        assert!(command_already_active(&st, &ChairCommand::LowerTechnique { technique: LowerMechTechnique::Tap }));
        assert!(!command_already_active(&st, &ChairCommand::LowerTechnique { technique: LowerMechTechnique::Knead }));
        st.powered_on = false;
        assert!(!command_already_active(&st, &ChairCommand::UpperTechnique { technique: MassageTechnique::Knead }));
    }
}

#[cfg(test)]
mod lower_inference_tests {
    use super::*;

    #[test]
    fn lower_mech_follows_manual_descriptions() {
        assert_eq!(infer_lower_from_manual(3, MassageTechnique::Knead), None);
        assert_eq!(infer_lower_from_manual(10, MassageTechnique::Tap), Some(LowerMechTechnique::Knead));
        assert_eq!(infer_lower_from_manual(11, MassageTechnique::Knock), Some(LowerMechTechnique::Knock));
        assert_eq!(infer_lower_from_manual(11, MassageTechnique::BoneRelax), Some(LowerMechTechnique::Knead));
        assert_eq!(infer_lower_from_manual(6, MassageTechnique::TappingVariable), Some(LowerMechTechnique::Tap));
    }
}
