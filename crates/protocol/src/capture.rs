//! Full 128-byte BLE telemetry capture & automatic transformation into editable Custom Routines.
//! Also tracks which unmapped bytes in the chair's `0x2001` status frame change during built-in
//! Auto Programs so you can inspect whether onboard firmware uses internal behaviors beyond BLE manual controls.

use crate::commands::{
    FocusZone, LowerMechTechnique, MassageTechnique, MassageWidth, ULTRA_IMPERIAL_AUTO_PROGRAMS,
};
use crate::position::TrackRange;
use crate::recline::ReclinePose;
use crate::routine::{AirbagLevels, Routine, RoutineStep, StepMode};
use crate::status::{ChairStatus, MechMotionTracker};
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CaptureSummary {
    pub id: String,
    pub program_id: u8,
    pub program_name: String,
    pub started_at_ms: u64,
    pub duration_secs: u32,
    pub sample_count: u32,
    pub stage_count: u32,
    pub exposed_manual_telemetry: bool,
    pub min_walk_pct: u8,
    pub max_walk_pct: u8,
    pub unmapped_bytes_changed: u32,
    pub unmapped_offsets: Vec<u32>,
    pub generated_routine_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CaptureRunState {
    pub active: bool,
    /// "idle", "passive", or "batch"
    pub mode: String,
    /// When true, passively records any built-in Auto Program whenever it runs on the chair.
    pub auto_passive: bool,
    pub current_program_id: Option<u8>,
    pub current_program_name: Option<String>,
    pub queue_program_ids: Vec<u8>,
    pub queue_index: u32,
    pub queue_total: u32,
    pub adjusting: bool,
    pub cooling_down: bool,
    pub cooldown_remaining_secs: u32,
    pub cooldown_total_secs: u32,
    pub elapsed_secs: u32,
    pub target_secs: u32,
    pub frames_recorded: u32,
    pub phases_detected: u32,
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
            stage_count: routine.steps.len() as u32,
            exposed_manual_telemetry: self.exposed_manual_telemetry,
            min_walk_pct: self.min_walk_pct,
            max_walk_pct: self.max_walk_pct,
            unmapped_bytes_changed: self.unmapped_byte_changes.len() as u32,
            unmapped_offsets: self
                .unmapped_byte_changes
                .iter()
                .take(12)
                .map(|d| d.offset as u32)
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

/// Measured lower-mech activity (built-in programs never report the lower technique).
pub const LOWER_IDLE: u8 = 0;
/// Its kneading motor is turning (knead or sync).
pub const LOWER_KNEADING: u8 = 1;
/// It is travelling its track with the kneading motor still (tap, knock or repositioning).
pub const LOWER_TRAVELLING: u8 = 2;
/// A built-in has it percussing on one spot (the chair's own state flags, byte 72).
pub const LOWER_PERCUSSING: u8 = 3;

/// How fast the lower kneading motor turns at speed levels 1–5, in angle units per second
/// (calibration probe, 2026-12-01). Levels 3 and 4 are close together.
const LOWER_KNEAD_RATES: [f32; 5] = [21.3, 25.7, 29.9, 31.6, 34.2];
/// Frames this far apart at most are used for the turning rate; the older recordings, a
/// frame every 0.6 s or more with uneven timing, are too coarse for it.
const LOWER_RATE_MAX_GAP_MS: u64 = 400;
/// The rate is only trusted over at least this much kneading.
const LOWER_RATE_MIN_MS: u64 = 3_000;

/// What the upper mech's motors did under one technique label (time in ms).
#[derive(Debug, Clone, Copy, Default)]
struct UpperMotors {
    knead_ms: u64,
    perc_ms: u64,
    forward_ms: u64,
    reverse_ms: u64,
}

/// How a stage's lower technique was arrived at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LowerSource {
    /// The chair named it (manual sessions).
    Reported,
    /// Its kneading motor was turning.
    Kneading,
    /// The chair's state flags showed percussion on one spot. Tap versus knock is not known.
    InPlace,
    /// It travelled with the kneading motor parked: probably tap or knock, not proven.
    TravelGuess,
    Idle,
}

/// The settings that define a stage. Live values that change every frame (kneading-motor
/// angle, knead-arm width while kneading, 4D depth) are deliberately left out: including them
/// used to split every kneading stretch into sub-second spans that then merged into the
/// wrong neighbour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseSignature {
    pub upper_mode: u8,
    /// Lower technique as reported by the chair (manual sessions only).
    pub lower_mode: u8,
    /// [`LOWER_IDLE`], [`LOWER_KNEADING`], [`LOWER_TRAVELLING`] or [`LOWER_PERCUSSING`].
    pub lower_activity: u8,
    pub focus_zone: u8,
    pub speed: u8,
    pub zero_gravity: u8,
    pub heat_back: u8,
    pub heat_foot: u8,
    pub air_all: u8,
    pub foot_rollers: u8,
    pub calf_rollers: u8,
    /// The recline pose the chair last rested in (backrest, legrest), in steps of 10 units, so
    /// a new pose starts a new stage and the travel to it belongs to the stage before.
    pub recline: (u8, u8),
}

impl PhaseSignature {
    pub fn from_status(st: &ChairStatus) -> Self {
        // The percussion state comes from the chair's flags and is exact; the motion flags
        // linger for their hold time after a motor stops, so it is checked first.
        let lower_activity = if st.mechs.lower_percussing {
            LOWER_PERCUSSING
        } else if st.mechs.lower_kneading {
            LOWER_KNEADING
        } else if st.mechs.lower_travelling {
            LOWER_TRAVELLING
        } else {
            LOWER_IDLE
        };
        Self {
            upper_mode: st.upper_manual_mode,
            lower_mode: st.lower_manual_mode,
            lower_activity,
            focus_zone: st.upper_focus_zone,
            // The kneading speed; a technique that only taps has none, so its percussion
            // speed stands in.
            speed: if st.upper_speed > 0 { st.upper_speed } else { st.upper_perc_speed },
            zero_gravity: st.zero_gravity.min(2),
            heat_back: st.heat_back.max(st.heat_all).min(3),
            heat_foot: st.heat_foot.min(3),
            air_all: effective_air_level(st),
            foot_rollers: st.foot_roller_speed.min(3),
            calf_rollers: st.calf_roller_speed.min(3),
            recline: (pose_step(st.mechs.backrest_rest), pose_step(st.mechs.legrest_rest)),
        }
    }
}

fn pose_step(raw: u8) -> u8 {
    ((raw as u16 + 5) / 10) as u8
}

/// A stretch shorter than this is folded into the stage before it. Long enough for the chair to
/// take a stage's commands and steer to it; short enough that a lower-mech sweep of the track
/// (10–30 s) stays a stage of its own. There is no limit on the number of stages.
const MIN_STAGE_MS: u64 = 8_000;

/// How long a motor counts as still turning after its last observed change. Full-rate
/// captures sample every ~180 ms; older captures saved a frame at most every ~5 s.
const DENSE_HOLD_MS: u64 = 2_500;
const SPARSE_HOLD_MS: u64 = 6_500;

struct Sample {
    t_ms: u64,
    st: ChairStatus,
}

fn track_motion(samples: &mut [Sample], hold_ms: u64) {
    let mut tracker = MechMotionTracker::new(hold_ms);
    for s in samples {
        tracker.update(s.t_ms, &mut s.st);
    }
}

/// Deduplicated frames as samples, re-decoded from their stored payload so fields added since
/// the recording (live airbags, mech positions, the corrected 4D level) are filled in.
fn frame_samples(frames: &[CapturedFrame]) -> Vec<Sample> {
    let mut out: Vec<Sample> = frames
        .iter()
        .map(|f| {
            let bytes: Vec<u8> = f
                .raw_hex
                .split_whitespace()
                .filter_map(|h| u8::from_str_radix(h, 16).ok())
                .collect();
            let st = ChairStatus::decode_standard_payload(&bytes).unwrap_or_else(|| f.status.clone());
            Sample { t_ms: f.t_ms, st }
        })
        .collect();
    track_motion(&mut out, SPARSE_HOLD_MS);
    out
}

/// Every raw frame when the capture kept them, otherwise its deduplicated frames.
fn capture_samples(rec: &CaptureRecord) -> Vec<Sample> {
    if rec.raw_frames.is_empty() {
        return frame_samples(&rec.frames);
    }
    let mut out: Vec<Sample> = rec
        .raw_frames
        .iter()
        .filter_map(|f| {
            ChairStatus::decode_standard_payload(&f.bytes()).map(|st| Sample { t_ms: f.t_ms(), st })
        })
        .collect();
    track_motion(&mut out, DENSE_HOLD_MS);
    out
}

/// Counts distinct debounced phases currently observed in a list of frames.
pub fn count_detected_phases(frames: &[CapturedFrame]) -> usize {
    build_raw_phases(&frame_samples(frames)).len()
}

struct RawPhase {
    sig: PhaseSignature,
    duration_ms: u64,
    /// Time (ms) each mech spent at each track position (raw status bytes 8 and 9). The lower
    /// one only counts while that mech is working.
    upper_hist: Vec<u32>,
    lower_hist: Vec<u32>,
    /// Time the lower kneading motor was turning, and time the lower mech travelled without it.
    lower_knead_ms: u64,
    lower_travel_ms: u64,
    /// Time a built-in had the lower mech percussing on one spot.
    lower_percuss_ms: u64,
    /// Time the chair rested at each backrest / legrest position (raw status bytes 10, 11).
    back_hist: Vec<u32>,
    legs_hist: Vec<u32>,
    /// Time under each upper technique code. A passage that alternates two techniques every
    /// few seconds is folded into one stage, which should carry the one that ran longest.
    upper_ms: [u64; 32],
    /// How far (angle units) the lower kneading motor turned over how long, counted only
    /// between frames close enough together to trust; gives its speed in a built-in.
    lower_turn_units: u64,
    lower_turn_ms: u64,
    /// Time at each reported lower speed (manual sessions, where the field is live).
    lower_speed_ms: [u64; 8],
    /// Per upper technique code, what the upper mech's motors were doing under that label:
    /// time with the kneading motor on, with percussion on, turning forward, turning in reverse.
    upper_motors: [UpperMotors; 32],
    /// Highest 4D level seen. Built-ins vary it; the 4D key sets the ceiling, so the peak is
    /// what reproduces the stage.
    depth_max: u8,
    /// Time at each knead-arm width (codes 1–3) while the upper kneading motor was still;
    /// while it turns the width just cycles.
    width_ms: [u64; 4],
    /// Samples in this phase where each airbag zone was inflating, and total samples.
    air_on: [u32; 5],
    air_n: u32,
    /// Configured pressure per zone (shoulder, back, hips, calf/leg, foot) at phase start.
    air_levels: [u8; 5],
}

impl RawPhase {
    fn absorb(&mut self, other: &RawPhase) {
        self.duration_ms += other.duration_ms;
        for (a, b) in self.upper_hist.iter_mut().zip(&other.upper_hist) {
            *a += b;
        }
        for (a, b) in self.lower_hist.iter_mut().zip(&other.lower_hist) {
            *a += b;
        }
        self.lower_knead_ms += other.lower_knead_ms;
        self.lower_travel_ms += other.lower_travel_ms;
        self.lower_percuss_ms += other.lower_percuss_ms;
        for (a, b) in self.upper_ms.iter_mut().zip(&other.upper_ms) {
            *a += b;
        }
        self.lower_turn_units += other.lower_turn_units;
        self.lower_turn_ms += other.lower_turn_ms;
        for (a, b) in self.lower_speed_ms.iter_mut().zip(&other.lower_speed_ms) {
            *a += b;
        }
        for (a, b) in self.upper_motors.iter_mut().zip(&other.upper_motors) {
            a.knead_ms += b.knead_ms;
            a.perc_ms += b.perc_ms;
            a.forward_ms += b.forward_ms;
            a.reverse_ms += b.reverse_ms;
        }
        // A brief span folded into this stage must not move its pose: only spans resting in
        // the same pose add to it.
        if other.sig.recline == self.sig.recline {
            for (a, b) in self.back_hist.iter_mut().zip(&other.back_hist) {
                *a += b;
            }
            for (a, b) in self.legs_hist.iter_mut().zip(&other.legs_hist) {
                *a += b;
            }
        }
        self.depth_max = self.depth_max.max(other.depth_max);
        for w in 0..4 {
            self.width_ms[w] += other.width_ms[w];
        }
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

    /// The lower technique for this phase, and where it comes from. The chair's own report
    /// wins (manual sessions). Otherwise it is measured: a turning kneading motor is Knead;
    /// the built-in percussion state is Tap on one spot (the chair does not say tap or
    /// knock; the owner described what he felt there as tapping); travel with the kneading
    /// motor parked is reported as Tap but flagged as a guess.
    fn lower_technique(&self) -> (Option<LowerMechTechnique>, LowerSource) {
        if let Some(t) = decode_lower_mode(self.sig.lower_mode) {
            return (Some(t), LowerSource::Reported);
        }
        let d = self.duration_ms.max(1);
        if self.lower_percuss_ms * 4 >= d && self.lower_percuss_ms >= self.lower_knead_ms {
            (Some(LowerMechTechnique::Tap), LowerSource::InPlace)
        } else if self.lower_knead_ms * 4 >= d {
            (Some(LowerMechTechnique::Knead), LowerSource::Kneading)
        } else if self.lower_travel_ms * 4 >= d {
            (Some(LowerMechTechnique::Tap), LowerSource::TravelGuess)
        } else {
            (None, LowerSource::Idle)
        }
    }

    /// Where the upper mech worked: the positions holding the middle 84% of the stage's time,
    /// so the transit from the previous stage does not stretch the range.
    fn upper_range(&self) -> Option<TrackRange> {
        hist_range(&self.upper_hist)
    }

    fn lower_range(&self) -> Option<TrackRange> {
        hist_range(&self.lower_hist)
    }

    /// The manual technique that comes closest to what the upper mech did in this stage.
    ///
    /// A manual session's label is the technique. A built-in's label names a program move,
    /// and the frame says separately whether the kneading motor and the percussion were on
    /// and which way the motor turned, so the label is checked against that:
    /// - "Knead" that turned in reverse is the manual Reverse Knead.
    /// - "Knock" in a built-in kneads as well, which in manual terms is Sync; plain Knock is
    ///   kept only when the kneading motor was off.
    /// - "Sync" without percussion is kneading; without kneading it is Knock.
    fn upper_technique(&self, builtin: bool) -> Option<MassageTechnique> {
        let label = decode_upper_mode(self.sig.upper_mode)?;
        if !builtin {
            return Some(label);
        }
        let code = (self.sig.upper_mode as usize).min(31);
        let total = self.upper_ms[code].max(1);
        let m = self.upper_motors[code];
        let mostly = |ms: u64| ms * 2 >= total;
        let hardly = |ms: u64| ms * 4 < total;
        let reversed = m.reverse_ms > m.forward_ms && m.reverse_ms * 5 >= (m.forward_ms + m.reverse_ms) * 3;
        let kneading = if reversed { MassageTechnique::KneadReverse } else { MassageTechnique::Knead };
        Some(match label {
            MassageTechnique::Knead | MassageTechnique::KneadReverse => kneading,
            MassageTechnique::Knock if mostly(m.knead_ms) => MassageTechnique::Sync,
            MassageTechnique::Sync if hardly(m.perc_ms) => kneading,
            MassageTechnique::Sync if hardly(m.knead_ms) => MassageTechnique::Knock,
            other => other,
        })
    }

    /// The lower mech's speed level in this stage, when it can be told. A manual session
    /// reports it. A built-in does not (the field reads 2 throughout), but the kneading motor's
    /// turning rate gives it, provided the recording has frames close enough together.
    fn lower_speed(&self) -> Option<u8> {
        if decode_lower_mode(self.sig.lower_mode).is_some() {
            let (level, &ms) = self.lower_speed_ms.iter().enumerate().max_by_key(|&(_, &ms)| ms)?;
            return (ms > 0 && (1..=5).contains(&level)).then_some(level as u8);
        }
        if self.lower_turn_ms < LOWER_RATE_MIN_MS {
            return None;
        }
        let rate = self.lower_turn_units as f32 * 1000.0 / self.lower_turn_ms as f32;
        let nearest = LOWER_KNEAD_RATES
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - rate).abs().total_cmp(&(b.1 - rate).abs()))?;
        Some(nearest.0 as u8 + 1)
    }

    /// The pose the chair rested in for most of this stage.
    fn recline(&self) -> Option<ReclinePose> {
        let mode = |hist: &[u32]| {
            let (pos, &ms) = hist.iter().enumerate().max_by_key(|&(_, &v)| v)?;
            (ms > 0).then_some(pos as u8)
        };
        Some(ReclinePose::new(mode(&self.back_hist)?, mode(&self.legs_hist)?))
    }

    fn width(&self) -> MassageWidth {
        let best = (1..=3).max_by_key(|&w| self.width_ms[w]).unwrap_or(2);
        if self.width_ms[best] == 0 {
            MassageWidth::Medium
        } else {
            decode_width(best as u8)
        }
    }
}

/// The span of positions between the 8th and 92nd percentile of time spent. Position 0 is
/// ignored for the upper mech's sake: it never reads 0 in a session, only in synthetic data.
fn hist_range(hist: &[u32]) -> Option<TrackRange> {
    let total: u64 = hist.iter().map(|&v| v as u64).sum();
    if total == 0 {
        return None;
    }
    let at = |q: u64| {
        let need = total * q / 100;
        let mut acc = 0u64;
        for (pos, &v) in hist.iter().enumerate() {
            acc += v as u64;
            if v > 0 && acc >= need.max(1) {
                return pos as u8;
            }
        }
        255
    };
    Some(TrackRange::new(at(8), at(92)))
}

fn build_raw_phases(samples: &[Sample]) -> Vec<RawPhase> {
    if samples.is_empty() {
        return Vec::new();
    }

    // Exclude initial/final auto-adjust & shoulder-scan frames
    // so extracted routine stages start cleanly at massage time 00:00.
    // On RT8801A, running_state is 2 or 3 during active massage (0=standby, 1=resetting).
    let mut spans: Vec<RawPhase> = Vec::new();
    for i in 0..samples.len() {
        let st = &samples[i].st;
        if !st.powered_on || st.paused {
            continue;
        }
        if st.running_state < 2 || st.shoulder_scanning > 0 || st.shoulder_adjust_countdown > 0 {
            continue;
        }
        let sig = PhaseSignature::from_status(st);
        let dt = if i + 1 < samples.len() {
            samples[i + 1]
                .t_ms
                .saturating_sub(samples[i].t_ms)
                .min(15_000)
        } else {
            600
        };
        let mut width_ms = [0u64; 4];
        if !st.mechs.upper_kneading && (1..=3).contains(&st.width_level) {
            width_ms[st.width_level as usize] = dt;
        }
        let air = st.air_live.as_array();
        let weight = dt.min(u32::MAX as u64) as u32;
        let mut upper_hist = vec![0u32; 256];
        if st.walk_percent > 0 {
            upper_hist[st.walk_percent as usize] = weight;
        }
        let percussing = st.mechs.lower_percussing;
        // How far the lower kneading motor turned since the previous frame, when the two are
        // close enough together for that to be a rate.
        let lower_turn = match i.checked_sub(1).map(|j| &samples[j]) {
            Some(prev) if st.mechs.lower_kneading => {
                let gap = samples[i].t_ms.saturating_sub(prev.t_ms);
                let step = crate::status::LiveMechs::knead_step(prev.st.mechs.lower_knead_angle, st.mechs.lower_knead_angle)
                    .unsigned_abs() as u64;
                if (100..=LOWER_RATE_MAX_GAP_MS).contains(&gap) && step <= crate::status::LiveMechs::KNEAD_DIR_MAX_STEP as u64 {
                    (step, gap)
                } else {
                    (0, 0)
                }
            }
            _ => (0, 0),
        };
        let mut lower_hist = vec![0u32; 256];
        if st.mechs.lower_kneading || st.mechs.lower_travelling || percussing {
            lower_hist[st.mechs.lower_track as usize] = weight;
        }
        let span = RawPhase {
            sig,
            duration_ms: dt,
            upper_hist,
            lower_hist,
            lower_knead_ms: if st.mechs.lower_kneading && !percussing { dt } else { 0 },
            lower_travel_ms: if st.mechs.lower_travelling && !st.mechs.lower_kneading && !percussing {
                dt
            } else {
                0
            },
            lower_percuss_ms: if percussing { dt } else { 0 },
            back_hist: {
                let mut h = vec![0u32; 256];
                h[st.mechs.backrest_rest as usize] = weight;
                h
            },
            legs_hist: {
                let mut h = vec![0u32; 256];
                h[st.mechs.legrest_rest as usize] = weight;
                h
            },
            upper_ms: {
                let mut m = [0u64; 32];
                m[(st.upper_manual_mode as usize).min(31)] = dt;
                m
            },
            lower_turn_units: lower_turn.0,
            lower_turn_ms: lower_turn.1,
            lower_speed_ms: {
                let mut m = [0u64; 8];
                if st.lower_manual_mode > 0 {
                    m[(st.lower_speed as usize).min(7)] = dt;
                }
                m
            },
            upper_motors: {
                let mut m = [UpperMotors::default(); 32];
                m[(st.upper_manual_mode as usize).min(31)] = UpperMotors {
                    knead_ms: if st.upper_speed > 0 { dt } else { 0 },
                    perc_ms: if st.upper_perc_speed > 0 { dt } else { 0 },
                    forward_ms: if st.mechs.upper_knead_dir > 0 { dt } else { 0 },
                    reverse_ms: if st.mechs.upper_knead_dir < 0 { dt } else { 0 },
                };
                m
            },
            depth_max: st.strength_4d.min(5),
            width_ms,
            air_on: [air[0] as u32, air[1] as u32, air[2] as u32, air[3] as u32, air[4] as u32],
            air_n: 1,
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

    // Merge brief spans into their neighbour when multiple phases exist.
    let mut merged: Vec<RawPhase> = Vec::new();
    for phase in spans {
        if phase.duration_ms < MIN_STAGE_MS {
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
    // A brief opening span has no earlier neighbour to fold into, so it joins the next one.
    if merged.len() > 1 && merged[0].duration_ms < MIN_STAGE_MS {
        let first = merged.remove(0);
        merged[0].absorb(&first);
    }
    // Each stage takes the upper technique that ran longest in it, not the one it opened
    // with; stages that then match their neighbour join it.
    for p in &mut merged {
        if let Some((code, _)) = p.upper_ms.iter().enumerate().max_by_key(|&(_, &ms)| ms).filter(|&(_, &ms)| ms > 0) {
            p.sig.upper_mode = code as u8;
        }
    }
    let mut joined: Vec<RawPhase> = Vec::new();
    for phase in merged {
        match joined.last_mut() {
            Some(prev) if prev.sig == phase.sig => prev.absorb(&phase),
            _ => joined.push(phase),
        }
    }
    joined
}


fn lower_short_name(t: LowerMechTechnique) -> &'static str {
    match t {
        LowerMechTechnique::Knead => "Knead",
        LowerMechTechnique::Tap => "Tap",
        LowerMechTechnique::Knock => "Knock",
        LowerMechTechnique::Sync => "Sync",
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
    let samples = capture_samples(rec);
    let phases = build_raw_phases(&samples);
    // A built-in's technique label is checked against what the motors did; a manual
    // session's label is the technique.
    let builtin = (1..=199).contains(&rec.program_id);
    // A recording in which the chair never left upright has no recline to replay.
    let reclined = samples.iter().any(|s| s.st.mechs.backrest > 0 || s.st.mechs.legrest > 0);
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

        let ranges;
        // Label 0 is an upper mech that rests: a stage for the lower mech alone, or a pause.
        let upper_off = p.sig.upper_mode == 0;
        let upper = if upper_off { Some(MassageTechnique::Knead) } else { p.upper_technique(builtin) };
        let lower_speed;
        let (mode, title) = if let Some(upper_tech) = upper {
            let (lower_tech, lower_source) = p.lower_technique();
            let lower_name = match (lower_tech, lower_source) {
                (Some(l), LowerSource::TravelGuess) => Some(format!("Lower {}?", lower_short_name(l))),
                (Some(l), LowerSource::InPlace) => Some(format!("Lower {} in place", lower_short_name(l))),
                (Some(l), _) => Some(format!("Lower {}", lower_short_name(l))),
                (None, _) => None,
            };
            let head = match (upper_off, lower_name) {
                (false, Some(l)) => format!("{} + {l}", tech_short_name(upper_tech)),
                (false, None) => tech_short_name(upper_tech).to_string(),
                (true, Some(l)) => l,
                (true, None) => "Rest".to_string(),
            };
            let speed = p.sig.speed.clamp(1, 5);
            lower_speed = lower_tech.and(p.lower_speed());
            let upper_range = p.upper_range().filter(|_| !upper_off);
            let lower_range = lower_tech.and(p.lower_range());
            let mut details = format!("4D {}", p.depth_max.min(5));
            if let Some(r) = upper_range {
                let (a, b) = r.upper_pct();
                details.push_str(&format!(" · Upper {a}–{b}%"));
            }
            if let Some(r) = lower_range {
                let (a, b) = r.lower_pct();
                details.push_str(&format!(" · Lower {a}–{b}%"));
            }
            if let Some(l) = lower_speed.filter(|&l| l != speed || upper_off) {
                details.push_str(&format!(" · Lower speed {l}"));
            }
            if let Some(pose) = p.recline().filter(|_| reclined) {
                let (back, legs) = pose.pct();
                details.push_str(&format!(" · Back {back}% · Legs {legs}%"));
            }
            ranges = (upper_range, lower_range);
            (
                StepMode::Manual {
                    upper_technique: upper_tech,
                    lower_technique: lower_tech,
                    focus_zone: decode_focus_zone(p.sig.focus_zone),
                    width: p.width(),
                    speed,
                    strength_4d: p.depth_max.min(5),
                },
                format!("{head} ({details})"),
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
            upper_range: ranges.0,
            lower_range: ranges.1,
            recline: p.recline().filter(|_| reclined),
            lower_speed,
            upper_off,
        });
    }
    // A recording in which neither mech ever worked has nothing to turn into a routine.
    if steps.iter().all(|s| s.upper_off && matches!(s.mode, StepMode::Manual { lower_technique: None, .. })) {
        steps.clear();
    }

    // Unknown techniques cannot be translated into manual commands. A single native
    // program stage is preferable to repeatedly restarting it for invented phases.
    if !phases.is_empty()
        && phases
            .iter()
            .any(|p| p.sig.upper_mode != 0 && decode_upper_mode(p.sig.upper_mode).is_none())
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
                upper_range: None,
                lower_range: None,
                recline: None,
                lower_speed: None,
                upper_off: false,
            });
        }
    }

    let detail = if rec.raw_frames.is_empty() {
        "an older recording that kept a frame only every few seconds, so short changes are missed"
    } else {
        "a full-rate recording"
    };
    let desc = format!(
        "Editable approximation from {} ({} samples, {detail}). Anything shorter than 8 s is folded into the stage before it; there is no limit on the number of stages. The upper technique is the manual one closest to what the built-in did: its kneading that turned in reverse is 'Rev Knead', and its 'Knock', which kneads as well, is 'Sync'. A built-in 'Sync' kneads in reverse while it knocks, which no manual technique does; it is replayed as Sync, kneading forward. The lower mech is measured, not guessed: 'Lower Knead' means its kneading motor was turning; 'Lower Tap in place' means the built-in held it in its percussion state on one spot (the chair does not say whether that is tap or knock, and real passages come in bursts); 'Lower Tap?' means it travelled its track without kneading, where percussion is likely but not shown. 4D is the highest level the stage reached. Airbag zones are those that inflated during the stage. Upper/Lower percentages are where each mech spent the stage (0% = top of its travel); when the routine runs, each mech is steered to that range. Back/Legs percentages are the recline pose the chair rested in (Back 0% = upright, 100% = flat; Legs 0% = down, 100% = raised); the backrest and legrest are steered there, backrest first.",
        rec.program_name, rec.sample_count,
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
            air_shoulder_level: 5,
            ..Default::default()
        };
        let sig = PhaseSignature::from_status(&st);
        assert_eq!(sig.speed, 1);
        assert_eq!(sig.air_all, 0);
        assert_eq!(sig.lower_activity, LOWER_IDLE);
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
                let plan = crate::position::StageSteering::for_step(s)
                    .map(|p| format!("{:?} / {:?}", p.upper_plan(), p.lower_plan()))
                    .unwrap_or_else(|| "focus zone".into());
                println!("  {:4}s {:62} steer: {}", s.duration_secs, s.title, plan);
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
mod measured_lower_mech_tests {
    use super::*;

    /// A running, post-scan built-in frame (program 3) with the given mech bytes.
    fn payload(upper_mode: u8, upper_track: u8, lower_track: u8, upper_angle: u8, lower_angle: u8) -> Vec<u8> {
        let mut d = vec![0u8; 128];
        d[72] = 0xFF; // no mech flags active, as in a real frame
        d[16] = 3;
        d[18] = upper_mode;
        d[20] = 0x11;
        d[22] = 0x04; // upper speed 2
        d[24] = 0x13;
        d[27] = 0x08;
        d[44] = 3 << 3; // 4D level 3
        d[8] = upper_track;
        d[9] = lower_track;
        d[28] = upper_angle;
        d[29] = lower_angle;
        d
    }

    #[test]
    fn lower_mech_is_measured_from_its_motor_and_track() {
        let mut raw = Vec::new();
        for i in 0..900u64 {
            let t = i * 200;
            let turn = ((i * 4) % 81) as u8;
            let walk = (i % 60) as u8;
            let p = match i {
                // Upper kneads alone: lower parked at 40, its motor still at 38.
                0..=299 => payload(1, 100 + walk, 40, turn, 38),
                // Lower kneads too: its motor turns and it walks.
                300..=599 => payload(1, 100 + walk, walk, turn, turn),
                // Lower travels with its kneading motor parked: tap or knock.
                _ => payload(1, 100 + walk, walk, turn, 0),
            };
            raw.push(RawFrame::new(t, &p));
        }
        let rec = CaptureRecord {
            id: "measured".into(),
            program_id: 3,
            program_name: "Neck & Shoulder".into(),
            started_at_ms: 0,
            duration_secs: 180,
            sample_count: raw.len() as u32,
            exposed_manual_telemetry: true,
            min_walk_pct: 0,
            max_walk_pct: 0,
            unmapped_byte_changes: Vec::new(),
            frames: Vec::new(),
            generated_routine_id: None,
            poll_interval_ms: 150,
            raw_frames: raw,
            segments: Vec::new(),
        };
        let routine = capture_to_routine(&rec);
        let lowers: Vec<Option<LowerMechTechnique>> = routine
            .steps
            .iter()
            .map(|s| match &s.mode {
                StepMode::Manual { lower_technique, .. } => *lower_technique,
                StepMode::Auto { .. } => None,
            })
            .collect();
        assert_eq!(
            lowers,
            vec![None, Some(LowerMechTechnique::Knead), Some(LowerMechTechnique::Tap)],
            "{:?}",
            routine.steps.iter().map(|s| (&s.title, s.duration_secs)).collect::<Vec<_>>()
        );
        assert!(routine.steps[1].title.contains("+ Lower Knead ("));
        assert!(routine.steps[2].title.contains("+ Lower Tap? ("), "{}", routine.steps[2].title);
        assert_eq!(routine.total_secs(), 180);
        for step in &routine.steps {
            assert!((55..=65).contains(&step.duration_secs), "{}", step.duration_secs);
            assert!(matches!(step.mode, StepMode::Manual { strength_4d: 3, speed: 2, .. }));
        }
    }

    fn record(raw: Vec<RawFrame>, secs: u32) -> CaptureRecord {
        CaptureRecord {
            id: "flags".into(),
            program_id: 3,
            program_name: "Neck & Shoulder".into(),
            started_at_ms: 0,
            duration_secs: secs,
            sample_count: raw.len() as u32,
            exposed_manual_telemetry: true,
            min_walk_pct: 0,
            max_walk_pct: 0,
            unmapped_byte_changes: Vec::new(),
            frames: Vec::new(),
            generated_routine_id: None,
            poll_interval_ms: 150,
            raw_frames: raw,
            segments: Vec::new(),
        }
    }

    /// One 60 s stretch per entry: (label, kneading speed, percussion speed, angle step per frame).
    fn upper_stretches(program_id: u8, stretches: &[(u8, u8, u8, i32)]) -> Routine {
        let mut raw = Vec::new();
        let mut angle = 40i32;
        for (n, &(label, knead, perc, step)) in stretches.iter().enumerate() {
            for i in 0..300u64 {
                angle = (angle + step).rem_euclid(81);
                let mut p = payload(label, 120, 40, angle as u8, 38);
                p[16] = program_id;
                p[22] = knead << 1;
                p[23] = perc << 2;
                raw.push(RawFrame::new((n as u64 * 300 + i) * 200, &p));
            }
        }
        let mut rec = record(raw, stretches.len() as u32 * 60);
        rec.program_id = program_id;
        capture_to_routine(&rec)
    }

    fn upper_techniques(routine: &Routine) -> Vec<(MassageTechnique, u8)> {
        routine
            .steps
            .iter()
            .filter_map(|s| match &s.mode {
                StepMode::Manual { upper_technique, speed, .. } => Some((*upper_technique, *speed)),
                StepMode::Auto { .. } => None,
            })
            .collect()
    }

    #[test]
    fn a_builtins_upper_label_is_checked_against_what_its_motors_did() {
        let routine = upper_stretches(
            3,
            &[
                (1, 2, 0, 4),  // "knead", turning forward
                (1, 3, 0, -4), // "knead", turning in reverse
                (4, 4, 2, 4),  // "knock" that kneads as well
                (4, 0, 3, 0),  // knock alone
                (5, 2, 0, -4), // "sync" with the percussion off, in reverse
                (5, 4, 2, -4), // "sync": reversed kneading plus percussion
                (3, 0, 5, 0),  // tap: percussion only, at speed 5
            ],
        );
        assert_eq!(
            upper_techniques(&routine),
            vec![
                (MassageTechnique::Knead, 2),
                (MassageTechnique::KneadReverse, 3),
                (MassageTechnique::Sync, 4),
                (MassageTechnique::Knock, 3),
                (MassageTechnique::KneadReverse, 2),
                (MassageTechnique::Sync, 4),
                (MassageTechnique::Tap, 5),
            ],
            "{:?}",
            routine.steps.iter().map(|s| &s.title).collect::<Vec<_>>()
        );
        assert!(routine.steps[1].title.starts_with("Rev Knead ("), "{}", routine.steps[1].title);
    }

    #[test]
    fn a_manual_sessions_label_is_taken_as_it_is() {
        // In a manual session both speed fields show the speed setting, so they say nothing
        // about which motor runs: Knock stays Knock.
        let routine = upper_stretches(254, &[(4, 2, 2, 0), (1, 2, 2, 4), (2, 2, 2, -4)]);
        assert_eq!(
            upper_techniques(&routine),
            vec![(MassageTechnique::Knock, 2), (MassageTechnique::Knead, 2), (MassageTechnique::KneadReverse, 2)]
        );
    }

    /// 60 s of lower kneading in place per entry, the angle advancing `step` every `gap_ms`.
    fn lower_kneading(program_id: u8, gap_ms: u64, stretches: &[i32]) -> Routine {
        let mut raw = Vec::new();
        let mut angle = 0i32;
        let mut t = 0u64;
        for (n, &step) in stretches.iter().enumerate() {
            let frames = 60_000 / gap_ms;
            for _ in 0..frames {
                angle = (angle + step).rem_euclid(81);
                // A different upper label per stretch keeps the stretches apart as stages.
                let mut p = payload(if n % 2 == 0 { 1 } else { 10 }, 120, 3, 40, angle as u8);
                p[16] = program_id;
                p[72] = 0xBF; // lower kneading flag
                raw.push(RawFrame::new(t, &p));
                t += gap_ms;
            }
        }
        let mut rec = record(raw, stretches.len() as u32 * 60);
        rec.program_id = program_id;
        capture_to_routine(&rec)
    }

    #[test]
    fn a_builtins_lower_speed_comes_from_how_fast_its_kneading_motor_turns() {
        // 4 units per 200 ms is 20 units/s (level 1 turns at 21.3); 6 per 200 ms is 30 (level 3
        // at 29.9); 7 per 200 ms is 35 (level 5 at 34.2).
        let routine = lower_kneading(3, 200, &[4, 6, 7]);
        let speeds: Vec<Option<u8>> = routine.steps.iter().map(|s| s.lower_speed).collect();
        assert_eq!(speeds, vec![Some(1), Some(3), Some(5)], "{:?}", routine.steps.iter().map(|s| &s.title).collect::<Vec<_>>());
        // The stage speed (upper, 2) differs, so the title says so and both keys are sent.
        assert!(routine.steps[1].title.contains("· Lower speed 3"), "{}", routine.steps[1].title);
        let cmds = routine.steps[1].to_commands();
        use crate::commands::{ChairCommand, MechSelector};
        assert!(cmds.contains(&ChairCommand::Speed { mech: MechSelector::Upper, level: 2 }));
        assert!(cmds.contains(&ChairCommand::Speed { mech: MechSelector::Lower, level: 3 }));

        // The older recordings, a frame every 0.6 s, are too coarse: no speed is claimed.
        let coarse = lower_kneading(3, 600, &[12, 18]);
        assert!(coarse.steps.iter().all(|s| s.lower_speed.is_none()));
        assert!(coarse.steps.iter().all(|s| matches!(s.mode, StepMode::Manual { lower_technique: Some(LowerMechTechnique::Knead), .. })));
    }

    #[test]
    fn a_resting_upper_mech_gives_a_lower_only_stage() {
        // A manual session: lower tap alone at lower speed 4, then nothing at all.
        let mut raw = Vec::new();
        for i in 0..600u64 {
            // The lower mech walks its track while it taps, then stands still.
            let mut p = payload(0, 174, if i < 300 { (i % 60) as u8 } else { 70 }, 0, 0);
            p[16] = 254;
            p[22] = 0; // upper speed 0
            if i < 300 {
                p[19] = 3; // lower tap
                p[20] = 0x10;
                p[23] = 0x02 | (4 << 5); // lower speed 4 (its second field shows the same)
            }
            raw.push(RawFrame::new(i * 200, &p));
        }
        let mut rec = record(raw, 120);
        rec.program_id = 254;
        let routine = capture_to_routine(&rec);
        assert_eq!(routine.steps.len(), 2, "{:?}", routine.steps.iter().map(|s| &s.title).collect::<Vec<_>>());
        let lower_only = &routine.steps[0];
        assert!(lower_only.upper_off);
        assert!(
            lower_only.title.starts_with("Lower Tap ("),
            "{:?}",
            routine.steps.iter().map(|s| (&s.title, s.duration_secs)).collect::<Vec<_>>()
        );
        assert_eq!(lower_only.lower_speed, Some(4));
        assert!(lower_only.upper_range.is_none());
        assert!(!lower_only.to_commands().iter().any(|c| matches!(c, crate::commands::ChairCommand::UpperTechnique { .. })));
        assert!(routine.steps[1].upper_off && routine.steps[1].title.starts_with("Rest ("), "{}", routine.steps[1].title);

        // Nothing but rest is not a routine.
        let mut raw = Vec::new();
        for i in 0..300u64 {
            let mut p = payload(0, 174, 70, 0, 0);
            p[16] = 254;
            p[22] = 0;
            raw.push(RawFrame::new(i * 200, &p));
        }
        let mut rec = record(raw, 60);
        rec.program_id = 254;
        assert!(capture_to_routine(&rec).steps.is_empty());
    }

    #[test]
    fn each_recline_pose_is_a_stage_and_the_travel_belongs_to_the_one_before() {
        // Rest & Restore's pattern: back up / legs raised, then both motors run for a while,
        // then back flat / legs down. The upper mech kneads throughout.
        let mut raw = Vec::new();
        for i in 0..800u64 {
            let t = i * 200;
            let walk = (i % 40) as u8;
            let turn = ((i * 4) % 81) as u8;
            let mut p = payload(1, 120 + walk, 40, turn, 38);
            let (back, legs, moving) = match i {
                0..=299 => (70u8, 200u8, false),
                300..=399 => {
                    // 20 s of travel: 70 -> 200 and 200 -> 5.
                    let f = (i - 300) as f32 / 100.0;
                    ((70.0 + 130.0 * f) as u8, (200.0 - 195.0 * f) as u8, true)
                }
                _ => (200, 5, false),
            };
            p[10] = back;
            p[11] = legs;
            if moving {
                p[48] = (1 << 2) | (2 << 4); // backrest reclining, legrest lowering
            }
            raw.push(RawFrame::new(t, &p));
        }
        let routine = capture_to_routine(&record(raw, 160));
        let got: Vec<(u32, Option<ReclinePose>)> = routine.steps.iter().map(|s| (s.duration_secs, s.recline)).collect();
        assert_eq!(
            got,
            vec![(80, Some(ReclinePose::new(70, 200))), (80, Some(ReclinePose::new(200, 5)))],
            "{:?}",
            routine.steps.iter().map(|s| &s.title).collect::<Vec<_>>()
        );
        assert!(routine.steps[0].title.ends_with("· Back 35% · Legs 100%)"), "{}", routine.steps[0].title);
        assert!(routine.steps[1].title.ends_with("· Back 100% · Legs 3%)"), "{}", routine.steps[1].title);
        // A stage with a pose leaves the zero-gravity preset alone; the preset key would
        // drive the chair to its own posture.
        assert!(!routine.steps[0]
            .to_commands()
            .iter()
            .any(|c| matches!(c, crate::commands::ChairCommand::ZeroGravity { .. })));
    }

    #[test]
    fn builtin_percussion_state_becomes_a_lower_tap_stage_on_its_spot() {
        // Neck & Shoulder's opening as recorded: the upper mech knocks while the lower one
        // sits at position 2, angle 38, with all three of its flags active; then the flags
        // clear and it stays put, idle.
        let mut raw = Vec::new();
        for i in 0..800u64 {
            let t = i * 200;
            let walk = (i % 40) as u8;
            let turn = ((i * 4) % 81) as u8;
            // Opening passage as recorded: knead 13 s, then knock 10 s / knead 4 s repeating.
            let upper = match i {
                0..=64 => 1,
                65..=399 => if (i - 65) % 70 < 50 { 4 } else { 1 },
                _ => 10,
            };
            let mut p = payload(upper, 120 + walk, 2, turn, 38);
            if upper == 4 {
                p[23] |= 2 << 2; // percussion speed 2 while it knocks, as recorded
            }
            if i < 400 {
                p[72] = 0x1F;
            } else if i % 7 == 0 {
                p[72] = 0x1F; // the one-frame refresh dip must not count
            }
            raw.push(RawFrame::new(t, &p));
        }
        let routine = capture_to_routine(&record(raw, 160));
        let got: Vec<(&str, u32, Option<LowerMechTechnique>, Option<TrackRange>)> = routine
            .steps
            .iter()
            .map(|s| match &s.mode {
                StepMode::Manual { lower_technique, .. } => {
                    (s.title.as_str(), s.duration_secs, *lower_technique, s.lower_range)
                }
                StepMode::Auto { .. } => (s.title.as_str(), s.duration_secs, None, None),
            })
            .collect();
        assert_eq!(got.len(), 3, "{got:?}");
        // The 13 s of kneading that open the passage stand alone; the knock bursts with their
        // 4 s breaks are one stage, named for the technique that ran longest. The built-in's
        // "knock" kneads as well, which in manual terms is Sync.
        assert!(got[0].0.starts_with("Knead + Lower Tap in place ("), "{}", got[0].0);
        assert!(got[1].0.starts_with("Sync + Lower Tap in place ("), "{}", got[1].0);
        for stage in &got[..2] {
            assert_eq!(stage.2, Some(LowerMechTechnique::Tap));
            assert_eq!(stage.3, Some(TrackRange::new(2, 2)), "held on the spot it was recorded at");
        }
        assert_eq!(got[0].1 + got[1].1 + got[2].1, 160);
        assert!((78..=82).contains(&(got[0].1 + got[1].1)), "{} + {}", got[0].1, got[1].1);
        assert!(got[2].0.starts_with("Shiatsu ("), "{}", got[2].0);
        assert_eq!((got[2].2, got[2].3), (None, None), "idle afterwards, dips ignored");
    }
}
