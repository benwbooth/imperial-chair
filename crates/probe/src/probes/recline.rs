//! How the recline keys behave on the chair, for recline replay (chair EMPTY and clear all
//! round: it reclines fully).
//!
//! Known before these probes: the legrest keys (0x2E20 up, 0x2E21 down, 0x2E22 stop) move
//! byte 11 at about 12 units/s. From upright, 4.5 s of the backrest recline key (0x2E11)
//! raised the legrest and ran a lead-in motor but did not move the backrest yet.
//!
//! [`keys`] finds out:
//!   P1  what the recline key does when held from upright until the backrest reaches its limit
//!   P2  what the upright key does from there
//!   P3  whether a key stops by itself at the limit (legrest up, no stop sent)
//!   P4  whether both actuators can be driven at once (backrest reclining, legrest lowering)
//!   P5  the same the other way (backrest rising, legrest rising)
//!   S*  the same keys inside a manual session, after the body scan
//!
//! [`coupling`] is the follow-up: the backrest keys carry the legrest along (recline raises
//! it, upright lowers it) unless a legrest key is held too. At idle:
//!   F1  recline key, then a legrest STOP: does the legrest hold?
//!   F2  upright key, then a legrest STOP
//!   F3  recline + legrest lower together, then a legrest STOP after 2 s with recline still
//!       held: does the legrest stay where it stopped, or start rising with the backrest?

use crate::chair::{hands_off, Chair, Res};
use crate::session::Session;
use imperial_protocol::{ActuatorAxis as Axis, ActuatorDirection as Dir, ChairCommand as Cmd, MassageTechnique};

const BACK: Axis = Axis::Backrest;
const LEGS: Axis = Axis::Footrest;
/// Backrest: 0x2E11 reclines, 0x2E10 brings it upright.
const RECLINE: Dir = Dir::DownOrRetract;
const UPRIGHT: Dir = Dir::UpOrExtend;
/// Legrest: 0x2E20 raises, 0x2E21 lowers.
const RAISE: Dir = Dir::UpOrExtend;
const LOWER: Dir = Dir::DownOrRetract;

/// Where the recline is and what its motors are doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pose {
    pub back: u8,
    pub legs: u8,
    pub back_dir: u8,
    pub legs_dir: u8,
    pub lead_in: bool,
}

fn pose<C: Chair>(s: &mut Session<C>) -> Res<Pose> {
    let st = s.status()?;
    if st.pinch.any_triggered() {
        return hands_off("a pinch sensor triggered");
    }
    let m = st.mechs;
    Ok(Pose { back: m.backrest, legs: m.legrest, back_dir: m.backrest_dir, legs_dir: m.legrest_dir, lead_in: m.recline_lead_in })
}

fn key<C: Chair>(s: &mut Session<C>, axis: Axis, direction: Dir) -> Res<()> {
    s.cmd_gap(Cmd::Actuator { axis, direction }, 0.15)
}

fn stop_all<C: Chair>(s: &mut Session<C>) -> Res<()> {
    key(s, BACK, Dir::Stop)?;
    key(s, LEGS, Dir::Stop)
}

/// How a key press is watched.
struct Watch<'a> {
    max_s: f64,
    /// Stop watching once the pose (backrest, legrest) satisfies this.
    done: &'a dyn Fn(u8, u8) -> bool,
    /// Stop watching once nothing has changed for this long.
    quiet_s: f64,
    send_stop: bool,
}

impl Watch<'_> {
    fn secs(max_s: f64) -> Self {
        Watch { max_s, done: &|_, _| false, quiet_s: 8.0, send_stop: true }
    }
}

/// Press `keys`, watch until done, quiet or out of time, and say where the chair went.
fn press<C: Chair>(s: &mut Session<C>, label: &str, keys: &[(Axis, Dir)], watch: Watch) -> Res<(Pose, Pose)> {
    s.mark(&format!("{label} start"))?;
    let start = pose(s)?;
    for (axis, direction) in keys {
        key(s, *axis, *direction)?;
    }
    let t0 = s.now();
    let (mut last_change, mut last, mut shown) = (t0, start, -1i64);
    let mut reason = "time limit".to_string();
    while s.now() - t0 < watch.max_s {
        s.sleep(0.25)?;
        let cur = pose(s)?;
        if cur != last {
            last_change = s.now();
            last = cur;
        }
        let sec = (s.now() - t0) as i64;
        if sec != shown {
            shown = sec;
            s.say(&format!("      {sec:3}s backrest {:3} dir {} | legrest {:3} dir {} | lead-in {}", cur.back, cur.back_dir, cur.legs, cur.legs_dir, cur.lead_in as u8));
        }
        if (watch.done)(cur.back, cur.legs) {
            reason = "target reached".into();
            break;
        }
        if s.now() - last_change > watch.quiet_s {
            reason = format!("nothing changed for {:.0} s", watch.quiet_s);
            break;
        }
    }
    let took = s.now() - t0;
    if watch.send_stop {
        stop_all(s)?;
    }
    s.sleep(1.5)?;
    let end = pose(s)?;
    s.mark(&format!("{label} end ({reason})"))?;
    s.say(&format!("   {label}: {}/{} -> {}/{} in {took:.1} s ({reason})", start.back, start.legs, end.back, end.legs));
    Ok((start, end))
}

/// The keys one at a time and in pairs; `short` keeps every move to a few seconds.
fn key_tests<C: Chair>(s: &mut Session<C>, p: &str, short: bool) -> Res<()> {
    if short {
        press(s, &format!("{p}1 backrest upright key 5 s"), &[(BACK, UPRIGHT)], Watch::secs(5.0))?;
        press(s, &format!("{p}2 backrest recline key 5 s"), &[(BACK, RECLINE)], Watch::secs(5.0))?;
        press(s, &format!("{p}3 legrest lower 4 s"), &[(LEGS, LOWER)], Watch::secs(4.0))?;
        press(s, &format!("{p}4 legrest raise 4 s"), &[(LEGS, RAISE)], Watch::secs(4.0))?;
        press(s, &format!("{p}5 both: backrest recline + legrest lower 5 s"), &[(BACK, RECLINE), (LEGS, LOWER)], Watch::secs(5.0))?;
        press(s, &format!("{p}6 both: backrest upright + legrest raise 5 s"), &[(BACK, UPRIGHT), (LEGS, RAISE)], Watch::secs(5.0))?;
        return Ok(());
    }
    press(s, &format!("{p}1 recline key from upright, held to the limit"), &[(BACK, RECLINE)], Watch { done: &|b, _| b >= 197, ..Watch::secs(90.0) })?;
    press(s, &format!("{p}2 upright key, held to the limit"), &[(BACK, UPRIGHT)], Watch { done: &|b, _| b <= 2, ..Watch::secs(90.0) })?;
    // No stop is sent here until the chair has had the chance to stop by itself.
    press(s, &format!("{p}3 legrest raise with no stop sent"), &[(LEGS, RAISE)], Watch { quiet_s: 4.0, send_stop: false, ..Watch::secs(30.0) })?;
    let flag = pose(s)?.legs_dir;
    s.say(&format!("   {p}3: direction flag after it came to rest: {flag} (0 = the chair stopped the motor itself)"));
    stop_all(s)?;
    press(s, &format!("{p}4a backrest recline alone 8 s (to get off the upright stop)"), &[(BACK, RECLINE)], Watch { done: &|b, _| b >= 60, ..Watch::secs(30.0) })?;
    press(s, &format!("{p}4 both: backrest recline + legrest lower 6 s"), &[(BACK, RECLINE), (LEGS, LOWER)], Watch::secs(6.0))?;
    press(s, &format!("{p}5 both: backrest upright + legrest raise 6 s"), &[(BACK, UPRIGHT), (LEGS, RAISE)], Watch::secs(6.0))?;
    Ok(())
}

/// The recline keys at idle and, unless `skip_session`, inside a manual session.
pub fn keys<C: Chair>(s: &mut Session<C>, skip_session: bool) -> Res<()> {
    s.mark("power on")?;
    s.cmd(Cmd::Power { on: true })?;
    s.sleep(6.0)?;
    s.say("== idle, no session");
    key_tests(s, "P", false)?;
    press(s, "P6 back to upright", &[(BACK, UPRIGHT)], Watch { done: &|b, _| b <= 2, ..Watch::secs(60.0) })?;
    press(s, "P7 legrest down", &[(LEGS, LOWER)], Watch { done: &|_, l| l <= 2, ..Watch::secs(30.0) })?;

    if !skip_session {
        s.say("== manual session after the body scan");
        s.mark("S start auto program 1 (scan)")?;
        s.cmd(Cmd::AutoProgram { program_id: 1 })?;
        let ok = s.wait_scan_done(1)?;
        s.mark(&format!("S scan finished={}", crate::session::yes_no(ok)))?;
        s.sleep(3.0)?;
        s.cmd(Cmd::UpperTechnique { technique: MassageTechnique::Knead })?;
        s.sleep(3.0)?;
        let st = s.mark("S manual session")?;
        let p = pose(s)?;
        s.say(&format!("   program {}, scan state {}, pose ({}, {})", st.auto_program_id, st.shoulder_scanning, p.back, p.legs));
        key_tests(s, "S", true)?;
    }
    s.mark("end")?;
    Ok(())
}

/// Print the pose twice a second for `secs`.
fn watch<C: Chair>(s: &mut Session<C>, label: &str, secs: f64) -> Res<()> {
    let t0 = s.now();
    while s.now() - t0 < secs {
        let p = pose(s)?;
        s.say(&format!("      {label} {:4.1}s backrest {:3} dir {} | legrest {:3} dir {} | lead-in {}", s.now() - t0, p.back, p.back_dir, p.legs, p.legs_dir, p.lead_in as u8));
        s.sleep(0.5)?;
    }
    Ok(())
}

fn settle<C: Chair>(s: &mut Session<C>, label: &str) -> Res<()> {
    stop_all(s)?;
    s.sleep(1.5)?;
    let p = pose(s)?;
    s.say(&format!("   {label} end: ({}, {})", p.back, p.legs));
    Ok(())
}

/// Does the legrest stay put while a backrest key is held?
pub fn coupling<C: Chair>(s: &mut Session<C>) -> Res<()> {
    s.mark("power on")?;
    s.cmd(Cmd::Power { on: true })?;
    s.sleep(6.0)?;
    press(s, "F0a recline to 60 (through the lead-in)", &[(BACK, RECLINE)], Watch { done: &|b, _| b >= 58, ..Watch::secs(90.0) })?;
    press(s, "F0b legrest down to 100", &[(LEGS, LOWER)], Watch { done: &|_, l| l <= 103, ..Watch::secs(30.0) })?;

    s.mark("F1 recline key, then legrest stop")?;
    key(s, BACK, RECLINE)?;
    s.sleep(0.3)?;
    key(s, LEGS, Dir::Stop)?;
    watch(s, "F1", 4.0)?;
    settle(s, "F1")?;

    s.mark("F2 upright key, then legrest stop")?;
    key(s, BACK, UPRIGHT)?;
    s.sleep(0.3)?;
    key(s, LEGS, Dir::Stop)?;
    watch(s, "F2", 4.0)?;
    settle(s, "F2")?;

    s.mark("F3 recline + legrest lower, legrest stop after 2 s, recline held 4 s more")?;
    key(s, BACK, RECLINE)?;
    key(s, LEGS, LOWER)?;
    watch(s, "F3 both", 2.0)?;
    key(s, LEGS, Dir::Stop)?;
    watch(s, "F3 legs stopped", 4.0)?;
    settle(s, "F3")?;

    press(s, "F9 back to upright", &[(BACK, UPRIGHT)], Watch { done: &|b, _| b <= 2, ..Watch::secs(60.0) })?;
    press(s, "F9 legrest down", &[(LEGS, LOWER)], Watch { done: &|_, l| l <= 2, ..Watch::secs(30.0) })?;
    s.mark("end")?;
    Ok(())
}
