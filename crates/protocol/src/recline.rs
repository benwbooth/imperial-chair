//! Steering the recline (backrest and legrest) to a recorded pose.
//!
//! Built-in programs move both actuators through a dozen or more poses, and the status frame
//! reports where each one is (bytes 10 and 11, 0..=200). A routine stage can carry such a
//! pose; this module turns "where it is" and "where it should be" into the same actuator keys
//! a person would hold on the remote, and lets go of them again.
//!
//! How the keys behave, measured on the chair (docs/status-frame.md, "Recline keys and
//! replay"; `scripts/probes/recline_probe.py` and `recline_probe2.py`, 2026-12-01):
//! - Legrest: 0x2E20 raises byte 11, 0x2E21 lowers it, about 12 units/s; 0x2E22 stops it
//!   within a frame, after which it coasts 1–3 units.
//! - Backrest: 0x2E11 reclines (byte 10 rises), 0x2E10 brings it upright, 7–8 units/s. The
//!   first recline after power-on is preceded by a lead-in of about 24 s in which the backrest
//!   stands still (byte 48 bits 0–1 are set throughout).
//! - A backrest key carries the legrest along (recline raises it, upright lowers it), but
//!   only until the legrest gets a key of its own: a legrest key or a legrest STOP sent after
//!   the backrest key makes the legrest do exactly that while the backrest carries on.
//! - Every key latches, and the chair stops the motor itself at the end of the travel.
//!
//! So the two actuators are driven at the same time, each to its own target, and whenever a
//! backrest key goes out the legrest's own command is sent right after it. Every move ends by
//! itself: on reaching the target, when nothing has moved for a few seconds, or after a fixed
//! time, whichever comes first.

use serde::{Deserialize, Serialize};

use crate::commands::{ActuatorAxis, ActuatorDirection, ChairCommand};
use crate::status::ChairStatus;

/// A recline pose in the chair's own units: status bytes 10 and 11, 0 (upright / legs down)
/// to 200 (flat / legs raised).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ReclinePose {
    pub backrest: u8,
    pub legrest: u8,
}

impl ReclinePose {
    pub const MAX: u8 = 200;

    pub fn new(backrest: u8, legrest: u8) -> Self {
        Self { backrest: backrest.min(Self::MAX), legrest: legrest.min(Self::MAX) }
    }

    /// (backrest, legrest) as 0..=100: 0 = upright / legs down, 100 = flat / legs raised.
    pub fn pct(&self) -> (u8, u8) {
        (Self::to_pct(self.backrest), Self::to_pct(self.legrest))
    }

    pub fn from_pct(backrest: u8, legrest: u8) -> Self {
        let raw = |p: u8| (p.min(100) as u16 * Self::MAX as u16 / 100) as u8;
        Self::new(raw(backrest), raw(legrest))
    }

    fn to_pct(raw: u8) -> u8 {
        ((raw.min(Self::MAX) as u16 * 100 + Self::MAX as u16 / 2) / Self::MAX as u16) as u8
    }
}

/// Within this many units of the target an actuator is left where it is. The built-ins' own
/// resting positions scatter by about 3.
pub const RECLINE_TOLERANCE: i16 = 5;
/// After a stop the actuator coasts; nothing is judged until it has come to rest.
const SETTLE_MS: u64 = 800;
/// Moves per target before an actuator is left alone (one move plus corrections).
const MAX_ATTEMPTS: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Increase,
    Decrease,
}

/// One actuator being brought to its target.
#[derive(Debug, Clone)]
struct Axis {
    axis: ActuatorAxis,
    /// Stop this many units early: the distance covered between deciding and stopping.
    lead: i16,
    /// Give up when nothing has moved for this long while the key is held.
    stall_ms: u64,
    /// Longest a key is ever held for one move.
    max_ms: u64,
    target: Option<u8>,
    held: Option<Dir>,
    started_ms: u64,
    last_progress_ms: u64,
    last_pos: u8,
    released_ms: Option<u64>,
    attempts: u8,
    settled: bool,
}

impl Axis {
    fn new(axis: ActuatorAxis, lead: i16, stall_ms: u64, max_ms: u64) -> Self {
        Self {
            axis,
            lead,
            stall_ms,
            max_ms,
            target: None,
            held: None,
            started_ms: 0,
            last_progress_ms: 0,
            last_pos: 0,
            released_ms: None,
            attempts: 0,
            settled: false,
        }
    }

    fn key(&self, dir: Dir) -> ChairCommand {
        // The backrest's "down" key reclines it, which raises byte 10; the legrest's "up" key
        // raises byte 11.
        let direction = match (self.axis, dir) {
            (ActuatorAxis::Backrest, Dir::Increase) => ActuatorDirection::DownOrRetract,
            (ActuatorAxis::Backrest, Dir::Decrease) => ActuatorDirection::UpOrExtend,
            (_, Dir::Increase) => ActuatorDirection::UpOrExtend,
            (_, Dir::Decrease) => ActuatorDirection::DownOrRetract,
        };
        ChairCommand::Actuator { axis: self.axis, direction }
    }

    fn stop_cmd(&self) -> ChairCommand {
        ChairCommand::Actuator { axis: self.axis, direction: ActuatorDirection::Stop }
    }

    fn set_target(&mut self, target: Option<u8>) {
        if self.target != target {
            self.target = target;
            self.retry();
        }
    }

    fn retry(&mut self) {
        self.attempts = 0;
        self.settled = false;
    }

    /// What this actuator is doing right now, as the key that says so.
    fn current_cmd(&self) -> ChairCommand {
        match self.held {
            Some(dir) => self.key(dir),
            None => self.stop_cmd(),
        }
    }

    fn release(&mut self, t_ms: u64) -> Option<ChairCommand> {
        self.held.take().map(|_| {
            self.released_ms = Some(t_ms);
            self.stop_cmd()
        })
    }

    /// Done with the current target: in place, given up on, or there is none.
    fn finished(&self) -> bool {
        self.target.is_none() || self.settled || (self.held.is_none() && self.attempts >= MAX_ATTEMPTS)
    }

    /// `activity`: something else shows the chair is still acting on the held key (the
    /// backrest's lead-in), so the lack of movement on this actuator is not a stall yet.
    fn update(&mut self, t_ms: u64, pos: u8, activity: bool, may_start: bool) -> Option<ChairCommand> {
        let Some(target) = self.target else {
            return self.release(t_ms);
        };
        let err = target as i16 - pos as i16;
        match self.held {
            Some(dir) => {
                if pos != self.last_pos || activity {
                    self.last_pos = pos;
                    self.last_progress_ms = t_ms;
                }
                let reached = match dir {
                    Dir::Increase => err <= self.lead,
                    Dir::Decrease => err >= -self.lead,
                };
                let stalled = t_ms.saturating_sub(self.last_progress_ms) > self.stall_ms;
                let overdue = t_ms.saturating_sub(self.started_ms) > self.max_ms;
                if reached || stalled || overdue {
                    if !reached {
                        // Blocked, at a limit, or the key does not do what we think: leave it.
                        self.attempts = MAX_ATTEMPTS;
                    }
                    return self.release(t_ms);
                }
                None
            }
            None => {
                if self.settled || self.attempts >= MAX_ATTEMPTS || !may_start {
                    return None;
                }
                if self.released_ms.is_some_and(|r| t_ms.saturating_sub(r) < SETTLE_MS) {
                    return None;
                }
                if err.abs() <= RECLINE_TOLERANCE {
                    self.settled = true;
                    return None;
                }
                let dir = if err > 0 { Dir::Increase } else { Dir::Decrease };
                self.held = Some(dir);
                self.attempts += 1;
                self.started_ms = t_ms;
                self.last_progress_ms = t_ms;
                self.last_pos = pos;
                Some(self.key(dir))
            }
        }
    }
}

/// Brings the chair to a stage's recline pose and holds no key once it is there. Lives for a
/// whole routine: a stage with the same pose as the one before costs nothing.
#[derive(Debug, Clone)]
pub struct ReclineSteering {
    back: Axis,
    legs: Axis,
}

impl Default for ReclineSteering {
    fn default() -> Self {
        Self::new()
    }
}

impl ReclineSteering {
    pub fn new() -> Self {
        Self {
            // Backrest: 7–8 units/s. The first recline after power-on waits out a lead-in of
            // about 24 s, which feeds the stall clock; a full sweep after it fits inside 75 s.
            back: Axis::new(ActuatorAxis::Backrest, 2, 6_000, 75_000),
            // Legrest: ~12 units/s, so the full range takes about 17 s.
            legs: Axis::new(ActuatorAxis::Footrest, 3, 3_000, 30_000),
        }
    }

    /// The pose to hold from now on; `None` lets go of the recline. Returns stop keys when
    /// a move in progress no longer has a target.
    pub fn set_target(&mut self, t_ms: u64, pose: Option<ReclinePose>) -> Vec<ChairCommand> {
        self.back.set_target(pose.map(|p| p.backrest.min(ReclinePose::MAX)));
        self.legs.set_target(pose.map(|p| p.legrest.min(ReclinePose::MAX)));
        if pose.is_none() {
            return self.halt(t_ms);
        }
        Vec::new()
    }

    pub fn target(&self) -> Option<ReclinePose> {
        Some(ReclinePose { backrest: self.back.target?, legrest: self.legs.target? })
    }

    /// Whether status frames still need watching (a key is held or a move is still due).
    pub fn is_active(&self) -> bool {
        self.is_moving() || !(self.back.finished() && self.legs.finished())
    }

    pub fn is_moving(&self) -> bool {
        self.back.held.is_some() || self.legs.held.is_some()
    }

    /// (backrest, legrest): which actuator keys are held right now.
    pub fn held(&self) -> (bool, bool) {
        (self.back.held.is_some(), self.legs.held.is_some())
    }

    /// Let go of every key.
    pub fn halt(&mut self, t_ms: u64) -> Vec<ChairCommand> {
        [self.back.release(t_ms), self.legs.release(t_ms)].into_iter().flatten().collect()
    }

    /// Feed every status frame. `paused` covers a paused routine; a triggered pinch sensor or
    /// a chair that is not running is handled here.
    pub fn on_status(&mut self, t_ms: u64, st: &ChairStatus, paused: bool) -> Vec<ChairCommand> {
        // Like the mechs, the recline is only steered once the chair is actually massaging.
        // Before that it is running its own start-up recline and body scan, and keys sent
        // then would fight it.
        let massaging = st.powered_on
            && st.running_state >= 2
            && !st.paused
            && st.shoulder_scanning == 0
            && st.shoulder_adjust_countdown == 0;
        if paused || !massaging || st.pinch.any_triggered() {
            return self.halt(t_ms);
        }
        let m = st.mechs;
        let mut out = Vec::new();

        // While the chair runs its lead-in the backrest stands still but is not stuck.
        let back_cmd = self.back.update(t_ms, m.backrest, m.recline_lead_in, true);
        let back_key_pressed = back_cmd.is_some() && self.back.held.is_some();
        out.extend(back_cmd);

        let legs_cmd = self.legs.update(t_ms, m.legrest, false, true);
        match legs_cmd {
            Some(cmd) => out.push(cmd),
            // A backrest key takes the legrest with it unless the legrest is told otherwise
            // afterwards: repeat what it is meant to be doing (moving, or standing still).
            None if back_key_pressed => out.push(self.legs.current_cmd()),
            None => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chair that answers the actuator keys the way the probes of 2026-12-01 show.
    struct Sim {
        back: f32,
        legs: f32,
        back_key: i8,
        /// What the legrest follows: its own last key, or the backrest key carrying it.
        legs_own: Option<i8>,
        /// Seconds of lead-in left before the backrest starts on its first recline.
        lead_in: f32,
        /// A backrest that cannot pass this position (the key's own limit, or an obstacle).
        back_limit: f32,
        log: Vec<u16>,
        legs_seen: (f32, f32),
    }

    impl Sim {
        fn new(back: f32, legs: f32) -> Self {
            Self {
                back,
                legs,
                back_key: 0,
                legs_own: Some(0),
                lead_in: 0.0,
                back_limit: 200.0,
                log: Vec::new(),
                legs_seen: (legs, legs),
            }
        }

        fn apply(&mut self, cmd: &ChairCommand) {
            let code = cmd.to_key_code().unwrap();
            self.log.push(code);
            match code {
                // A backrest key takes the legrest with it until the legrest gets its own key.
                0x2E11 => (self.back_key, self.legs_own) = (1, None),
                0x2E10 => (self.back_key, self.legs_own) = (-1, None),
                0x2E12 => {
                    self.back_key = 0;
                    self.legs_own.get_or_insert(0);
                }
                0x2E20 => self.legs_own = Some(1),
                0x2E21 => self.legs_own = Some(-1),
                0x2E22 => self.legs_own = Some(0),
                other => panic!("unexpected key {other:04x}"),
            }
        }

        fn step(&mut self, dt: f32) -> ChairStatus {
            let legs_dir = self.legs_own.unwrap_or(self.back_key);
            let mut back_dir = self.back_key;
            let mut lead_in = false;
            if self.back_key == 1 && self.lead_in > 0.0 {
                self.lead_in -= dt;
                lead_in = true;
                back_dir = 0;
            }
            let back_before = self.back;
            self.back = (self.back + back_dir as f32 * 7.4 * dt).clamp(0.0, self.back_limit);
            if self.back == back_before {
                back_dir = 0; // the chair stops the motor itself at the end of the travel
            }
            self.legs = (self.legs + legs_dir as f32 * 12.0 * dt).clamp(0.0, 200.0);
            self.legs_seen = (self.legs_seen.0.min(self.legs), self.legs_seen.1.max(self.legs));
            let mut d = [0u8; 128];
            d[24] = 0x13;
            d[27] = 0x08; // scan finished
            d[72] = 0xFF;
            d[10] = self.back.round() as u8;
            d[11] = self.legs.round() as u8;
            let flag = |dir: i8| match dir {
                1 => 1u8,
                -1 => 2,
                _ => 0,
            };
            d[48] = (flag(back_dir) << 2) | (flag(legs_dir) << 4) | lead_in as u8;
            ChairStatus::decode_standard_payload(&d).unwrap()
        }

        /// Run until the steering goes quiet (or `max_s` passes); returns seconds taken.
        fn run(&mut self, steer: &mut ReclineSteering, t0_ms: u64, max_s: f32) -> f32 {
            let dt = 0.16;
            let mut t = 0.0f32;
            while t < max_s {
                let st = self.step(dt);
                for cmd in steer.on_status(t0_ms + (t * 1000.0) as u64, &st, false) {
                    self.apply(&cmd);
                }
                t += dt;
                if !steer.is_active() && t > 1.0 {
                    break;
                }
            }
            t
        }

        fn at_rest(&self) -> bool {
            self.back_key == 0 && self.legs_own == Some(0)
        }
    }

    fn near(a: f32, b: u8) -> bool {
        (a - b as f32).abs() <= RECLINE_TOLERANCE as f32 + 0.5
    }

    #[test]
    fn both_actuators_travel_together_to_the_pose() {
        // The massage posture to the stretch posture: back flat, legs down.
        let mut sim = Sim::new(70.0, 200.0);
        let mut steer = ReclineSteering::new();
        assert!(steer.set_target(0, Some(ReclinePose::new(200, 5))).is_empty());
        let took = sim.run(&mut steer, 0, 120.0);
        assert!(near(sim.back, 200) && near(sim.legs, 5), "ended at {:.0}/{:.0}", sim.back, sim.legs);
        assert!(!steer.is_moving() && !steer.is_active());
        assert!(sim.at_rest(), "no key left held");
        // Recline, and at once the legrest's own key so it goes down instead of being carried
        // up; the legrest arrives first, the backrest about 18 s in.
        assert_eq!(sim.log, vec![0x2E11, 0x2E21, 0x2E22, 0x2E12]);
        assert!(took < 22.0, "took {took:.0} s");
    }

    #[test]
    fn a_pose_already_held_sends_nothing() {
        let mut sim = Sim::new(71.0, 198.0);
        let mut steer = ReclineSteering::new();
        steer.set_target(0, Some(ReclinePose::new(69, 200)));
        sim.run(&mut steer, 0, 10.0);
        assert!(sim.log.is_empty(), "{:04x?}", sim.log);
        // The next stage has the same pose: still nothing, and nothing left to watch.
        steer.set_target(10_000, Some(ReclinePose::new(69, 200)));
        assert!(!steer.is_active());
    }

    #[test]
    fn legrest_stays_put_while_only_the_backrest_moves() {
        let mut sim = Sim::new(130.0, 97.0);
        let mut steer = ReclineSteering::new();
        steer.set_target(0, Some(ReclinePose::new(179, 97)));
        sim.run(&mut steer, 0, 60.0);
        assert!(near(sim.back, 179), "ended at {:.0}", sim.back);
        // The recline key would carry the legrest up; the stop sent right after it pins it.
        assert_eq!(sim.log, vec![0x2E11, 0x2E22, 0x2E12]);
        assert!(sim.legs_seen.1 - sim.legs_seen.0 < 3.0, "legrest wandered {:?}", sim.legs_seen);
        assert!(sim.at_rest());
    }

    #[test]
    fn the_lead_in_is_waited_out_and_the_legrest_is_not_carried_past_its_target() {
        // First recline after power-on: the backrest stands still for a while. The pose wants
        // the legs low.
        let mut sim = Sim::new(0.0, 0.0);
        sim.lead_in = 24.0;
        let mut steer = ReclineSteering::new();
        steer.set_target(0, Some(ReclinePose::new(100, 20)));
        sim.run(&mut steer, 0, 120.0);
        assert!(near(sim.back, 100) && near(sim.legs, 20), "ended at {:.0}/{:.0}", sim.back, sim.legs);
        assert!(sim.at_rest());
        assert_eq!(sim.log, vec![0x2E11, 0x2E20, 0x2E22, 0x2E12], "one backrest move, not a stall and retry");
        assert!(sim.legs_seen.1 <= 26.0, "legrest went up to {:.0}", sim.legs_seen.1);
    }

    #[test]
    fn a_backrest_that_stops_short_is_released_and_left_alone() {
        // Outside a session the recline key stops at 130 by itself.
        let mut sim = Sim::new(70.0, 200.0);
        sim.back_limit = 130.0;
        let mut steer = ReclineSteering::new();
        steer.set_target(0, Some(ReclinePose::new(200, 200)));
        let took = sim.run(&mut steer, 0, 120.0);
        assert!((sim.back - 130.0).abs() < 1.0);
        assert_eq!(sim.log, vec![0x2E11, 0x2E22, 0x2E12], "one try, then the key is released for good");
        assert!(took < 18.0, "gave up after {took:.0} s, 6 s after the last movement");
        assert!(!steer.is_active());
        // A new pose is a fresh start.
        steer.set_target(200_000, Some(ReclinePose::new(70, 200)));
        assert!(steer.is_active());
    }

    #[test]
    fn pause_pinch_and_clearing_the_target_release_the_keys() {
        for case in 0..3 {
            let mut sim = Sim::new(70.0, 200.0);
            let mut steer = ReclineSteering::new();
            steer.set_target(0, Some(ReclinePose::new(200, 5)));
            let st = sim.step(0.16);
            for cmd in steer.on_status(0, &st, false) {
                sim.apply(&cmd);
            }
            assert_eq!(steer.held(), (true, true));
            let st = sim.step(0.16);
            let cmds = match case {
                0 => steer.on_status(160, &st, true),
                1 => {
                    let mut pinched = st.clone();
                    pinched.pinch.back = true;
                    steer.on_status(160, &pinched, false)
                }
                _ => steer.set_target(160, None),
            };
            let codes: Vec<u16> = cmds.iter().map(|c| c.to_key_code().unwrap()).collect();
            assert_eq!(codes, vec![0x2E12, 0x2E22], "case {case}");
            assert!(!steer.is_moving());
        }
    }

    #[test]
    fn nothing_is_sent_while_the_chair_is_still_scanning() {
        let mut sim = Sim::new(130.0, 158.0);
        let mut steer = ReclineSteering::new();
        steer.set_target(0, Some(ReclinePose::new(70, 200)));
        for i in 0..40u64 {
            let mut st = sim.step(0.16);
            st.shoulder_scanning = 1;
            st.shoulder_adjust_countdown = 10;
            assert!(steer.on_status(i * 160, &st, false).is_empty());
        }
        assert!(steer.is_active(), "still due once the scan is over");
        sim.run(&mut steer, 7_000, 60.0);
        assert!(near(sim.back, 70) && near(sim.legs, 200), "ended at {:.0}/{:.0}", sim.back, sim.legs);
    }

    #[test]
    fn a_new_pose_mid_move_turns_the_actuator_round() {
        let mut sim = Sim::new(70.0, 200.0);
        let mut steer = ReclineSteering::new();
        steer.set_target(0, Some(ReclinePose::new(200, 200)));
        // Recline for five seconds, then the next stage wants it back up.
        let mut t = 0u64;
        while t < 5_000 {
            let st = sim.step(0.16);
            for cmd in steer.on_status(t, &st, false) {
                sim.apply(&cmd);
            }
            t += 160;
        }
        assert!(sim.back > 95.0);
        steer.set_target(t, Some(ReclinePose::new(70, 200)));
        sim.run(&mut steer, t, 60.0);
        assert!(near(sim.back, 70) && near(sim.legs, 200), "ended at {:.0}/{:.0}", sim.back, sim.legs);
        // Each backrest key is followed by a legrest stop so the legs stay raised.
        assert_eq!(sim.log, vec![0x2E11, 0x2E22, 0x2E12, 0x2E10, 0x2E22, 0x2E12]);
        assert!(sim.at_rest());
    }

    #[test]
    fn percentages_round_trip() {
        assert_eq!(ReclinePose::new(69, 200).pct(), (35, 100));
        assert_eq!(ReclinePose::from_pct(35, 100), ReclinePose::new(70, 200));
        assert_eq!(ReclinePose::new(250, 250), ReclinePose::new(200, 200));
    }
}
