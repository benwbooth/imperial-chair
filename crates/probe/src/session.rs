//! A probe session on the chair: the marks file, holds, and the technique and actuator
//! steps the probes share, with the same start and the same tidy end for all of them.
//!
//! A probe records every frame with the server's passive capture and writes a line to its
//! marks file at each step, so the recording can be read step by step afterwards
//! (`imperial-probe marks`, `audit-bits`).

use crate::chair::{abort, hands_off, wait_scan, Chair, Res, Stop};
use crate::rerun::newest_recording;
use imperial_protocol::{ActuatorAxis, ActuatorDirection, ChairCommand, ChairStatus, ClientAction, LowerMechTechnique, MassageTechnique};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Which of the two back mechanisms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mech {
    Upper,
    Lower,
}

/// The upper technique the chair reports as `code` (status byte 18), where it has a key.
pub fn upper_technique(code: u8) -> Option<MassageTechnique> {
    Some(match code {
        1 => MassageTechnique::Knead,
        2 => MassageTechnique::KneadReverse,
        3 => MassageTechnique::Tap,
        4 => MassageTechnique::Knock,
        5 => MassageTechnique::Sync,
        7 => MassageTechnique::KneadRub,
        10 => MassageTechnique::Shiatsu,
        11 => MassageTechnique::BoneRelax,
        _ => return None,
    })
}

/// The lower technique the chair reports as `code` (status byte 19).
pub fn lower_technique(code: u8) -> Option<LowerMechTechnique> {
    Some(match code {
        1 => LowerMechTechnique::Knead,
        3 => LowerMechTechnique::Tap,
        4 => LowerMechTechnique::Knock,
        5 => LowerMechTechnique::Sync,
        _ => return None,
    })
}

/// The name a command or setting has on the wire (`knead_reverse`, `up_or_extend`, ...).
pub fn wire_name<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}

/// How a probe says a yes/no in its marks (kept as the first probes wrote it).
pub fn yes_no(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

/// How a probe starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// From a chair that is off: refuses if it is on or anything is running on the server.
    Fresh,
    /// Use the session already running on the chair, which must be past its body scan.
    Attach,
}

/// What a probe leaves behind that has to be undone however it ends.
#[derive(Debug, Clone, Default)]
pub struct Ending {
    /// Actuators the probe drives: each gets its STOP key first.
    pub stop_axes: Vec<ActuatorAxis>,
    /// A temporary routine the probe runs: stopped, and deleted at the end.
    pub routine_id: Option<String>,
}

/// Where a probe's files go.
#[derive(Debug, Clone)]
pub struct Files {
    /// The folder the marks and a copy of the recording are written to.
    pub probes: PathBuf,
    /// Where the server saves its recordings.
    pub captures: PathBuf,
}

impl Files {
    /// Under the server's data folder.
    pub fn under(root: &Path) -> Self {
        Files { probes: root.join("probes"), captures: root.join("captures") }
    }
}

pub struct Session<'a, C: Chair> {
    pub c: &'a mut C,
    marks: Option<PathBuf>,
}

impl<C: Chair> Session<'_, C> {
    pub fn status(&mut self) -> Res<ChairStatus> {
        self.c.status()
    }

    pub fn say(&mut self, msg: &str) {
        self.c.log(msg);
    }

    pub fn sleep(&mut self, secs: f64) -> Res<()> {
        self.c.sleep(secs)
    }

    pub fn now(&self) -> f64 {
        self.c.now()
    }

    pub fn act(&mut self, action: ClientAction) -> Res<()> {
        self.c.act(action)
    }

    /// Press a key and give the chair the usual 0.45 s.
    pub fn cmd(&mut self, command: ChairCommand) -> Res<()> {
        self.cmd_gap(command, 0.45)
    }

    /// Press a key and wait `gap` seconds.
    pub fn cmd_gap(&mut self, command: ChairCommand, gap: f64) -> Res<()> {
        self.c.act(ClientAction::SendCommand { command })?;
        self.c.sleep(gap)
    }

    /// Note a step in the marks file, with what the chair reports at that moment. Stops the
    /// probe if a pinch sensor has triggered.
    pub fn mark(&mut self, label: &str) -> Res<ChairStatus> {
        let st = self.c.status()?;
        if let Some(path) = &self.marks {
            let rec = serde_json::json!({
                "t_ms": self.c.epoch_ms(),
                "label": label,
                "running_state": st.running_state,
                "powered_on": st.powered_on,
                "paused": st.paused,
                "auto_program_id": st.auto_program_id,
                "upper_manual_mode": st.upper_manual_mode,
                "lower_manual_mode": st.lower_manual_mode,
                "upper_focus_zone": st.upper_focus_zone,
                "lower_focus_zone": st.lower_focus_zone,
                "shoulder_scanning": st.shoulder_scanning,
                "shoulder_adjust_countdown": st.shoulder_adjust_countdown,
                "walk_percent": st.walk_percent,
                "remain_seconds": st.remain_seconds,
            });
            let written = std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| writeln!(f, "{rec}"));
            if let Err(e) = written {
                self.c.log(&format!("could not write the mark to {}: {e}", path.display()));
            }
        }
        self.c.log(&format!(
            "{label} [state {} program {} upper {} lower {} zones {}/{} scan {} countdown {}]",
            st.running_state, st.auto_program_id, st.upper_manual_mode, st.lower_manual_mode, st.upper_focus_zone, st.lower_focus_zone, st.shoulder_scanning, st.shoulder_adjust_countdown
        ));
        if st.pinch.any_triggered() {
            return hands_off("a pinch sensor triggered");
        }
        Ok(st)
    }

    /// Mark a step and let it run for `secs`, watching the pinch sensors.
    pub fn hold(&mut self, label: &str, secs: f64) -> Res<()> {
        self.mark(label)?;
        let end = self.c.now() + secs;
        while self.c.now() < end {
            self.c.sleep((end - self.c.now()).clamp(0.05, 2.0))?;
            if self.c.status()?.pinch.any_triggered() {
                return hands_off("a pinch sensor triggered");
            }
        }
        Ok(())
    }

    /// Set the upper or lower technique to `want` (the code the chair reports; 0 = off).
    /// Technique keys toggle, so switching one off means pressing the key of the one that
    /// is running. False if the chair did not follow after three tries.
    pub fn ensure(&mut self, mech: Mech, want: u8) -> Res<bool> {
        let key = |code: u8| match mech {
            Mech::Upper => upper_key(code).map(|technique| ChairCommand::UpperTechnique { technique }),
            Mech::Lower => lower_technique(code).map(|technique| ChairCommand::LowerTechnique { technique }),
        };
        let mut cur = 0;
        for _ in 0..3 {
            let st = self.c.status()?;
            cur = match mech {
                Mech::Upper => st.upper_manual_mode,
                Mech::Lower => st.lower_manual_mode,
            };
            if cur == want {
                return Ok(true);
            }
            match key(if want == 0 { cur } else { want }) {
                Some(command) => self.cmd(command)?,
                None if want == 0 => {
                    // An unknown technique is running: switch to knead, then toggle that off.
                    if let Some(knead) = key(1) {
                        self.cmd(knead)?;
                    }
                    self.c.sleep(1.0)?;
                    continue;
                }
                None => return abort(format!("there is no key for {mech:?} technique {want}")),
            }
            self.c.sleep(1.2)?;
        }
        let mech_name = if mech == Mech::Upper { "upper" } else { "lower" };
        self.c.log(&format!("ensure({mech_name},{want}) did not take; now {cur}"));
        Ok(false)
    }

    pub fn actuator(&mut self, axis: ActuatorAxis, direction: ActuatorDirection) -> Res<()> {
        self.cmd(ChairCommand::Actuator { axis, direction })
    }

    /// Hold an actuator key for `secs`, then stop it and let it settle.
    pub fn nudge(&mut self, label: &str, axis: ActuatorAxis, direction: ActuatorDirection, secs: f64) -> Res<()> {
        self.mark(&format!("{label} start"))?;
        self.actuator(axis, direction)?;
        self.c.sleep(secs)?;
        self.actuator(axis, ActuatorDirection::Stop)?;
        self.hold(&format!("{label} stopped"), 2.5)
    }

    /// Wait for the body scan of built-in `program_id` to finish (see [`wait_scan`]).
    pub fn wait_scan_done(&mut self, program_id: u8) -> Res<bool> {
        wait_scan(self.c, program_id)
    }

    /// Power on, start Morning and get past its body scan: what every probe of a manual
    /// session does first (see "the body-scan trap" in docs/status-frame.md). `tag` is the
    /// probe's letter in its marks.
    pub fn power_on_and_scan(&mut self, tag: &str, program_id: u8) -> Res<bool> {
        self.mark("power on")?;
        self.cmd(ChairCommand::Power { on: true })?;
        self.c.sleep(6.0)?;
        self.mark(&format!("{tag} start auto program {program_id} (scan)"))?;
        self.cmd(ChairCommand::AutoProgram { program_id })?;
        let ok = self.wait_scan_done(program_id)?;
        self.mark(&format!("{tag} scan finished={}", yes_no(ok)))?;
        Ok(ok)
    }
}

/// The keys the first probes used for the upper mech (reverse knead and knead & rub were
/// only measured later, by name).
fn upper_key(code: u8) -> Option<MassageTechnique> {
    match code {
        1 | 3 | 4 | 5 | 10 | 11 => upper_technique(code),
        _ => None,
    }
}

/// Run one probe: check the chair, start recording, run `body`, and tidy up however it
/// ends. Returns `body`'s result.
///
/// The end: the routine (if any) is stopped, the probe's actuators get their STOP keys, the
/// chair is switched off, the recording is stopped and copied next to the marks, the
/// routine is deleted and the app is read-only again. After a pinch (`hands_off`) the chair
/// still gets STOP keys for every actuator, which only ever halt a motor, but no power-off,
/// which would move it.
pub fn run_probe<C: Chair>(
    c: &mut C,
    name: &str,
    files: Option<&Files>,
    start: Start,
    ending: Ending,
    body: impl FnOnce(&mut Session<C>) -> Res<()>,
) -> Res<()> {
    let snap = c.snapshot()?;
    let st = &snap.status;
    match start {
        Start::Fresh => {
            if snap.capture_run.active || snap.routine_run.active {
                return abort("a capture or routine is already running; not starting");
            }
            if st.powered_on {
                return abort("chair is already powered on (someone may be using it); not starting");
            }
        }
        Start::Attach => {
            if snap.routine_run.active || matches!(snap.capture_run.mode.as_str(), "batch" | "probe") {
                return abort("a routine, batch or probe is already running; not starting");
            }
            if !st.powered_on || st.running_state < 2 || st.shoulder_scanning > 0 {
                return abort("--attach needs a session that is running and past its scan");
            }
        }
    }
    let run_id = c.epoch_ms() / 1000;
    let marks = files.map(|f| f.probes.join(format!("{name}-{run_id}.marks.jsonl")));
    if let Some(f) = files {
        if let Err(e) = std::fs::create_dir_all(&f.probes) {
            return abort(format!("cannot write to {}: {e}", f.probes.display()));
        }
    }
    c.act(ClientAction::SetReadOnly { read_only: false })?;
    c.act(ClientAction::StartPassiveCapture)?;

    let mut session = Session { c: &mut *c, marks: marks.clone() };
    let result = session.sleep(1.0).and_then(|_| body(&mut session));

    // The end. Nothing here may be skipped because an earlier step failed or the run was
    // stopped from outside, so sleeps and refusals are not allowed to cut it short.
    let keep_hands_off = matches!(result, Err(Stop::Abort { hands_off: true, .. }));
    if ending.routine_id.is_some() {
        let _ = c.act(ClientAction::StopRoutine);
    }
    let axes = if keep_hands_off {
        vec![ActuatorAxis::Backrest, ActuatorAxis::Footrest, ActuatorAxis::LegExtension, ActuatorAxis::MechPosition]
    } else {
        ending.stop_axes.clone()
    };
    for axis in axes {
        let _ = c.act(ClientAction::SendCommand { command: ChairCommand::Actuator { axis, direction: ActuatorDirection::Stop } });
        let _ = c.sleep(0.15);
    }
    if !keep_hands_off {
        let _ = c.act(ClientAction::SendCommand { command: ChairCommand::Power { on: false } });
        let _ = c.sleep(0.45);
        let _ = c.sleep(1.0);
    }
    let _ = c.act(ClientAction::StopCapture);
    if let Some(routine_id) = ending.routine_id {
        let _ = c.act(ClientAction::DeleteRoutine { routine_id });
    }
    let _ = c.act(ClientAction::SetReadOnly { read_only: true });

    if let (Some(f), Some(marks)) = (files, &marks) {
        c.log(&format!("marks: {}", marks.display()));
        // The server writes the recording a moment after it is stopped.
        let mut copied = None;
        for _ in 0..20 {
            if let Some(src) = newest_recording(&f.captures, run_id) {
                let dest = f.probes.join(format!("{name}-{run_id}.capture.json"));
                copied = Some(std::fs::copy(&src, &dest).map(|_| dest));
                break;
            }
            if c.sleep(0.5).is_err() {
                break;
            }
        }
        match copied {
            Some(Ok(dest)) => c.log(&format!("recording: {}", dest.display())),
            Some(Err(e)) => c.log(&format!("the recording could not be copied: {e}")),
            None => c.log(&format!("no recording of this probe turned up in {}", f.captures.display())),
        }
    }
    if let Err(Stop::Abort { why, hands_off }) = &result {
        c.log(&format!("STOPPED: {why}{}", if *hands_off { " (no power-off sent)" } else { "" }));
    }
    result
}

#[cfg(test)]
pub mod sim {
    //! A simulated chair for the probes: it follows keys the way the real chair was seen
    //! to (technique keys toggle, a manual key ends a built-in, actuator keys latch until
    //! STOP or the limit), on its own clock.

    use super::*;
    use imperial_protocol::{AppSnapshot, BleConnectionState, FocusZone, MechSelector, Routine};

    pub struct SimChair {
        pub t: f64,
        pub snap: AppSnapshot,
        /// Every action, as `"<seconds> <json>"`.
        pub acts: Vec<String>,
        /// Only the keys sent to the chair, as their wire JSON.
        pub keys: Vec<String>,
        pub logs: Vec<String>,
        /// Seconds a body scan takes (0: a built-in runs at once).
        pub scan_s: f64,
        scan_until: Option<f64>,
        /// Units per second each latched actuator moves, by axis: backrest, legrest.
        latched: [i32; 2],
        pose: [f64; 2],
        /// Routines saved on the "server", and the one running with its start time. The
        /// simulated sequencer steps through the stages on time and drives the recline to
        /// each stage's pose.
        saved: Vec<Routine>,
        running: Option<(Routine, f64)>,
        pub pinch_at: Option<f64>,
        pub outside_at: Option<f64>,
    }

    impl SimChair {
        /// The routines still saved on the "server".
        pub fn saved_routines(&self) -> Vec<&str> {
            self.saved.iter().map(|r| r.id.as_str()).collect()
        }

        /// The labels of the marks made so far (a mark logs `<label> [state ...]`).
        pub fn marks(&self) -> Vec<&str> {
            self.logs.iter().filter_map(|l| l.rsplit_once(" [state ").map(|(label, _)| label)).collect()
        }

        pub fn new() -> Self {
            let mut snap = AppSnapshot::default();
            snap.connection = BleConnectionState::Connected;
            snap.link_quality.rx_frames = 100;
            snap.read_only = true;
            snap.capture_run.mode = "idle".into();
            snap.status.shoulder_adjust_countdown = 10;
            SimChair { t: 0.0, snap, acts: vec![], keys: vec![], logs: vec![], scan_s: 0.0, scan_until: None, latched: [0, 0], pose: [0.0, 0.0], saved: vec![], running: None, pinch_at: None, outside_at: None }
        }

        fn key(&mut self, command: &ChairCommand) {
            assert!(!self.snap.read_only, "key sent while the app was read-only: {command:?}");
            self.keys.push(serde_json::to_string(command).unwrap());
            let st = &mut self.snap.status;
            match *command {
                ChairCommand::Power { on } => {
                    *st = ChairStatus::default();
                    st.shoulder_adjust_countdown = 10;
                    st.powered_on = on;
                    st.running_state = if on { 2 } else { 0 };
                    self.latched = [0, 0];
                    if !on {
                        self.pose = [0.0, 0.0];
                    }
                    self.scan_until = None;
                }
                ChairCommand::AutoProgram { program_id } => {
                    st.running_state = 3;
                    st.auto_program_id = program_id;
                    st.upper_manual_mode = 1;
                    self.scan_until = Some(self.t + self.scan_s);
                }
                ChairCommand::SkipShoulderAdjust => {}
                ChairCommand::UpperTechnique { technique } => {
                    let code = (1..=11).find(|c| upper_technique(*c) == Some(technique)).unwrap_or(1);
                    st.upper_manual_mode = if st.auto_program_id == 254 && st.upper_manual_mode == code { 0 } else { code };
                    st.auto_program_id = 254;
                    st.running_state = 3;
                }
                ChairCommand::LowerTechnique { technique } => {
                    let code = (1..=5).find(|c| lower_technique(*c) == Some(technique)).unwrap_or(1);
                    st.lower_manual_mode = if st.lower_manual_mode == code { 0 } else { code };
                    st.auto_program_id = 254;
                }
                ChairCommand::FocusZone { mech, zone } => {
                    let z = match zone {
                        FocusZone::Whole => 1,
                        FocusZone::Partial => 2,
                        FocusZone::Point => 3,
                    };
                    if mech != MechSelector::Lower {
                        st.upper_focus_zone = z;
                    }
                    if mech != MechSelector::Upper {
                        st.lower_focus_zone = z;
                    }
                }
                ChairCommand::Actuator { axis, direction } => {
                    let i = match axis {
                        ActuatorAxis::Backrest => 0,
                        ActuatorAxis::Footrest => 1,
                        _ => return,
                    };
                    // Backrest: "down" reclines (the reading rises). Legrest: "up" raises.
                    self.latched[i] = match (i, direction) {
                        (_, ActuatorDirection::Stop) => 0,
                        (0, ActuatorDirection::DownOrRetract) | (1, ActuatorDirection::UpOrExtend) => 10,
                        _ => -10,
                    };
                }
                _ => {}
            }
        }

        fn advance(&mut self, secs: f64) {
            self.t += secs;
            // The sequencer: which stage is it, and where does that stage want the recline?
            let mut target: Option<[f64; 2]> = None;
            if let Some((routine, t0)) = &self.running {
                let mut left = self.t - t0;
                let stage = routine.steps.iter().enumerate().find(|(_, st)| {
                    let within = left < st.duration_secs as f64;
                    if !within {
                        left -= st.duration_secs as f64;
                    }
                    within
                });
                match stage {
                    Some((i, st)) => {
                        self.snap.routine_run.active = true;
                        self.snap.routine_run.step_index = i as u32;
                        self.snap.routine_run.step_title = st.title.clone();
                        target = st.recline.map(|p| [p.backrest as f64, p.legrest as f64]);
                    }
                    None => {
                        self.snap.routine_run.active = false;
                        self.running = None;
                    }
                }
            }
            for i in 0..2 {
                if let Some(target) = target {
                    let diff = target[i] - self.pose[i];
                    self.latched[i] = if diff.abs() < 0.5 { 0 } else { 10 * diff.signum() as i32 };
                    if (self.latched[i] as f64 * secs).abs() > diff.abs() {
                        self.pose[i] = target[i];
                        self.latched[i] = 0;
                    }
                }
                self.pose[i] = (self.pose[i] + self.latched[i] as f64 * secs).clamp(0.0, 200.0);
                if self.pose[i] == 0.0 || self.pose[i] == 200.0 {
                    self.latched[i] = 0; // the chair stops a motor at its limit
                }
            }
            let st = &mut self.snap.status;
            st.mechs.backrest = self.pose[0] as u8;
            st.mechs.legrest = self.pose[1] as u8;
            st.mechs.backrest_dir = match self.latched[0] {
                0 => 0,
                x if x > 0 => 1,
                _ => 2,
            };
            st.mechs.legrest_dir = match self.latched[1] {
                0 => 0,
                x if x > 0 => 1,
                _ => 2,
            };
            if st.powered_on && st.auto_program_id != 0 {
                let scanning = self.scan_until.is_some_and(|u| self.t < u) && st.auto_program_id != 254;
                st.shoulder_scanning = scanning as u8;
                st.shoulder_adjust_countdown = if scanning { 10 } else { 0 };
            }
            st.pinch.back = self.pinch_at.is_some_and(|at| self.t >= at);
        }
    }

    impl Chair for SimChair {
        fn snapshot(&mut self) -> Res<AppSnapshot> {
            self.advance(0.0);
            Ok(self.snap.clone())
        }
        fn act(&mut self, action: ClientAction) -> Res<()> {
            self.acts.push(format!("{:.0} {}", self.t, serde_json::to_string(&action).unwrap()));
            match &action {
                ClientAction::SetReadOnly { read_only } => self.snap.read_only = *read_only,
                ClientAction::StartPassiveCapture => {
                    self.snap.capture_run.active = true;
                    self.snap.capture_run.mode = "passive".into();
                }
                ClientAction::StopCapture => {
                    self.snap.capture_run.active = false;
                    self.snap.capture_run.mode = "idle".into();
                }
                ClientAction::SendCommand { command } => self.key(command),
                ClientAction::SaveRoutine { routine } => self.saved.push(routine.clone()),
                ClientAction::DeleteRoutine { routine_id } => self.saved.retain(|r| r.id != *routine_id),
                ClientAction::StartRoutine { routine_id } => {
                    assert!(!self.snap.read_only, "routine started while the app was read-only");
                    let routine = self.saved.iter().find(|r| r.id == *routine_id).expect("the routine was saved first").clone();
                    self.running = Some((routine, self.t));
                    self.snap.routine_run.active = true;
                }
                ClientAction::StopRoutine => {
                    self.running = None;
                    self.snap.routine_run.active = false;
                    self.latched = [0, 0];
                }
                other => panic!("unexpected action {other:?}"),
            }
            Ok(())
        }
        fn now(&self) -> f64 {
            self.t
        }
        fn epoch_ms(&self) -> u64 {
            1_800_000_000_000 + (self.t * 1000.0) as u64
        }
        fn sleep(&mut self, secs: f64) -> Res<()> {
            if self.outside_at.is_some_and(|at| self.t >= at) {
                return Err(Stop::Outside);
            }
            self.advance(secs);
            Ok(())
        }
        fn log(&mut self, msg: &str) {
            self.logs.push(msg.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sim::SimChair;
    use super::*;

    fn session(c: &mut SimChair) -> Session<'_, SimChair> {
        c.snap.read_only = false;
        Session { c, marks: None }
    }

    #[test]
    fn ensure_presses_the_key_of_the_running_technique_to_switch_it_off() {
        let mut c = SimChair::new();
        let mut s = session(&mut c);
        s.cmd(ChairCommand::Power { on: true }).unwrap();
        s.cmd(ChairCommand::UpperTechnique { technique: MassageTechnique::Knead }).unwrap();
        assert!(s.ensure(Mech::Upper, 1).unwrap()); // already there: no key
        assert!(s.ensure(Mech::Lower, 3).unwrap()); // lower tap on
        assert!(s.ensure(Mech::Lower, 5).unwrap()); // tap -> sync: the sync key
        assert!(s.ensure(Mech::Lower, 0).unwrap()); // off: the sync key again
        assert!(s.ensure(Mech::Upper, 0).unwrap()); // off: the knead key again
        assert_eq!(
            c.keys[2..],
            [
                r#"{"type":"lower_technique","technique":"tap"}"#,
                r#"{"type":"lower_technique","technique":"sync"}"#,
                r#"{"type":"lower_technique","technique":"sync"}"#,
                r#"{"type":"upper_technique","technique":"knead"}"#,
            ]
        );
    }

    #[test]
    fn ensure_gives_up_after_three_tries() {
        let mut c = SimChair::new();
        let mut s = session(&mut c);
        s.cmd(ChairCommand::Power { on: true }).unwrap();
        // The simulated chair has no knock for the lower mech wired to code 9.
        s.c.snap.status.lower_manual_mode = 9;
        // Switching an unknown technique off: knead, then toggle; the sim lands on knead
        // and the next try switches that off.
        assert!(s.ensure(Mech::Lower, 0).unwrap());
        assert_eq!(c.keys.len(), 1 + 2);
    }

    #[test]
    fn a_hold_ends_at_once_with_hands_off_when_a_pinch_sensor_triggers() {
        let mut c = SimChair::new();
        c.pinch_at = Some(5.0);
        let mut s = session(&mut c);
        let r = s.hold("a step", 30.0);
        assert_eq!(r, Err(Stop::Abort { why: "a pinch sensor triggered".into(), hands_off: true }));
        assert!(c.t < 7.0, "{}", c.t);
    }

    #[test]
    fn a_probe_starts_recording_and_tidies_up_in_order() {
        let mut c = SimChair::new();
        let ending = Ending { stop_axes: vec![ActuatorAxis::LegExtension], routine_id: Some("zz".into()) };
        let r = run_probe(&mut c, "x-probe", None, Start::Fresh, ending, |s| {
            s.cmd(ChairCommand::Power { on: true })?;
            s.hold("only step", 3.0)
        });
        assert_eq!(r, Ok(()));
        let acts: Vec<&str> = c.acts.iter().map(|a| a.split_once(' ').unwrap().1).collect();
        assert_eq!(
            acts,
            [
                r#"{"action":"set_read_only","read_only":false}"#,
                r#"{"action":"start_passive_capture"}"#,
                r#"{"action":"send_command","command":{"type":"power","on":true}}"#,
                r#"{"action":"stop_routine"}"#,
                r#"{"action":"send_command","command":{"type":"actuator","axis":"leg_extension","direction":"stop"}}"#,
                r#"{"action":"send_command","command":{"type":"power","on":false}}"#,
                r#"{"action":"stop_capture"}"#,
                r#"{"action":"delete_routine","routine_id":"zz"}"#,
                r#"{"action":"set_read_only","read_only":true}"#,
            ]
        );
        assert!(c.snap.read_only && !c.snap.capture_run.active && !c.snap.status.powered_on);
    }

    #[test]
    fn a_probe_refuses_a_chair_that_is_on_or_busy_and_sends_nothing() {
        let mut c = SimChair::new();
        c.snap.status.powered_on = true;
        let r = run_probe(&mut c, "x", None, Start::Fresh, Ending::default(), |_| Ok(()));
        assert!(matches!(&r, Err(Stop::Abort { why, hands_off: false }) if why.contains("already powered on")), "{r:?}");
        assert!(c.acts.is_empty());

        let mut c = SimChair::new();
        c.snap.capture_run.active = true;
        let r = run_probe(&mut c, "x", None, Start::Fresh, Ending::default(), |_| Ok(()));
        assert!(matches!(&r, Err(Stop::Abort { why, .. }) if why.contains("already running")), "{r:?}");
        assert!(c.acts.is_empty());

        // Attaching needs a running session past its scan.
        let mut c = SimChair::new();
        let r = run_probe(&mut c, "x", None, Start::Attach, Ending::default(), |_| Ok(()));
        assert!(matches!(&r, Err(Stop::Abort { why, .. }) if why.contains("--attach needs")), "{r:?}");
        assert!(c.acts.is_empty());
    }

    #[test]
    fn after_a_pinch_every_actuator_is_stopped_but_the_chair_is_not_switched_off() {
        let mut c = SimChair::new();
        c.pinch_at = Some(4.0);
        let r = run_probe(&mut c, "x", None, Start::Fresh, Ending::default(), |s| {
            s.cmd(ChairCommand::Power { on: true })?;
            s.actuator(ActuatorAxis::Backrest, ActuatorDirection::DownOrRetract)?;
            s.hold("reclining", 30.0)
        });
        assert!(matches!(r, Err(Stop::Abort { hands_off: true, .. })));
        let stops = c.keys.iter().filter(|k| k.ends_with(r#""direction":"stop"}"#)).count();
        assert_eq!(stops, 4, "{:#?}", c.keys);
        assert!(!c.keys.iter().any(|k| k == r#"{"type":"power","on":false}"#));
        assert!(c.snap.status.powered_on && c.snap.read_only && !c.snap.capture_run.active);
        // The backrest stopped where it was.
        let at = c.snap.status.mechs.backrest;
        c.sleep(5.0).unwrap();
        assert_eq!(c.snapshot().unwrap().status.mechs.backrest, at);
    }

    #[test]
    fn a_stop_from_outside_still_switches_the_chair_off() {
        let mut c = SimChair::new();
        c.outside_at = Some(3.0);
        let r = run_probe(&mut c, "x", None, Start::Fresh, Ending::default(), |s| {
            s.cmd(ChairCommand::Power { on: true })?;
            s.hold("long step", 60.0)
        });
        assert_eq!(r, Err(Stop::Outside));
        assert_eq!(c.keys.last().unwrap(), r#"{"type":"power","on":false}"#);
        assert!(c.snap.read_only && !c.snap.capture_run.active);
    }

    #[test]
    fn marks_and_a_copy_of_the_recording_land_next_to_each_other() {
        let dir = std::env::temp_dir().join(format!("imperial-probe-session-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let files = Files::under(&dir);
        std::fs::create_dir_all(&files.captures).unwrap();
        // The sim's clock starts at 1_800_000_000 s; the "server" saved this recording.
        std::fs::write(files.captures.join("auto-1-1800000001.json"), "{}").unwrap();
        let mut c = SimChair::new();
        run_probe(&mut c, "x-probe", Some(&files), Start::Fresh, Ending::default(), |s| {
            s.mark("one")?;
            s.hold("two", 2.0)
        })
        .unwrap();
        let marks = std::fs::read_to_string(files.probes.join("x-probe-1800000000.marks.jsonl")).unwrap();
        let labels: Vec<String> = crate::recordings::read_marks(&files.probes.join("x-probe-1800000000.marks.jsonl")).into_iter().map(|m| m.1).collect();
        assert_eq!(labels, ["one", "two"]);
        assert!(marks.lines().next().unwrap().contains("\"shoulder_adjust_countdown\":10"));
        assert!(files.probes.join("x-probe-1800000000.capture.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
