//! Record every built-in program at full rate, each from a cold start (chair EMPTY, about
//! six hours).
//!
//! The Nov 28 recordings were made back to back with the chair left on, so no program but
//! the first had its own body scan, and they hold a frame only every 0.6-5 s. This runs
//! each program on its own: power on, start it, let the scan time out, record every frame
//! until the chair switches itself off at the end of the timer, power off, wait, next.
//!
//! Demo (199) is left out. It does not massage an empty chair: both after a finished scan
//! (Nov 28) and from a cold start (Dec 1 trial) the chair reclined to about 100/157 and then
//! sat still with the timer frozen. From a cold start it does not even begin a body scan.
//!
//! It is meant to run unattended:
//!   - it refuses to start if the chair is already on (someone may be using it), and stops
//!     for good, sending the chair nothing more, if a pinch sensor triggers, a program ends
//!     early (the remote was used) or the chair is found on when it should be off;
//!   - stopping it from outside (SIGTERM, as `systemctl stop` sends) switches the chair off
//!     on the way out;
//!   - it rides out a restart of the server (waits for it, signs in again, records the rest
//!     of the program and repeats that program at the end);
//!   - a program that never got past the scan, stopped advancing, or whose recording does
//!     not show it running for its full length is repeated once at the end.
//!
//! Everything the run does to the chair goes through [`Chair`], so the tests drive the same
//! code with a simulated chair and clock.

use imperial_protocol::{auto_program_name, AppSnapshot, BleConnectionState, ChairCommand, ClientAction};
use std::path::{Path, PathBuf};

/// The programs recorded when none are named.
pub const PROGRAMS: [u8; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
/// What the chair's timer key accepts, in minutes.
pub const TIMERS: [u8; 5] = [10, 15, 20, 25, 30];
/// After power off: the chair returns upright and the motors rest.
const REST_BETWEEN_S: f64 = 90.0;
/// A running program whose timer has not moved for this long is stuck.
const STALL_S: f64 = 180.0;
/// Give up on a program after this long without the Bluetooth link.
const LINK_LOST_S: f64 = 300.0;
/// With nobody in the chair the scan times out after about 110 s.
const SCAN_LIMIT_S: f64 = 330.0;

/// Why a run stops before its plan is done.
#[derive(Debug, Clone, PartialEq)]
pub enum Stop {
    /// Stop the whole run. `hands_off`: send the chair nothing more, not even power off
    /// (a pinch sensor triggered, or someone else is using the chair).
    Abort { why: String, hands_off: bool },
    /// Stopped from outside (SIGTERM or Ctrl-C): switch the chair off and leave.
    Outside,
}

pub type Res<T> = Result<T, Stop>;

fn abort<T>(why: impl Into<String>) -> Res<T> {
    Err(Stop::Abort { why: why.into(), hands_off: false })
}

fn hands_off<T>(why: impl Into<String>) -> Res<T> {
    Err(Stop::Abort { why: why.into(), hands_off: true })
}

/// What the run reads from one snapshot of the server.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    /// The server has its Bluetooth link to the chair.
    pub connected: bool,
    /// Status frames received over this link so far.
    pub rx_frames: u64,
    pub powered_on: bool,
    /// 0 standby, 1 resetting (returning upright), 2 on, 3 running.
    pub running_state: u8,
    pub program: u8,
    pub paused: bool,
    pub scanning: u8,
    pub adjust_countdown: u8,
    pub remain_s: u16,
    pub elapsed_s: u16,
    pub pinch: bool,
    /// A recording is running on the server.
    pub recording: bool,
    /// A custom routine is running on the server.
    pub routine: bool,
    pub upper_track: u8,
    pub lower_track: u8,
    pub backrest: u8,
    pub legrest: u8,
}

impl From<&AppSnapshot> for View {
    fn from(s: &AppSnapshot) -> Self {
        let st = &s.status;
        View {
            connected: s.connection == BleConnectionState::Connected,
            rx_frames: s.link_quality.rx_frames,
            powered_on: st.powered_on,
            running_state: st.running_state,
            program: st.auto_program_id,
            paused: st.paused,
            scanning: st.shoulder_scanning,
            adjust_countdown: st.shoulder_adjust_countdown,
            remain_s: st.remain_seconds,
            elapsed_s: st.elapsed_seconds,
            pinch: st.pinch.any_triggered(),
            recording: s.capture_run.active,
            routine: s.routine_run.active,
            upper_track: st.mechs.upper_track,
            lower_track: st.mechs.lower_track,
            backrest: st.mechs.backrest,
            legrest: st.mechs.legrest,
        }
    }
}

/// What the run needs from the outside world. The real one talks to imperial-server; the
/// tests use a simulated chair with its own clock.
pub trait Chair {
    /// The server's current state. Waits out a server restart; `Err` once it gives up.
    fn view(&mut self) -> Res<View>;
    /// Do something on the server or chair. A refusal is logged, not an error: every step
    /// that matters is checked against the next [`View`].
    fn act(&mut self, action: ClientAction) -> Res<()>;
    /// Seconds on a clock that only moves forward.
    fn now(&self) -> f64;
    fn sleep(&mut self, secs: f64) -> Res<()>;
    fn log(&mut self, msg: &str);
}

/// One program's outcome.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub ok: bool,
    pub note: String,
}

fn send(c: &mut impl Chair, command: ChairCommand) -> Res<()> {
    c.act(ClientAction::SendCommand { command })?;
    c.sleep(0.45)
}

fn check_pinch(v: &View) -> Res<()> {
    if v.pinch {
        return hands_off("a pinch sensor triggered");
    }
    Ok(())
}

/// The server connected to the chair, with frames arriving.
pub fn wait_connected(c: &mut impl Chair, wait_s: f64) -> Res<View> {
    let t0 = c.now();
    loop {
        let v = c.view()?;
        if v.connected && v.rx_frames > 3 {
            return Ok(v);
        }
        if c.now() - t0 >= wait_s {
            return abort("the server did not get its Bluetooth link to the chair back");
        }
        c.sleep(3.0)?;
    }
}

/// The chair connected and fully off. After a power-off it reports state 1 while it returns
/// upright, which is waited for; state 2 or 3 means someone switched it on.
pub fn wait_off(c: &mut impl Chair, wait_s: f64) -> Res<View> {
    let t0 = c.now();
    loop {
        let v = wait_connected(c, 600.0)?;
        if !v.powered_on {
            return Ok(v);
        }
        check_pinch(&v)?;
        if v.running_state >= 2 {
            return hands_off("the chair is on although this run left it off: someone may be using it");
        }
        if c.now() - t0 > wait_s {
            return abort(format!("the chair did not finish switching off within {wait_s:.0} s"));
        }
        c.sleep(3.0)?;
    }
}

/// Body scan: nobody is in the chair, so it times out after about 110 s. The adjust prompt
/// that follows is skipped. True once the program itself is running.
pub fn wait_scan(c: &mut impl Chair, pid: u8) -> Res<bool> {
    let t0 = c.now();
    let mut last_skip = f64::NEG_INFINITY;
    while c.now() - t0 < SCAN_LIMIT_S {
        let v = c.view()?;
        check_pinch(&v)?;
        let wall = c.now() - t0;
        // The countdown byte reads 10 from power-on and through the scan, so this presses
        // the skip key every 8 s all along; the chair ignores it until the prompt is up.
        if v.adjust_countdown > 0 && wall >= 6.0 && c.now() - last_skip >= 8.0 {
            send(c, ChairCommand::SkipShoulderAdjust)?;
            last_skip = c.now();
        }
        if wall >= 6.0 && v.running_state >= 2 && !v.paused && v.scanning == 0 && v.adjust_countdown == 0 && v.program == pid {
            return Ok(true);
        }
        if wall >= 20.0 && !v.powered_on {
            return Ok(false);
        }
        c.sleep(1.0)?;
    }
    Ok(false)
}

/// Watch the program until the chair ends it. Returns what went wrong, or `None`.
pub fn follow(c: &mut impl Chair, pid: u8, minutes: u8) -> Res<Option<String>> {
    let limit = c.now() + minutes as f64 * 60.0 + 300.0;
    let mut gone_since: Option<f64> = None;
    let mut lost_since: Option<f64> = None;
    let mut trouble: Option<String> = None;
    let mut last_remain: Option<u16> = None;
    let mut last_tick = c.now();
    let mut last_note = c.now();
    loop {
        if c.now() >= limit {
            return Ok(trouble.or(Some("still running 5 min past its time".into())));
        }
        c.sleep(2.0)?;
        let v = c.view()?;
        let now = c.now();
        if !v.connected {
            // The server reconnects by itself; the status shown meanwhile is stale.
            let since = *lost_since.get_or_insert(now);
            if now - since > LINK_LOST_S {
                return Ok(Some(format!("the Bluetooth link was gone for {LINK_LOST_S:.0} s")));
            }
            last_tick = now;
            continue;
        }
        lost_since = None;
        check_pinch(&v)?;
        if !v.recording {
            // The server restarted under us: record what is left, and do this program again later.
            if trouble.is_none() {
                c.log("   the recording stopped (server restart?); recording the rest and repeating this program later");
            }
            trouble = Some("interrupted by a server restart".into());
            if v.powered_on {
                c.act(ClientAction::SetReadOnly { read_only: false })?;
                c.act(ClientAction::StartPassiveCapture)?;
            }
        }
        let running = v.powered_on && v.running_state >= 2 && v.program == pid;
        if running {
            gone_since = None;
            if last_remain != Some(v.remain_s) {
                last_remain = Some(v.remain_s);
                last_tick = now;
            } else if last_remain == Some(0) && now - last_tick > 20.0 {
                return Ok(trouble); // time is up; the chair just has not said so
            } else if now - last_tick > STALL_S {
                return Ok(Some(format!("the timer stopped at {} s left", v.remain_s)));
            }
        } else {
            let since = *gone_since.get_or_insert(now);
            if now - since >= 12.0 {
                if let (Some(left), None) = (last_remain, &trouble) {
                    if left > 30 {
                        // Nothing in this run ends a program early; the remote does.
                        return hands_off(format!("the program ended with {left} s left: someone may be at the chair"));
                    }
                }
                return Ok(trouble);
            }
        }
        if now - last_note >= 300.0 {
            last_note = now;
            c.log(&format!(
                "   ... {}:{:02} left, upper {} lower {} back {} legs {}",
                v.remain_s / 60,
                v.remain_s % 60,
                v.upper_track,
                v.lower_track,
                v.backrest,
                v.legrest
            ));
        }
    }
}

/// One program from a cold start, as far as the chair goes: returns what went wrong, or
/// `None`. The recording it made is judged afterwards from the saved file.
pub fn run_on_chair(c: &mut impl Chair, pid: u8, minutes: u8) -> Res<Option<String>> {
    let v = wait_off(c, 300.0)?;
    if v.recording || v.routine {
        return abort("a recording or routine is already running");
    }

    c.act(ClientAction::SetReadOnly { read_only: false })?;
    c.act(ClientAction::StartPassiveCapture)?;
    c.sleep(1.0)?;
    send(c, ChairCommand::Power { on: true })?;
    c.sleep(6.0)?;
    send(c, ChairCommand::AutoProgram { program_id: pid })?;
    send(c, ChairCommand::SessionTimer { minutes })?;

    let t0 = c.now();
    let scanned = wait_scan(c, pid)?;
    let v = c.view()?;
    c.log(&format!(
        "   scan {} after {:.0} s; remaining {} s, elapsed {} s",
        if scanned { "done" } else { "NOT finished" },
        c.now() - t0,
        v.remain_s,
        v.elapsed_s
    ));
    let trouble = if scanned {
        // The timer key is taken during the scan; press it again only if it did not stick.
        if (v.remain_s as u32) < minutes as u32 * 60 - 60 {
            send(c, ChairCommand::SessionTimer { minutes })?;
        }
        let trouble = follow(c, pid, minutes)?;
        if let Some(t) = &trouble {
            c.log(&format!("   {t}"));
        }
        trouble
    } else {
        Some("the program never got past the body scan".into())
    };

    c.act(ClientAction::StopCapture)?;
    c.sleep(1.5)?;
    // State 1 is the chair already switching off by itself; only a chair still on gets the key.
    if c.view()?.running_state >= 2 {
        send(c, ChairCommand::Power { on: false })?;
    }
    c.act(ClientAction::SetReadOnly { read_only: true })?;
    Ok(trouble)
}

/// Leave things tidy however the run ended: chair off (unless told to keep hands off),
/// recording stopped, app read-only again. Never fails; says what it could not do.
pub fn tidy_up(c: &mut impl Chair, hands_off: bool) {
    let result: Res<()> = (|| {
        let v = c.view()?;
        if v.running_state >= 2 && !hands_off && !v.pinch {
            c.act(ClientAction::SetReadOnly { read_only: false })?;
            c.act(ClientAction::SendCommand { command: ChairCommand::Power { on: false } })?;
        }
        c.act(ClientAction::StopCapture)?;
        c.act(ClientAction::SetReadOnly { read_only: true })
    })();
    if let Err(e) = result {
        c.log(&format!("could not tidy up: {e:?}"));
    }
}

// ---- judging a saved recording ---------------------------------------------------------

/// What a recording shows of the program really running.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// Minutes the program ran; gaps over 10 s are holes and do not count.
    pub ran_min: f64,
    /// Median time between frames.
    pub gap_ms: u64,
    pub longest_gap_s: f64,
    /// Distinct track positions of the two mechs.
    pub positions: usize,
}

/// `[(t_ms, 128 bytes)]` from a saved recording's `raw_frames`.
///
/// After the server has reconnected to the chair within one process it receives every
/// notification twice (seen 2026-12-01: identical frames 0-1 ms apart from the reconnect
/// on). The chair answers one poll with one frame and polls are 150 ms apart, so an
/// identical frame within 30 ms is such a copy and is dropped here.
pub fn frames_of(recording: &serde_json::Value) -> Vec<(u64, Vec<u8>)> {
    let mut out: Vec<(u64, Vec<u8>)> = Vec::new();
    for f in recording["raw_frames"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let (Some(t), Some(hex)) = (f[0].as_u64(), f[1].as_str()) else { continue };
        if hex.len() != 256 {
            continue;
        }
        let Some(bytes) = (0..128).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()).collect::<Option<Vec<u8>>>() else {
            continue;
        };
        if let Some((pt, pb)) = out.last() {
            if t.saturating_sub(*pt) < 30 && *pb == bytes {
                continue;
            }
        }
        out.push((t, bytes));
    }
    out
}

pub fn load_frames(path: &Path) -> Vec<(u64, Vec<u8>)> {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .map(|v| frames_of(&v))
        .unwrap_or_default()
}

/// Only frames in which the chair reports this program in massage with the scan behind it
/// count (byte 16 the program, byte 24 state 3, byte 26 bits 0-2 = 7, byte 27 bits 0-2 = 0,
/// byte 6 = 0; see docs/status-frame.md), so a chair that sat idle or never left the scan
/// measures as nothing.
pub fn measure(frames: &[(u64, Vec<u8>)], pid: u8) -> Measured {
    let live: Vec<&(u64, Vec<u8>)> = frames
        .iter()
        .filter(|(_, d)| d[16] == pid && d[24] & 0x0F == 3 && d[26] & 7 == 7 && d[27] & 7 == 0 && d[6] == 0)
        .collect();
    if live.len() < 10 {
        return Measured { ran_min: 0.0, gap_ms: 0, longest_gap_s: 0.0, positions: 0 };
    }
    let mut gaps: Vec<u64> = live.windows(2).map(|w| w[1].0.saturating_sub(w[0].0)).collect();
    let ran_ms: u64 = gaps.iter().filter(|g| **g <= 10_000).sum();
    let longest = *gaps.iter().max().unwrap_or(&0);
    gaps.sort_unstable();
    let distinct = |i: usize| live.iter().map(|(_, d)| d[i]).collect::<std::collections::BTreeSet<u8>>().len();
    Measured {
        ran_min: ran_ms as f64 / 60_000.0,
        gap_ms: gaps[gaps.len() / 2],
        longest_gap_s: longest as f64 / 1000.0,
        positions: distinct(8) + distinct(9),
    }
}

/// Whether a recording is good, and a line about it. `trouble` is what went wrong while it
/// ran, if anything.
pub fn judge(name: &str, m: &Measured, minutes: u8, trouble: Option<&str>) -> Outcome {
    let want = minutes.saturating_sub(4);
    let mut problems: Vec<String> = trouble.map(String::from).into_iter().collect();
    if m.ran_min < want as f64 {
        problems.push(format!("shorter than the {want} min wanted"));
    }
    if m.gap_ms == 0 || m.gap_ms > 300 {
        problems.push("not at full rate".into());
    }
    if m.longest_gap_s > 60.0 {
        problems.push("has a hole".into());
    }
    if m.positions < 20 {
        problems.push("the mechs hardly moved".into());
    }
    let mut note = format!(
        "{name}: ran {:.1} min, a frame every {} ms, longest gap {:.1} s, {} mech positions",
        m.ran_min, m.gap_ms, m.longest_gap_s, m.positions
    );
    if !problems.is_empty() {
        note.push_str("; ");
        note.push_str(&problems.join(", "));
    }
    Outcome { ok: problems.is_empty(), note }
}

/// The newest saved recording of this program started at or after `since_s` (epoch seconds,
/// which is what the file names carry: `auto-<program>-<started>.json`).
pub fn recording_for(captures: &Path, pid: u8, since_s: u64) -> Option<PathBuf> {
    let prefix = format!("auto-{pid}-");
    let mut best: Option<(u64, PathBuf)> = None;
    for entry in std::fs::read_dir(captures).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(started) = name.strip_prefix(&prefix).and_then(|r| r.strip_suffix(".json")).and_then(|s| s.parse::<u64>().ok()) else {
            continue;
        };
        if started + 5 >= since_s && best.as_ref().map_or(true, |(b, _)| started > *b) {
            best = Some((started, entry.path()));
        }
    }
    best.map(|(_, p)| p)
}

/// Find the recording a program left, keep a copy, and judge it.
pub fn check_recording(captures: &Path, keep: &Path, pid: u8, since_s: u64, minutes: u8, trouble: Option<&str>) -> Outcome {
    let Some(path) = recording_for(captures, pid, since_s) else {
        let mut note = String::from("no recording was saved");
        if let Some(t) = trouble {
            note.push_str(&format!("; {t}"));
        }
        return Outcome { ok: false, note };
    };
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut out = judge(&name, &measure(&load_frames(&path), pid), minutes, trouble);
    if let Err(e) = std::fs::create_dir_all(keep).and_then(|_| std::fs::copy(&path, keep.join(&name)).map(|_| ())) {
        out.note.push_str(&format!("; no copy kept ({e})"));
    }
    out
}

// ---- the whole run ----------------------------------------------------------------------

pub struct Plan {
    pub programs: Vec<u8>,
    pub minutes: u8,
    /// Where the server saves its recordings.
    pub captures: PathBuf,
    /// Where copies of this run's recordings are kept.
    pub keep: PathBuf,
}

impl Plan {
    /// Checks the programs and timer; the message says what is wrong.
    pub fn check(&self) -> Result<(), String> {
        if !TIMERS.contains(&self.minutes) {
            return Err(format!("the chair's timer takes {TIMERS:?} minutes"));
        }
        let unknown: Vec<u8> = self.programs.iter().copied().filter(|p| !PROGRAMS.contains(p)).collect();
        if !unknown.is_empty() {
            return Err(format!("not recorded by this tool: {unknown:?} (Demo, 199, does not massage an empty chair)"));
        }
        Ok(())
    }

    pub fn estimate_min(&self) -> u32 {
        self.programs.len() as u32 * (self.minutes as u32 + 4)
    }
}

/// Say what would be done and how the chair looks. Returns the view, or why not to start.
pub fn preflight(c: &mut impl Chair, plan: &Plan, wait_for_link: bool) -> Res<View> {
    // The server may be restarting at the moment this starts: wait for it.
    let v = if wait_for_link { wait_connected(c, 600.0)? } else { c.view()? };
    let names: Vec<String> = plan.programs.iter().map(|p| auto_program_name(*p)).collect();
    let est = plan.estimate_min();
    c.log(&format!("plan: {}, {} min each, about {} h {:02} min", names.join(", "), plan.minutes, est / 60, est % 60));
    c.log(&format!(
        "chair: {}, powered {}, recording {}, routine {}, pose {}/{}",
        if v.connected { "connected" } else { "NOT connected" },
        v.powered_on,
        v.recording,
        v.routine,
        v.backrest,
        v.legrest
    ));
    Ok(v)
}

/// Run the plan. `epoch_s` reads the wall clock (the recordings' file names carry it).
/// Returns each program's outcome, in plan order, for the summary.
pub fn run(c: &mut impl Chair, plan: &Plan, epoch_s: &dyn Fn() -> u64) -> Vec<(u8, Outcome)> {
    let mut results: Vec<(u8, Outcome)> = Vec::new();
    let mut stopped: Option<Stop> = None;
    let mut again: Vec<u8> = Vec::new();
    'rounds: for round in 1..=2 {
        let queue = if round == 1 { plan.programs.clone() } else { again.clone() };
        for pid in queue {
            c.log(&format!("== {} (program {pid}){}", auto_program_name(pid), if round == 2 { " again" } else { "" }));
            let since_s = epoch_s();
            let step = run_on_chair(c, pid, plan.minutes).and_then(|trouble| {
                let out = check_recording(&plan.captures, &plan.keep, pid, since_s, plan.minutes, trouble.as_deref());
                c.log(&format!("   {}: {}", if out.ok { "ok" } else { "NOT GOOD" }, out.note));
                c.log(&format!("   resting {REST_BETWEEN_S:.0} s"));
                c.sleep(REST_BETWEEN_S).map(|_| out)
            });
            match step {
                Ok(out) => {
                    if !out.ok && round == 1 {
                        again.push(pid);
                    }
                    results.retain(|(p, _)| *p != pid);
                    results.push((pid, out));
                }
                Err(stop) => {
                    stopped = Some(stop);
                    break 'rounds;
                }
            }
        }
    }
    let hands_off = match &stopped {
        Some(Stop::Abort { why, hands_off }) => {
            c.log(&format!("STOPPED: {why}{}", if *hands_off { " (sending the chair nothing more)" } else { "" }));
            *hands_off
        }
        Some(Stop::Outside) => {
            c.log("STOPPED from outside");
            false
        }
        None => false,
    };
    tidy_up(c, hands_off);
    c.log("summary:");
    let mut summary = Vec::new();
    for pid in &plan.programs {
        let out = results
            .iter()
            .find(|(p, _)| p == pid)
            .map(|(_, o)| o.clone())
            .unwrap_or(Outcome { ok: false, note: "not run".into() });
        c.log(&format!("   {:16} {} {}", auto_program_name(*pid), if out.ok { "ok   " } else { "CHECK" }, out.note));
        summary.push((*pid, out));
    }
    c.log(&format!("copies of the recordings: {}", plan.keep.display()));
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chair that follows a script: `script(t, &mut view)` adjusts the default view of a
    /// program 3 run that started at t = 0 with a 30 minute timer.
    struct Scripted<F: Fn(f64, &mut View)> {
        t: f64,
        script: F,
        acts: Vec<String>,
        logs: Vec<String>,
    }

    impl<F: Fn(f64, &mut View)> Chair for Scripted<F> {
        fn view(&mut self) -> Res<View> {
            let mut v = View {
                connected: true,
                rx_frames: 100,
                powered_on: true,
                running_state: 3,
                program: 3,
                remain_s: (1800.0 - self.t).max(0.0) as u16,
                elapsed_s: self.t as u16,
                recording: true,
                ..View::default()
            };
            (self.script)(self.t, &mut v);
            Ok(v)
        }
        fn act(&mut self, action: ClientAction) -> Res<()> {
            self.acts.push(serde_json::to_string(&action).unwrap());
            Ok(())
        }
        fn now(&self) -> f64 {
            self.t
        }
        fn sleep(&mut self, secs: f64) -> Res<()> {
            self.t += secs;
            Ok(())
        }
        fn log(&mut self, msg: &str) {
            self.logs.push(msg.to_string());
        }
    }

    fn followed(script: impl Fn(f64, &mut View)) -> (f64, Res<Option<String>>, Vec<String>) {
        let mut c = Scripted { t: 0.0, script, acts: vec![], logs: vec![] };
        let r = follow(&mut c, 3, 30);
        (c.t, r, c.acts)
    }

    fn off(v: &mut View) {
        v.powered_on = false;
        v.running_state = 0;
        v.program = 0;
        v.remain_s = 0;
    }

    #[test]
    fn a_program_that_ends_by_itself_is_fine_however_the_chair_reports_it() {
        // Switches off outright.
        let (t, r, _) = followed(|t, v| if t >= 1800.0 { off(v) });
        assert_eq!(r, Ok(None));
        assert!((1810.0..1820.0).contains(&t), "{t}");
        // Goes to "resetting" first (what the chair did in the Dec 1 trial).
        let (_, r, _) = followed(|t, v| {
            if t >= 1800.0 {
                v.running_state = 1;
                v.program = 0;
            }
        });
        assert_eq!(r, Ok(None));
        // Back to standby with the program cleared.
        let (_, r, _) = followed(|t, v| {
            if t >= 1800.0 {
                v.running_state = 2;
                v.program = 0;
                v.remain_s = 120;
            }
        });
        assert_eq!(r, Ok(None));
        // Keeps reporting the program with 0 s left.
        let (t, r, _) = followed(|_, _| {});
        assert_eq!(r, Ok(None));
        assert!(t < 1830.0, "{t}");
    }

    #[test]
    fn a_frozen_timer_is_cut_short() {
        // What Demo does: on, program selected, timer not counting.
        let (t, r, _) = followed(|_, v| v.remain_s = 600);
        assert_eq!(r, Ok(Some("the timer stopped at 600 s left".into())));
        assert!(t < 200.0, "{t}");
    }

    #[test]
    fn a_short_link_loss_is_ridden_out_and_a_long_one_ends_the_program() {
        let (_, r, _) = followed(|t, v| {
            if (500.0..540.0).contains(&t) {
                v.connected = false;
                v.remain_s = 1300; // stale
            }
            if t >= 1800.0 {
                off(v)
            }
        });
        assert_eq!(r, Ok(None));
        let (t, r, _) = followed(|t, v| v.connected = t < 500.0);
        assert_eq!(r, Ok(Some("the Bluetooth link was gone for 300 s".into())));
        assert!(t < 810.0, "{t}");
    }

    #[test]
    fn a_server_restart_restarts_the_recording_and_marks_the_program() {
        let (_, r, acts) = followed(|t, v| {
            v.recording = !(700.0..702.0).contains(&t);
            if t >= 1800.0 {
                off(v)
            }
        });
        assert_eq!(r, Ok(Some("interrupted by a server restart".into())));
        assert_eq!(acts, vec![r#"{"action":"set_read_only","read_only":false}"#, r#"{"action":"start_passive_capture"}"#]);
    }

    #[test]
    fn a_pinch_or_the_remote_stops_the_run_with_hands_off() {
        let (t, r, _) = followed(|t, v| v.pinch = t >= 300.0);
        assert_eq!(r, Err(Stop::Abort { why: "a pinch sensor triggered".into(), hands_off: true }));
        assert!(t <= 302.0);
        // Someone picks another program on the remote.
        let (_, r, _) = followed(|t, v| {
            if t >= 400.0 {
                v.program = 5
            }
        });
        assert!(matches!(&r, Err(Stop::Abort { why, hands_off: true }) if why.contains("someone may be at the chair")), "{r:?}");
        // Someone switches it off early.
        let (_, r, _) = followed(|t, v| {
            if t >= 400.0 {
                off(v)
            }
        });
        assert!(matches!(r, Err(Stop::Abort { hands_off: true, .. })));
    }

    #[test]
    fn a_program_that_never_ends_is_stopped_five_minutes_late() {
        let (t, r, _) = followed(|t, v| v.remain_s = 1800 - (t as u16 % 1700));
        assert_eq!(r, Ok(Some("still running 5 min past its time".into())));
        assert!((2100.0..2110.0).contains(&t), "{t}");
    }

    /// A chair that reacts to what it is sent, timed like the real one on 2026-12-01: 105 s
    /// scan, adjust prompt until the skip key, the program for the timer's length, then
    /// "resetting" for 25 s and off.
    struct Reactive {
        t: f64,
        on_at: Option<f64>,
        program: u8,
        program_at: f64,
        timer_min: u8,
        skipped_at: Option<f64>,
        off_at: Option<f64>,
        recording: bool,
        read_only: bool,
        /// Programs that never start a scan and sit idle (what Demo does).
        idle_programs: Vec<u8>,
        /// Programs that do that the first time they are started only.
        idle_once: Vec<u8>,
        idle_now: bool,
        /// Where the "server" saves a recording when one is stopped, and the wall clock
        /// its file names carry (shared with the run under test).
        captures: Option<PathBuf>,
        epoch: std::rc::Rc<std::cell::Cell<u64>>,
        rec_started: u64,
        rec_program: u8,
        /// From this time on every sleep is cut short by a stop from outside.
        outside_at: Option<f64>,
        pinch_at: Option<f64>,
        sent: Vec<String>,
        logs: Vec<String>,
    }

    impl Reactive {
        fn new() -> Self {
            Reactive {
                t: 0.0,
                on_at: None,
                program: 0,
                program_at: 0.0,
                timer_min: 10,
                skipped_at: None,
                off_at: None,
                recording: false,
                read_only: true,
                idle_programs: vec![],
                idle_once: vec![],
                idle_now: false,
                captures: None,
                epoch: Default::default(),
                rec_started: 0,
                rec_program: 0,
                outside_at: None,
                pinch_at: None,
                sent: vec![],
                logs: vec![],
            }
        }
        fn program_end(&self) -> Option<f64> {
            self.skipped_at.map(|s| s + self.timer_min as f64 * 60.0)
        }
        fn state(&self) -> View {
            let mut v = View { connected: true, rx_frames: 100, recording: self.recording, adjust_countdown: 10, ..View::default() };
            if let Some(off) = self.off_at {
                if self.t - off < 25.0 {
                    v.powered_on = true;
                    v.running_state = 1;
                }
                return v;
            }
            let Some(on) = self.on_at else { return v };
            v.powered_on = true;
            v.running_state = 2;
            v.remain_s = (120.0 - (self.t - on)).max(0.0) as u16;
            if self.program == 0 {
                return v;
            }
            v.running_state = 3;
            v.program = self.program;
            v.remain_s = self.timer_min as u16 * 60;
            let in_program = self.t - self.program_at;
            v.elapsed_s = in_program as u16;
            if self.idle_now {
                v.elapsed_s %= 60;
                return v;
            }
            match self.skipped_at {
                None if in_program < 105.0 => v.scanning = 1,
                None => {
                    v.scanning = 2;
                    v.adjust_countdown = (10.0 - (in_program - 105.0)).max(1.0) as u8;
                }
                Some(s) => {
                    v.adjust_countdown = 0;
                    v.remain_s = (self.timer_min as f64 * 60.0 - (self.t - s)).max(0.0) as u16;
                }
            }
            v
        }
        /// What the server would have saved: a frame every 180 ms for as long as the
        /// program really ran while the recording was on.
        fn save_recording(&self) {
            let Some(dir) = &self.captures else { return };
            let hex = |d: &[u8]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let ran_ms = match (self.skipped_at, self.idle_now) {
                (Some(s), false) => ((self.t.min(s + self.timer_min as f64 * 60.0) - s) * 1000.0) as u64,
                _ => 0,
            };
            let raw: Vec<serde_json::Value> =
                (0..ran_ms / 180).map(|i| serde_json::json!([i * 180, hex(&frame(self.rec_program, 70 + (i / 20 % 150) as u8, (i / 30 % 100) as u8))])).collect();
            std::fs::create_dir_all(dir).unwrap();
            let name = format!("auto-{}-{}.json", self.rec_program, self.rec_started);
            std::fs::write(dir.join(name), serde_json::json!({ "raw_frames": raw }).to_string()).unwrap();
        }
    }

    impl Chair for Reactive {
        fn view(&mut self) -> Res<View> {
            let mut v = self.state();
            v.pinch = self.pinch_at.is_some_and(|at| self.t >= at);
            Ok(v)
        }
        fn act(&mut self, action: ClientAction) -> Res<()> {
            match &action {
                ClientAction::SetReadOnly { read_only } => self.read_only = *read_only,
                ClientAction::StartPassiveCapture => {
                    self.recording = true;
                    self.rec_started = self.epoch.get();
                    self.rec_program = 0;
                }
                ClientAction::StopCapture => {
                    if self.recording && self.rec_program != 0 {
                        self.save_recording();
                    }
                    self.recording = false;
                }
                ClientAction::SendCommand { command } => {
                    assert!(!self.read_only, "command sent while the app was read-only: {command:?}");
                    self.sent.push(format!("{:.0} {}", self.t, serde_json::to_string(command).unwrap()));
                    match command {
                        ChairCommand::Power { on: true } => {
                            self.on_at = Some(self.t);
                            self.off_at = None;
                            self.program = 0;
                            self.skipped_at = None;
                        }
                        ChairCommand::Power { on: false } => {
                            if self.on_at.take().is_some() {
                                self.off_at = Some(self.t);
                            }
                        }
                        ChairCommand::AutoProgram { program_id } => {
                            self.program = *program_id;
                            self.program_at = self.t;
                            self.rec_program = *program_id;
                            let once = self.idle_once.iter().position(|p| p == program_id).map(|i| self.idle_once.remove(i));
                            self.idle_now = once.is_some() || self.idle_programs.contains(program_id);
                        }
                        ChairCommand::SessionTimer { minutes } => self.timer_min = *minutes,
                        ChairCommand::SkipShoulderAdjust => {
                            let prompt_up = self.program != 0 && !self.idle_now && self.t - self.program_at >= 105.0;
                            if prompt_up && self.skipped_at.is_none() {
                                self.skipped_at = Some(self.t);
                            }
                        }
                        other => panic!("unexpected command {other:?}"),
                    }
                }
                other => panic!("unexpected action {other:?}"),
            }
            Ok(())
        }
        fn now(&self) -> f64 {
            self.t
        }
        fn sleep(&mut self, secs: f64) -> Res<()> {
            if self.outside_at.is_some_and(|at| self.t >= at) {
                return Err(Stop::Outside);
            }
            self.t += secs;
            self.epoch.set(1_800_000_000 + self.t as u64);
            // The chair ends the program itself when the timer runs out.
            if let (Some(end), Some(_)) = (self.program_end(), self.on_at) {
                if self.t >= end {
                    self.on_at = None;
                    self.off_at = Some(end);
                }
            }
            Ok(())
        }
        fn log(&mut self, msg: &str) {
            self.logs.push(msg.to_string());
        }
    }

    #[test]
    fn one_program_from_a_cold_start() {
        let mut c = Reactive::new();
        let trouble = run_on_chair(&mut c, 3, 30).unwrap();
        assert_eq!(trouble, None, "{:?}", c.logs);
        // Power on, the program, the timer, skip presses through the scan, and no power-off
        // key: the chair switched itself off.
        assert_eq!(c.sent[0], r#"1 {"type":"power","on":true}"#);
        assert_eq!(c.sent[1], r#"7 {"type":"auto_program","program_id":3}"#);
        assert_eq!(c.sent[2], r#"8 {"type":"session_timer","minutes":30}"#);
        assert!(c.sent[3..].iter().all(|s| s.ends_with(r#"{"type":"skip_shoulder_adjust"}"#)), "{:?}", c.sent);
        assert!(!c.recording && c.read_only);
        // About two minutes of scan, thirty of program, and a little slack.
        assert!((1900.0..1960.0).contains(&c.t), "{}", c.t);
        assert!(c.logs[0].starts_with("   scan done after 1"), "{:?}", c.logs);
        // The next program waits for the chair to finish returning upright.
        let t = c.t;
        let trouble = run_on_chair(&mut c, 4, 10).unwrap();
        assert_eq!(trouble, None);
        assert!(c.t - t > 600.0);
    }

    #[test]
    fn a_program_that_sits_idle_is_given_up_after_the_scan_time() {
        let mut c = Reactive::new();
        c.idle_programs = vec![3];
        let trouble = run_on_chair(&mut c, 3, 30).unwrap();
        assert_eq!(trouble.as_deref(), Some("the program never got past the body scan"));
        assert!(c.t < 360.0, "{}", c.t);
        // It was still on, so it is switched off.
        assert!(c.sent.last().unwrap().ends_with(r#"{"type":"power","on":false}"#), "{:?}", c.sent);
        assert!(!c.recording && c.read_only);
    }

    #[test]
    fn a_chair_found_on_is_left_alone() {
        let mut c = Reactive::new();
        c.on_at = Some(0.0);
        let r = run_on_chair(&mut c, 3, 30);
        assert!(matches!(r, Err(Stop::Abort { hands_off: true, .. })), "{r:?}");
        assert!(c.sent.is_empty());
        tidy_up(&mut c, true);
        assert!(c.sent.is_empty());
    }

    // ---- the whole run ----

    /// A simulated chair that saves recordings, the plan for `programs` on a 10 minute
    /// timer, and the wall clock they share.
    fn rig(programs: &[u8], tag: &str) -> (Reactive, Plan, std::rc::Rc<std::cell::Cell<u64>>) {
        let dir = std::env::temp_dir().join(format!("imperial-probe-run-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut c = Reactive::new();
        c.captures = Some(dir.join("captures"));
        let epoch = c.epoch.clone();
        epoch.set(1_800_000_000);
        let plan = Plan { programs: programs.to_vec(), minutes: 10, captures: dir.join("captures"), keep: dir.join("keep") };
        (c, plan, epoch)
    }

    fn sent_count(c: &Reactive, what: &str) -> usize {
        c.sent.iter().filter(|s| s.ends_with(what)).count()
    }

    #[test]
    fn the_whole_run_records_each_program_and_rests_between() {
        let (mut c, plan, epoch) = rig(&[3, 4], "all");
        let summary = run(&mut c, &plan, &|| epoch.get());
        assert_eq!(summary.len(), 2);
        assert!(summary.iter().all(|(_, out)| out.ok), "{:#?}\n{:#?}", summary, c.logs);
        assert_eq!(summary.iter().map(|(p, _)| *p).collect::<Vec<_>>(), vec![3, 4]);
        // Each started once, from a cold start, and the chair ended both itself.
        assert_eq!(sent_count(&c, r#"{"type":"power","on":true}"#), 2);
        assert_eq!(sent_count(&c, r#"{"type":"power","on":false}"#), 0);
        assert!(!c.recording && c.read_only && c.on_at.is_none());
        assert_eq!(std::fs::read_dir(&plan.keep).unwrap().count(), 2);
        // Two programs of about 12 minutes each plus 90 s of rest after each.
        assert!((1600.0..1750.0).contains(&c.t), "{}", c.t);
        std::fs::remove_dir_all(plan.keep.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_program_that_fails_is_repeated_once_at_the_end() {
        // Program 3 sits idle the first time only: it is done again after program 4.
        let (mut c, plan, epoch) = rig(&[3, 4], "again");
        c.idle_once = vec![3];
        let summary = run(&mut c, &plan, &|| epoch.get());
        assert!(summary.iter().all(|(_, out)| out.ok), "{:#?}\n{:#?}", summary, c.logs);
        let starts: Vec<&String> = c.logs.iter().filter(|l| l.starts_with("== ")).collect();
        assert_eq!(starts, ["== Neck & Shoulder (program 3)", "== Extension (program 4)", "== Neck & Shoulder (program 3) again"]);
        assert!(c.logs.iter().any(|l| l.contains("NOT GOOD") && l.contains("the program never got past the body scan")), "{:#?}", c.logs);
        std::fs::remove_dir_all(plan.keep.parent().unwrap()).unwrap();

        // A program that fails every time is tried twice, not for ever.
        let (mut c, plan, epoch) = rig(&[3], "twice");
        c.idle_programs = vec![3];
        let summary = run(&mut c, &plan, &|| epoch.get());
        assert!(!summary[0].1.ok);
        assert_eq!(sent_count(&c, r#"{"type":"auto_program","program_id":3}"#), 2);
        assert!(!c.recording && c.read_only && c.on_at.is_none());
        std::fs::remove_dir_all(plan.keep.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_stop_from_outside_switches_the_chair_off() {
        let (mut c, plan, epoch) = rig(&[3, 4], "outside");
        c.outside_at = Some(400.0); // in the middle of program 3
        let summary = run(&mut c, &plan, &|| epoch.get());
        assert!(summary.iter().all(|(_, out)| !out.ok));
        assert!(c.sent.last().unwrap().ends_with(r#"{"type":"power","on":false}"#), "{:#?}", c.sent);
        assert!(!c.recording && c.read_only && c.on_at.is_none());
        assert!(c.logs.iter().any(|l| l == "STOPPED from outside"), "{:#?}", c.logs);
        // Program 4 was never started.
        assert_eq!(sent_count(&c, r#"{"type":"power","on":true}"#), 1);
        std::fs::remove_dir_all(plan.keep.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_pinch_stops_the_run_and_the_chair_is_sent_nothing_more() {
        let (mut c, plan, epoch) = rig(&[3, 4], "pinch");
        c.pinch_at = Some(400.0);
        let summary = run(&mut c, &plan, &|| epoch.get());
        assert!(summary.iter().all(|(_, out)| !out.ok));
        assert_eq!(sent_count(&c, r#"{"type":"power","on":false}"#), 0);
        assert!(c.on_at.is_some(), "the chair was left as it was");
        // The server side is still tidied: recording stopped, app read-only again.
        assert!(!c.recording && c.read_only);
        assert!(c.logs.iter().any(|l| l == "STOPPED: a pinch sensor triggered (sending the chair nothing more)"), "{:#?}", c.logs);
        assert_eq!(sent_count(&c, r#"{"type":"power","on":true}"#), 1);
        std::fs::remove_dir_all(plan.keep.parent().unwrap()).unwrap();
    }

    // ---- recordings ----

    /// A status frame of `pid` in massage after the scan, mechs at `up` / `low`.
    fn frame(pid: u8, up: u8, low: u8) -> Vec<u8> {
        let mut d = vec![0u8; 128];
        d[16] = pid;
        d[24] = 0x13;
        d[26] = 0x97;
        d[27] = 0x08;
        d[8] = up;
        d[9] = low;
        d
    }

    /// `minutes` of program 3 at a frame every `step_ms`, the mechs sweeping.
    fn recording(minutes: u64, step_ms: u64) -> Vec<(u64, Vec<u8>)> {
        (0..minutes * 60_000 / step_ms).map(|i| (i * step_ms, frame(3, 70 + (i / 20 % 150) as u8, (i / 30 % 100) as u8))).collect()
    }

    #[test]
    fn a_full_rate_recording_of_the_whole_program_passes() {
        let m = measure(&recording(30, 180), 3);
        assert!((29.9..30.1).contains(&m.ran_min) && m.gap_ms == 180 && m.positions > 100, "{m:?}");
        let out = judge("auto-3-1.json", &m, 30, None);
        assert!(out.ok, "{}", out.note);
        assert!(judge("x", &measure(&recording(10, 180), 3), 10, None).ok);
    }

    #[test]
    fn recordings_that_do_not_show_the_program_running_fail() {
        let why = |frames: &[(u64, Vec<u8>)], minutes| judge("x", &measure(frames, 3), minutes, None);
        // Cut at 20 minutes.
        let out = why(&recording(20, 180), 30);
        assert!(!out.ok && out.note.ends_with("shorter than the 26 min wanted"), "{}", out.note);
        // Coarse, like Nov 28.
        let out = why(&recording(30, 600), 30);
        assert!(!out.ok && out.note.ends_with("not at full rate"), "{}", out.note);
        // A 90 s hole.
        let holed: Vec<_> = recording(30, 180).into_iter().filter(|(t, _)| !(600_000..690_000).contains(t)).collect();
        let out = why(&holed, 30);
        assert!(!out.ok && out.note.ends_with("has a hole"), "{}", out.note);
        // The chair on with the program selected but never past the scan (Demo, Dec 1).
        let idle: Vec<_> = recording(30, 180)
            .into_iter()
            .map(|(t, mut d)| {
                d[26] = 0x90;
                d[27] = 0;
                d[6] = 10;
                (t, d)
            })
            .collect();
        let out = why(&idle, 30);
        assert!(!out.ok && out.note.contains("ran 0.0 min"), "{}", out.note);
        // Past the scan but parked (Demo, Nov 28).
        let parked: Vec<_> = (0..10_000u64).map(|i| (i * 180, frame(3, 98, 0))).collect();
        let out = why(&parked, 30);
        assert!(!out.ok && out.note.ends_with("the mechs hardly moved"), "{}", out.note);
        // Fine in itself, but the server restarted under it.
        let out = judge("x", &measure(&recording(30, 180), 3), 30, Some("interrupted by a server restart"));
        assert!(!out.ok && out.note.ends_with("interrupted by a server restart"), "{}", out.note);
    }

    #[test]
    fn frames_the_server_stored_twice_count_once() {
        let hex = |d: &[u8]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let raw: Vec<serde_json::Value> = recording(10, 180)
            .into_iter()
            .flat_map(|(t, d)| [serde_json::json!([t, hex(&d)]), serde_json::json!([t + 1, hex(&d)])])
            .collect();
        let frames = frames_of(&serde_json::json!({ "raw_frames": raw }));
        assert_eq!(frames.len(), 10 * 60_000 / 180);
        assert_eq!(measure(&frames, 3).gap_ms, 180);
        // A frame that really is unchanged 180 ms later stays.
        let still = serde_json::json!({ "raw_frames": [[0, hex(&frame(3, 1, 1))], [180, hex(&frame(3, 1, 1))]] });
        assert_eq!(frames_of(&still).len(), 2);
    }

    #[test]
    fn the_newest_recording_since_the_start_is_picked() {
        let dir = std::env::temp_dir().join(format!("imperial-probe-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["auto-3-1000.json", "auto-3-2000.json", "auto-3-2500.json", "auto-30-3000.json", "auto-3-x.json", "probe-3-9000.json"] {
            std::fs::write(dir.join(name), "{}").unwrap();
        }
        assert_eq!(recording_for(&dir, 3, 1900).unwrap().file_name().unwrap(), "auto-3-2500.json");
        assert_eq!(recording_for(&dir, 3, 2504).unwrap().file_name().unwrap(), "auto-3-2500.json");
        assert_eq!(recording_for(&dir, 3, 2600), None);
        let out = check_recording(&dir, &dir.join("keep"), 3, 1900, 30, None);
        assert!(!out.ok && out.note.starts_with("auto-3-2500.json: ran 0.0 min"), "{}", out.note);
        assert!(dir.join("keep/auto-3-2500.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_plan_refuses_demo_and_odd_timers() {
        let plan = |programs: Vec<u8>, minutes| Plan { programs, minutes, captures: PathBuf::new(), keep: PathBuf::new() };
        assert!(plan(PROGRAMS.to_vec(), 30).check().is_ok());
        assert_eq!(plan(PROGRAMS.to_vec(), 30).estimate_min(), 374);
        assert!(plan(vec![199], 30).check().unwrap_err().contains("Demo"));
        assert!(plan(vec![3], 12).check().is_err());
    }
}
