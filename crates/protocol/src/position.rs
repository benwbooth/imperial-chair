//! Position targets for routine stages and the logic that steers each back mech to them.
//!
//! What the chair allows (position probe, 2026-11-30, see `docs/status-frame.md`):
//! - Upper mech on Point or Partial: the position keys move it (byte 8) at 2–8 units/s. They
//!   latch until the stop key and reverse on command. Partial then travels about ±7–10 units
//!   around wherever the mech was.
//! - Lower mech: no key moves it on its own, but switching it Whole → Point as it passes a
//!   target stops it within 1–2 units. Its Partial zone covers most of its track.
//! - The position keys also drag a lower mech that is pinned on Point, so the upper mech has
//!   to be placed before the lower one is pinned, and the two cannot be steered separately
//!   afterwards.
//!
//! Everything here is pure: drivers take positions and return commands, so they can be tested
//! without a chair.

use crate::commands::{ActuatorAxis, ActuatorDirection, ChairCommand, FocusZone, MechSelector};
use crate::routine::{RoutineStep, StepMode};
use crate::status::{ChairStatus, LiveMechs};
use serde::{Deserialize, Serialize};

/// Where a mech should work during a stage, in raw track units: status byte 8 for the upper
/// mech (~65 at the neck end .. 250), byte 9 for the lower (0 at the top .. ~119).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct TrackRange {
    pub min: u8,
    pub max: u8,
}

impl TrackRange {
    pub fn new(a: u8, b: u8) -> Self {
        Self { min: a.min(b), max: a.max(b) }
    }

    pub fn span(&self) -> u8 {
        self.max.saturating_sub(self.min)
    }

    pub fn center(&self) -> u8 {
        self.min + self.span() / 2
    }

    /// Upper-mech range from percentages of its travel (0 = neck end).
    pub fn upper_from_pct(min_pct: u8, max_pct: u8) -> Self {
        let raw = |p: u8| {
            let span = (LiveMechs::UPPER_TRACK_BOTTOM - LiveMechs::UPPER_TRACK_TOP) as u32;
            LiveMechs::UPPER_TRACK_TOP + ((p.min(100) as u32 * span + 50) / 100) as u8
        };
        Self::new(raw(min_pct), raw(max_pct))
    }

    /// Lower-mech range from percentages of its travel (0 = top of its section).
    pub fn lower_from_pct(min_pct: u8, max_pct: u8) -> Self {
        let raw = |p: u8| ((p.min(100) as u32 * LiveMechs::LOWER_TRACK_BOTTOM as u32 + 50) / 100) as u8;
        Self::new(raw(min_pct), raw(max_pct))
    }

    pub fn upper_pct(&self) -> (u8, u8) {
        (LiveMechs::upper_pct(self.min), LiveMechs::upper_pct(self.max))
    }

    pub fn lower_pct(&self) -> (u8, u8) {
        (LiveMechs::lower_pct(self.min), LiveMechs::lower_pct(self.max))
    }
}

/// How the upper mech covers its range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpperPlan {
    /// The chair's own full-track travel.
    Whole,
    /// Hold still at a position.
    Point(u8),
    /// The chair's own Partial travel, started from a position.
    Partial(u8),
    /// Software sweep between two positions, paced with the position keys.
    Sweep { min: u8, max: u8 },
}

/// How the lower mech covers its range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowerPlan {
    Whole,
    /// Stop it at a position by switching Whole → Point as it passes.
    Point(u8),
}

/// A range at least this wide is the chair's own Whole travel.
pub const UPPER_WHOLE_SPAN: u8 = 110;
/// A range this narrow is a held Point.
pub const UPPER_POINT_SPAN: u8 = 6;
pub const LOWER_WHOLE_SPAN: u8 = 50;

pub fn lower_plan(range: TrackRange) -> LowerPlan {
    if range.span() >= LOWER_WHOLE_SPAN {
        LowerPlan::Whole
    } else {
        LowerPlan::Point(range.center())
    }
}

/// `lower_pinned`: the lower mech will be held on Point during this stage. A software sweep
/// would drag it along with every key press, so the upper mech falls back to the chair's own
/// Partial at the centre of its range. Partial travels the body section the mech is in (seen
/// spanning 14 to 50 units), so the coverage is approximate, but the lower mech stays put.
pub fn upper_plan(range: TrackRange, lower_pinned: bool) -> UpperPlan {
    let span = range.span();
    if span >= UPPER_WHOLE_SPAN {
        UpperPlan::Whole
    } else if span <= UPPER_POINT_SPAN {
        UpperPlan::Point(range.center())
    } else if lower_pinned {
        UpperPlan::Partial(range.center())
    } else {
        UpperPlan::Sweep { min: range.min, max: range.max }
    }
}

/// Move the upper mech toward the low back (byte 8 rising).
pub fn mech_down() -> ChairCommand {
    ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::DownOrRetract }
}

/// Move the upper mech toward the neck (byte 8 falling).
pub fn mech_up() -> ChairCommand {
    ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::UpOrExtend }
}

pub fn mech_stop() -> ChairCommand {
    ChairCommand::Actuator { axis: ActuatorAxis::MechPosition, direction: ActuatorDirection::Stop }
}

fn upper_zone(zone: FocusZone) -> ChairCommand {
    ChairCommand::FocusZone { mech: MechSelector::Upper, zone }
}

fn lower_zone(zone: FocusZone) -> ChairCommand {
    ChairCommand::FocusZone { mech: MechSelector::Lower, zone }
}

/// Travel speed of a paced sweep, in track units per second. The chair's own Whole travel
/// measures 1.1–1.7; the position keys alone run 2–8.
pub const SWEEP_UNITS_PER_SEC: f32 = 1.4;
/// A paced sweep starts a key burst once the mech is this far behind where it should be.
const SWEEP_START_GAP: f32 = 2.5;
/// A key held this long without the position changing has hit a limit.
const STALL_MS: u64 = 3_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpperPhase {
    Seeking,
    Sweeping,
    Done,
}

/// Steers the upper mech according to an [`UpperPlan`]. Feed it every status frame.
#[derive(Debug, Clone)]
pub struct UpperDriver {
    plan: UpperPlan,
    phase: UpperPhase,
    /// What the keys are currently doing: +1 moving down (byte 8 rising), -1 up, 0 stopped.
    moving: i8,
    /// Sweep direction and the point in time/space the current pass started from.
    dir: i8,
    anchor_t: u64,
    anchor_pos: f32,
    last_pos: Option<u8>,
    last_change_t: u64,
    handed_over: bool,
}

impl UpperDriver {
    pub fn new(plan: UpperPlan) -> Self {
        Self {
            plan,
            phase: if plan == UpperPlan::Whole { UpperPhase::Done } else { UpperPhase::Seeking },
            moving: 0,
            dir: 1,
            anchor_t: 0,
            anchor_pos: 0.0,
            last_pos: None,
            last_change_t: 0,
            handed_over: false,
        }
    }

    /// For a Partial plan: the command that hands the placed mech over to the chair's own
    /// Partial travel. Returned once, after the seek. The caller decides when, because the
    /// lower mech has to be pinned first (it is caught while the upper mech sits on Point).
    pub fn handover(&mut self) -> Option<ChairCommand> {
        if matches!(self.plan, UpperPlan::Partial(_)) && self.phase == UpperPhase::Done && !self.handed_over {
            self.handed_over = true;
            Some(upper_zone(FocusZone::Partial))
        } else {
            None
        }
    }

    /// Commands to send once, before feeding positions.
    pub fn start_commands(&self) -> Vec<ChairCommand> {
        match self.plan {
            UpperPlan::Whole => vec![upper_zone(FocusZone::Whole)],
            // The position keys only act on Point or Partial.
            _ => vec![upper_zone(FocusZone::Point)],
        }
    }

    /// True once the mech is where the plan wants it (a sweep counts once it is in range).
    /// From then on a Point or Partial plan presses no more keys.
    pub fn settled(&self) -> bool {
        self.phase != UpperPhase::Seeking
    }

    pub fn is_moving(&self) -> bool {
        self.moving != 0
    }

    /// The command that halts whatever the keys are doing; call when the stage ends.
    pub fn halt(&mut self) -> Option<ChairCommand> {
        if self.moving != 0 {
            self.moving = 0;
            Some(mech_stop())
        } else {
            None
        }
    }

    fn drive(&mut self, t_ms: u64, want: i8, out: &mut Vec<ChairCommand>) {
        if want == self.moving {
            return;
        }
        self.moving = want;
        // The stall timer measures time under this key, not the idle time before it.
        self.last_change_t = t_ms;
        out.push(match want {
            1 => mech_down(),
            -1 => mech_up(),
            _ => mech_stop(),
        });
    }

    pub fn update(&mut self, t_ms: u64, pos: u8) -> Vec<ChairCommand> {
        let mut out = Vec::new();
        if self.last_pos != Some(pos) {
            self.last_pos = Some(pos);
            self.last_change_t = t_ms;
        }
        let stalled = self.moving != 0 && t_ms.saturating_sub(self.last_change_t) >= STALL_MS;

        match (self.plan, self.phase) {
            (_, UpperPhase::Done) => {}
            (UpperPlan::Whole, _) => self.phase = UpperPhase::Done,
            (UpperPlan::Point(c), _) | (UpperPlan::Partial(c), _) => {
                let want = if stalled {
                    0
                } else if pos + 1 < c {
                    1
                } else if pos > c + 1 {
                    -1
                } else {
                    0
                };
                self.drive(t_ms, want, &mut out);
                if want == 0 {
                    self.phase = UpperPhase::Done;
                }
            }
            (UpperPlan::Sweep { min, max }, UpperPhase::Seeking) => {
                if stalled || (pos >= min && pos <= max) {
                    self.phase = UpperPhase::Sweeping;
                    // Head for the farther bound first.
                    self.dir = if (max - pos.min(max)) >= (pos.max(min) - min) { 1 } else { -1 };
                    self.anchor_t = t_ms;
                    self.anchor_pos = pos as f32;
                    self.drive(t_ms, 0, &mut out);
                } else {
                    self.drive(t_ms, if pos < min { 1 } else { -1 }, &mut out);
                }
            }
            (UpperPlan::Sweep { min, max }, UpperPhase::Sweeping) => {
                let at_bound = if self.dir > 0 { pos >= max } else { pos <= min };
                if at_bound || stalled {
                    self.dir = -self.dir;
                    self.anchor_t = t_ms;
                    self.anchor_pos = pos as f32;
                    self.drive(t_ms, 0, &mut out);
                } else {
                    let elapsed = t_ms.saturating_sub(self.anchor_t) as f32 / 1000.0;
                    let ideal = (self.anchor_pos + self.dir as f32 * SWEEP_UNITS_PER_SEC * elapsed)
                        .clamp(min as f32, max as f32);
                    let behind = (ideal - pos as f32) * self.dir as f32;
                    if behind >= SWEEP_START_GAP {
                        self.drive(t_ms, self.dir, &mut out);
                    } else if behind <= 0.0 {
                        self.drive(t_ms, 0, &mut out);
                    }
                }
            }
        }
        out
    }
}

/// Stops the lower mech at a target by switching Whole → Point as it passes.
///
/// Point only holds if the mech has been travelling on Whole for a moment: sent 0.2 s after
/// Whole, the chair accepted it but the mech ran on to the top of its track.
#[derive(Debug, Clone)]
pub struct LowerCatcher {
    target: u8,
    prev: Option<u8>,
    armed_at_ms: u64,
    done: bool,
}

/// How long the lower mech must have been on Whole before it can be caught.
pub const LOWER_CATCH_DWELL_MS: u64 = 2_000;

impl LowerCatcher {
    /// `whole_sent_ms`: when Whole was (last) sent to the lower mech.
    pub fn new(target: u8, whole_sent_ms: u64) -> Self {
        Self { target, prev: None, armed_at_ms: whole_sent_ms + LOWER_CATCH_DWELL_MS, done: false }
    }

    /// Put the lower mech on Whole so it travels toward the target.
    pub fn start_commands(&self) -> Vec<ChairCommand> {
        vec![lower_zone(FocusZone::Whole)]
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub fn update(&mut self, t_ms: u64, pos: u8) -> Vec<ChairCommand> {
        if self.done {
            return Vec::new();
        }
        let prev = self.prev.replace(pos);
        if t_ms < self.armed_at_ms {
            return Vec::new();
        }
        let Some(prev) = prev else { return Vec::new() };
        if prev == pos {
            return Vec::new();
        }
        let crossed = prev.min(pos) <= self.target && self.target <= prev.max(pos);
        if crossed || pos.abs_diff(self.target) <= 1 {
            self.done = true;
            return vec![lower_zone(FocusZone::Point)];
        }
        Vec::new()
    }
}

/// Steers both mechs to a stage's position targets. Feed it every status frame and send the
/// commands it returns.
///
/// Order matters because the position keys drag a pinned lower mech: the lower mech is put on
/// Whole first, the upper mech is placed, and only then is the lower mech caught at its target.
#[derive(Debug, Clone)]
pub struct StageSteering {
    upper: Option<UpperDriver>,
    lower: Option<LowerPlan>,
    catcher: Option<LowerCatcher>,
    started: bool,
    lower_done: bool,
    last_lower_whole_ms: u64,
}

/// A stopped lower mech this close to its target is left where it is.
const LOWER_KEEP_TOLERANCE: u8 = 3;
/// How often a lower mech that should be travelling, but is not, gets Whole re-sent.
const LOWER_REASSERT_MS: u64 = 6_000;

impl StageSteering {
    /// `None` when the stage has no position targets (it then runs on its focus zone).
    pub fn for_step(step: &RoutineStep) -> Option<Self> {
        let lower_active = matches!(&step.mode, StepMode::Manual { lower_technique: Some(_), .. });
        if !matches!(step.mode, StepMode::Manual { .. }) {
            return None;
        }
        let lower = step.lower_range.filter(|_| lower_active).map(lower_plan);
        let pinned = matches!(lower, Some(LowerPlan::Point(_)));
        // An upper mech that rests is not steered.
        let upper = step.upper_range.filter(|_| !step.upper_off).map(|r| UpperDriver::new(upper_plan(r, pinned)));
        if upper.is_none() && lower.is_none() {
            return None;
        }
        Some(Self { upper, lower, catcher: None, started: false, lower_done: false, last_lower_whole_ms: 0 })
    }

    pub fn upper_plan(&self) -> Option<UpperPlan> {
        self.upper.as_ref().map(|d| d.plan)
    }

    pub fn lower_plan(&self) -> Option<LowerPlan> {
        self.lower
    }

    /// A position key is latched right now.
    pub fn is_moving(&self) -> bool {
        self.upper.as_ref().map(|d| d.is_moving()).unwrap_or(false)
    }

    /// Release any latched key. Call when the stage ends, pauses or is stopped.
    pub fn halt(&mut self) -> Vec<ChairCommand> {
        self.upper.as_mut().and_then(|d| d.halt()).into_iter().collect()
    }

    pub fn on_status(&mut self, t_ms: u64, status: &ChairStatus, paused: bool) -> Vec<ChairCommand> {
        let massaging = status.powered_on
            && status.running_state >= 2
            && !status.paused
            && status.shoulder_scanning == 0
            && status.shoulder_adjust_countdown == 0;
        if !massaging || paused {
            return self.halt();
        }
        let mut out = Vec::new();
        let upper_pos = status.mechs.upper_track;
        let lower_pos = status.mechs.lower_track;

        if !self.started {
            self.started = true;
            let upper_uses_keys = self.upper.as_ref().map(|d| !d.settled()).unwrap_or(false);
            match self.lower {
                Some(LowerPlan::Point(target))
                    if !upper_uses_keys
                        && status.lower_focus_zone == 3
                        && !status.mechs.lower_travelling
                        && lower_pos.abs_diff(target) <= LOWER_KEEP_TOLERANCE =>
                {
                    // Already pinned where it should be, and nothing will drag it.
                    self.lower_done = true;
                }
                Some(_) => {
                    out.push(lower_zone(FocusZone::Whole));
                    self.last_lower_whole_ms = t_ms;
                }
                None => {}
            }
            if let Some(driver) = &self.upper {
                out.extend(driver.start_commands());
            }
            return out;
        }

        if let Some(driver) = self.upper.as_mut() {
            out.extend(driver.update(t_ms, upper_pos));
        }
        let upper_settled = self.upper.as_ref().map(|d| d.settled()).unwrap_or(true);
        // Hand a placed upper mech over to Partial only once the lower mech is pinned (or was
        // never going to be): the catch is done while the upper mech still sits on Point.
        let lower_needs_catch = matches!(self.lower, Some(LowerPlan::Point(_))) && !self.lower_done;
        if upper_settled && !lower_needs_catch {
            if let Some(driver) = self.upper.as_mut() {
                out.extend(driver.handover());
            }
        }

        match self.lower {
            Some(LowerPlan::Point(target)) if upper_settled && !self.lower_done => {
                match self.catcher.as_mut() {
                    None => {
                        // Re-send Whole: the keys make the lower zone read Point even while it
                        // keeps travelling.
                        let catcher = LowerCatcher::new(target, t_ms);
                        out.extend(catcher.start_commands());
                        self.last_lower_whole_ms = t_ms;
                        self.catcher = Some(catcher);
                    }
                    Some(catcher) => {
                        out.extend(catcher.update(t_ms, lower_pos));
                        if catcher.done() {
                            self.lower_done = true;
                        } else if !status.mechs.lower_travelling
                            && t_ms.saturating_sub(self.last_lower_whole_ms) >= LOWER_REASSERT_MS
                        {
                            out.push(lower_zone(FocusZone::Whole));
                            self.last_lower_whole_ms = t_ms;
                        }
                    }
                }
            }
            Some(LowerPlan::Whole)
                if !status.mechs.lower_travelling
                    && status.lower_focus_zone != 1
                    && t_ms.saturating_sub(self.last_lower_whole_ms) >= LOWER_REASSERT_MS =>
            {
                out.push(lower_zone(FocusZone::Whole));
                self.last_lower_whole_ms = t_ms;
            }
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod steering_tests {
    use super::*;
    use crate::commands::{LowerMechTechnique, MassageTechnique, MassageWidth};

    fn step(upper: Option<TrackRange>, lower: Option<TrackRange>, lower_on: bool) -> RoutineStep {
        RoutineStep {
            title: "t".into(),
            duration_secs: 60,
            mode: StepMode::Manual {
                upper_technique: MassageTechnique::Knead,
                lower_technique: lower_on.then_some(LowerMechTechnique::Knead),
                focus_zone: FocusZone::Whole,
                width: MassageWidth::Medium,
                speed: 2,
                strength_4d: 2,
            },
            zero_gravity: 0,
            heat_back: 0,
            heat_foot: 0,
            air_all: 0,
            foot_rollers: 0,
            calf_rollers: 0,
            airbags: None,
            upper_range: upper,
            lower_range: lower,
            recline: None,
            lower_speed: None,
            upper_off: false,
        }
    }

    fn status(upper: u8, lower: u8, lower_travelling: bool) -> ChairStatus {
        let mut st = ChairStatus { powered_on: true, running_state: 3, ..Default::default() };
        st.mechs.upper_track = upper;
        st.mechs.lower_track = lower;
        st.mechs.lower_travelling = lower_travelling;
        st
    }

    #[test]
    fn stages_without_targets_or_in_auto_mode_are_not_steered() {
        assert!(StageSteering::for_step(&step(None, None, true)).is_none());
        // A lower target means nothing while the lower mech is off.
        assert!(StageSteering::for_step(&step(None, Some(TrackRange::new(10, 20)), false)).is_none());
        let mut auto = step(Some(TrackRange::new(100, 104)), None, false);
        auto.mode = StepMode::Auto { program_id: 3 };
        assert!(StageSteering::for_step(&auto).is_none());
    }

    #[test]
    fn upper_is_placed_before_the_lower_is_pinned() {
        // Upper to a point at 150, lower to a point at 40; both start elsewhere.
        let mut s = StageSteering::for_step(&step(Some(TrackRange::new(148, 152)), Some(TrackRange::new(30, 50)), true)).unwrap();
        assert_eq!(s.upper_plan(), Some(UpperPlan::Point(150)));
        assert_eq!(s.lower_plan(), Some(LowerPlan::Point(40)));

        // First frame: lower onto Whole (so the keys cannot drag it), upper onto Point.
        let first = s.on_status(0, &status(120, 70, false), false);
        assert_eq!(first, vec![lower_zone(FocusZone::Whole), upper_zone(FocusZone::Point)]);

        let mut log = Vec::new();
        let (mut up, mut lo, mut lo_dir, mut moving) = (120.0f32, 70.0f32, -1.0f32, 0i8);
        let mut lower_pinned_at = None;
        let mut upper_arrived_ms = None;
        for i in 1..400u64 {
            let t = i * 150;
            let cmds = s.on_status(t, &status(up.round() as u8, lo.round() as u8, lower_pinned_at.is_none()), false);
            for c in &cmds {
                if *c == mech_down() {
                    moving = 1;
                } else if *c == mech_up() {
                    moving = -1;
                } else if *c == mech_stop() {
                    moving = 0;
                    upper_arrived_ms.get_or_insert(t);
                } else if *c == lower_zone(FocusZone::Point) {
                    lower_pinned_at = Some((t, lo.round() as u8));
                }
            }
            log.extend(cmds);
            up += moving as f32 * 5.0 * 0.15;
            if lower_pinned_at.is_none() {
                lo += lo_dir * 7.0 * 0.15;
                if lo <= 0.0 || lo >= 80.0 {
                    lo_dir = -lo_dir;
                }
            }
        }
        assert!((up.round() as i32 - 150).abs() <= 2, "upper ended at {up}");
        let (pinned_ms, pinned_pos) = lower_pinned_at.expect("lower was pinned");
        assert!(pinned_pos.abs_diff(40) <= 2, "lower pinned at {pinned_pos}");
        assert!(pinned_ms > upper_arrived_ms.unwrap(), "lower pinned only after the upper stopped");
        assert!(!s.is_moving());
        // Nothing more is sent once both are in place.
        assert!(s.on_status(400 * 150, &status(150, pinned_pos, false), false).is_empty());
    }

    #[test]
    fn a_pinned_lower_mech_already_in_place_is_left_alone() {
        let mut s = StageSteering::for_step(&step(None, Some(TrackRange::new(36, 44)), true)).unwrap();
        let mut st = status(127, 41, false);
        st.lower_focus_zone = 3;
        assert!(s.on_status(0, &st, false).is_empty());
        assert!(s.on_status(150, &st, false).is_empty());
    }

    #[test]
    fn keys_are_released_on_pause_and_during_the_body_scan() {
        let mut s = StageSteering::for_step(&step(Some(TrackRange::new(198, 202)), None, false)).unwrap();
        s.on_status(0, &status(120, 0, false), false);
        assert_eq!(s.on_status(150, &status(120, 0, false), false), vec![mech_down()]);
        assert!(s.is_moving());
        assert_eq!(s.on_status(300, &status(125, 0, false), true), vec![mech_stop()]);
        assert!(!s.is_moving());
        // Resumes afterwards.
        assert_eq!(s.on_status(450, &status(125, 0, false), false), vec![mech_down()]);
        let mut scanning = status(130, 0, false);
        scanning.shoulder_scanning = 1;
        assert_eq!(s.on_status(600, &scanning, false), vec![mech_stop()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mech that moves at `speed` units/s while a key is latched, like the real one.
    struct FakeUpper {
        pos: f32,
        moving: i8,
        speed: f32,
        keys: usize,
    }

    impl FakeUpper {
        fn apply(&mut self, cmds: &[ChairCommand]) {
            for c in cmds {
                if *c == mech_down() {
                    self.moving = 1;
                    self.keys += 1;
                } else if *c == mech_up() {
                    self.moving = -1;
                    self.keys += 1;
                } else if *c == mech_stop() {
                    self.moving = 0;
                    self.keys += 1;
                }
            }
        }

        fn step(&mut self, dt_ms: u64) {
            self.pos = (self.pos + self.moving as f32 * self.speed * dt_ms as f32 / 1000.0).clamp(65.0, 250.0);
        }
    }

    fn run(plan: UpperPlan, start: f32, secs: u64) -> (FakeUpper, UpperDriver, Vec<u8>, Vec<ChairCommand>) {
        let mut mech = FakeUpper { pos: start, moving: 0, speed: 5.0, keys: 0 };
        let mut driver = UpperDriver::new(plan);
        let mut trace = Vec::new();
        let mut zones = driver.start_commands();
        let mut t = 0;
        while t < secs * 1000 {
            let cmds = driver.update(t, mech.pos.round() as u8);
            mech.apply(&cmds);
            zones.extend(cmds.into_iter().filter(|c| matches!(c, ChairCommand::FocusZone { .. })));
            mech.step(150);
            trace.push(mech.pos.round() as u8);
            t += 150;
        }
        (mech, driver, trace, zones)
    }

    #[test]
    fn plans_follow_the_range_width() {
        assert_eq!(upper_plan(TrackRange::new(70, 240), false), UpperPlan::Whole);
        assert_eq!(upper_plan(TrackRange::new(148, 152), false), UpperPlan::Point(150));
        assert_eq!(upper_plan(TrackRange::new(140, 160), false), UpperPlan::Sweep { min: 140, max: 160 });
        assert_eq!(upper_plan(TrackRange::new(65, 98), false), UpperPlan::Sweep { min: 65, max: 98 });
        // A pinned lower mech would be dragged by a sweep, so fall back to Partial.
        assert_eq!(upper_plan(TrackRange::new(65, 98), true), UpperPlan::Partial(81));
        assert_eq!(lower_plan(TrackRange::new(0, 80)), LowerPlan::Whole);
        assert_eq!(lower_plan(TrackRange::new(0, 28)), LowerPlan::Point(14));
        assert_eq!(TrackRange::upper_from_pct(0, 100), TrackRange::new(65, 250));
        assert_eq!(TrackRange::lower_from_pct(0, 100), TrackRange::new(0, 119));
    }

    #[test]
    fn point_seeks_then_holds_without_more_keys() {
        let (mech, mut driver, trace, zones) = run(UpperPlan::Point(150), 200.0, 30);
        assert!(driver.settled());
        assert!((*trace.last().unwrap() as i32 - 150).abs() <= 2, "{:?}", trace.last());
        assert_eq!(mech.moving, 0);
        assert_eq!(mech.keys, 2, "one key to move, one to stop");
        assert_eq!(zones, vec![upper_zone(FocusZone::Point)]);
        assert_eq!(driver.halt(), None);
    }

    #[test]
    fn partial_seeks_then_hands_over_only_when_asked() {
        let (mech, mut driver, trace, zones) = run(UpperPlan::Partial(120), 90.0, 30);
        assert!(driver.settled());
        assert!((*trace.last().unwrap() as i32 - 120).abs() <= 2);
        assert_eq!(mech.moving, 0);
        assert_eq!(zones, vec![upper_zone(FocusZone::Point)], "no Partial until the caller says so");
        assert_eq!(driver.handover(), Some(upper_zone(FocusZone::Partial)));
        assert_eq!(driver.handover(), None);
        // Other plans have nothing to hand over.
        assert_eq!(UpperDriver::new(UpperPlan::Point(120)).handover(), None);
    }

    #[test]
    fn idle_time_before_a_key_press_is_not_a_stall() {
        // Seen on the chair: the sweep waited ahead of pace, pressed the key, and the old timer
        // (still counting from the last movement) reversed it a second later.
        let mut d = UpperDriver::new(UpperPlan::Sweep { min: 110, max: 150 });
        let mut cmds = Vec::new();
        // The mech sits at 120: the pace catches up after ~1.8 s and the key goes down.
        for t in (0..=4_500).step_by(150) {
            cmds.extend(d.update(t, 120).into_iter().map(|c| (t, c)));
        }
        assert_eq!(cmds.len(), 1, "{cmds:?}");
        let (pressed_at, key) = cmds[0];
        assert_eq!(key, mech_down());
        assert!((1_500..=2_100).contains(&pressed_at), "{pressed_at}");
        // Only a full stall time under the key releases it.
        let later: Vec<(u64, ChairCommand)> = (4_650..=5_400)
            .step_by(150)
            .flat_map(|t| d.update(t, 120).into_iter().map(move |c| (t, c)))
            .collect();
        assert_eq!(later.len(), 1, "{later:?}");
        assert_eq!(later[0].1, mech_stop());
        assert!(later[0].0 >= pressed_at + 3_000);
    }

    #[test]
    fn sweep_stays_in_range_and_keeps_the_chairs_pace() {
        let (_mech, driver, trace, _) = run(UpperPlan::Sweep { min: 100, max: 140 }, 180.0, 120);
        assert!(driver.settled());
        // After the seek, the mech never leaves the range by more than a burst's overshoot.
        let in_range: Vec<u8> = trace.iter().copied().skip_while(|p| *p > 140).collect();
        assert!(in_range.iter().all(|p| (97..=143).contains(p)), "{:?}", in_range.iter().min_by_key(|p| **p));
        assert!(in_range.iter().any(|p| *p <= 102) && in_range.iter().any(|p| *p >= 138), "covers both ends");
        // Paced: a 40-unit pass at 1.4 units/s takes ~29 s, so two minutes hold about four
        // passes, not the dozen a free-running key would give.
        let mut turns = 0;
        let mut dir = 0i32;
        for w in in_range.windows(2) {
            let d = (w[1] as i32 - w[0] as i32).signum();
            if d != 0 && d != dir {
                if dir != 0 {
                    turns += 1;
                }
                dir = d;
            }
        }
        assert!((2..=6).contains(&turns), "turns {turns}");
    }

    #[test]
    fn a_stalled_key_is_released() {
        let mut driver = UpperDriver::new(UpperPlan::Point(240));
        let mut cmds = driver.update(0, 200);
        assert_eq!(cmds, vec![mech_down()]);
        // The mech never moves: after the stall time the key is released and the driver stops.
        for t in (150..=3_300).step_by(150) {
            cmds = driver.update(t, 200);
            if !cmds.is_empty() {
                break;
            }
        }
        assert_eq!(cmds, vec![mech_stop()]);
        assert!(driver.settled() && !driver.is_moving());
    }

    #[test]
    fn lower_catcher_fires_once_as_the_mech_passes() {
        let late = LOWER_CATCH_DWELL_MS + 1;
        let mut c = LowerCatcher::new(40, 0);
        assert_eq!(c.start_commands(), vec![lower_zone(FocusZone::Whole)]);
        // At the real ~1 unit per frame it fires one unit early, which the stopping distance eats.
        let mut fired = Vec::new();
        for pos in (30u8..=50).rev() {
            fired.extend(c.update(late, pos).into_iter().map(|cmd| (pos, cmd)));
        }
        assert_eq!(fired, vec![(41, lower_zone(FocusZone::Point))]);
        assert!(c.done());
        // With sparse readings it still fires on the first frame past the target.
        let mut coarse = LowerCatcher::new(40, 0);
        let fired: Vec<u8> = [70u8, 56, 49, 35, 28].into_iter().filter(|p| !coarse.update(late, *p).is_empty()).collect();
        assert_eq!(fired, vec![35]);
        // Passing the target too soon after Whole does not fire; the next pass does.
        let mut early = LowerCatcher::new(20, 10_000);
        assert!(early.update(10_150, 21).is_empty() && early.update(10_300, 19).is_empty());
        assert!(!early.done());
        assert!(early.update(13_000, 5).is_empty());
        assert_eq!(early.update(13_150, 19).len() + early.update(13_300, 20).len(), 1);
        // Stationary readings never fire.
        let mut still = LowerCatcher::new(40, 0);
        assert!(still.update(late, 40).is_empty() && still.update(late + 150, 40).is_empty());
    }
}
