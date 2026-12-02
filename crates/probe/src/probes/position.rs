//! How can each back mech be steered? Groundwork for position-faithful routine stages.
//!
//! Gets past the body scan with a built-in, switches to manual, then measures:
//!   - upper mech: do the position keys (0x21F0 / 0x21F1) latch until stop, can they
//!     reverse without a stop, how far does Partial travel, does a nudge shift the Partial
//!     centre
//!   - coupling: does pinning the upper mech force the lower zone, and can the lower then
//!     be put back on Whole
//!   - lower mech: Partial travel, and how precisely it can be stopped at a target by
//!     switching Whole -> Point as it passes ("catch")

use crate::chair::{Chair, Res};
use crate::session::{Mech, Session};
use imperial_protocol::{ActuatorAxis, ActuatorDirection as Dir, ChairCommand as Cmd, FocusZone, MassageTechnique, MechSelector};

/// Wire codes: 0x21F0 raises status byte 8 (mech moves toward the low back), 0x21F1 lowers it.
const KEY_21F0: Dir = Dir::DownOrRetract;
const KEY_21F1: Dir = Dir::UpOrExtend;

fn line<C: Chair>(s: &mut Session<C>, label: &str) -> Res<()> {
    let st = s.status()?;
    s.say(&format!(
        "{label}: upper={} lower={} zones={}/{} upper_track={} lower_track={}",
        st.upper_manual_mode, st.lower_manual_mode, st.upper_focus_zone, st.lower_focus_zone, st.mechs.upper_track, st.mechs.lower_track
    ));
    Ok(())
}

fn hold<C: Chair>(s: &mut Session<C>, label: &str, secs: f64) -> Res<()> {
    s.hold(label, secs)?;
    line(s, &format!("  end of {label}"))
}

fn key<C: Chair>(s: &mut Session<C>, direction: Dir) -> Res<()> {
    s.cmd_gap(Cmd::Actuator { axis: ActuatorAxis::MechPosition, direction }, 0.3)
}

fn zone<C: Chair>(s: &mut Session<C>, mech: MechSelector, zone: FocusZone) -> Res<()> {
    s.cmd(Cmd::FocusZone { mech, zone })
}

/// Lower on Whole; switch it to Point as it passes `target`. Returns where it stopped.
fn catch_lower<C: Chair>(s: &mut Session<C>, target: u8, timeout: f64) -> Res<u8> {
    zone(s, MechSelector::Lower, FocusZone::Whole)?;
    s.mark(&format!("P catch lower at {target}: travelling"))?;
    let t0 = s.now();
    let mut prev: Option<u8> = None;
    while s.now() - t0 < timeout {
        let pos = s.status()?.mechs.lower_track;
        if let Some(prev) = prev {
            let passed = prev != pos && prev.min(pos) <= target && target <= prev.max(pos);
            let near = pos.abs_diff(target) <= 1 && prev != pos;
            if passed || near {
                break;
            }
        }
        prev = Some(pos);
        s.sleep(0.05)?;
    }
    let seen = s.status()?.mechs.lower_track;
    s.cmd_gap(Cmd::FocusZone { mech: MechSelector::Lower, zone: FocusZone::Point }, 0.1)?;
    s.mark(&format!("P catch lower at {target}: point sent at {seen}"))?;
    s.sleep(3.0)?;
    let stopped = s.status()?.mechs.lower_track;
    s.say(&format!("  catch target {target}: sent Point at {seen}, stopped at {stopped}"));
    Ok(stopped)
}

pub fn run<C: Chair>(s: &mut Session<C>) -> Res<()> {
    s.power_on_and_scan("P", 1)?;
    s.sleep(4.0)?;

    // --- upper mech ---
    s.cmd(Cmd::UpperTechnique { technique: MassageTechnique::Knead })?;
    s.sleep(2.5)?;
    s.ensure(Mech::Lower, 0)?;
    s.ensure(Mech::Upper, 1)?;
    zone(s, MechSelector::Upper, FocusZone::Point)?;
    hold(s, "P1 upper knead, point", 6.0)?;

    s.mark("P2 key 21F0 held 8 s")?;
    key(s, KEY_21F0)?;
    s.sleep(8.0)?;
    key(s, Dir::Stop)?;
    hold(s, "P2 after stop", 3.0)?;

    s.mark("P3 key 21F0 for 4 s, then 21F1 with no stop for 6 s")?;
    key(s, KEY_21F0)?;
    s.sleep(4.0)?;
    line(s, "  P3 before reversing")?;
    key(s, KEY_21F1)?;
    s.sleep(6.0)?;
    key(s, Dir::Stop)?;
    hold(s, "P3 after stop", 3.0)?;

    s.mark("P3b key 21F1 left running 14 s (does it stop by itself?)")?;
    key(s, KEY_21F1)?;
    s.sleep(14.0)?;
    line(s, "  P3b after 14 s, before stop")?;
    key(s, Dir::Stop)?;
    hold(s, "P3b after stop", 2.0)?;

    zone(s, MechSelector::Upper, FocusZone::Partial)?;
    hold(s, "P4 upper partial", 30.0)?;
    s.mark("P5 nudge 21F0 4 s during partial")?;
    key(s, KEY_21F0)?;
    s.sleep(4.0)?;
    key(s, Dir::Stop)?;
    hold(s, "P5 upper partial after nudge", 22.0)?;

    // --- coupling ---
    zone(s, MechSelector::Upper, FocusZone::Point)?;
    s.sleep(1.5)?;
    s.ensure(Mech::Lower, 1)?;
    hold(s, "P6 upper point, lower knead just switched on", 6.0)?;
    zone(s, MechSelector::Lower, FocusZone::Whole)?;
    hold(s, "P7 upper point + lower whole", 22.0)?;
    s.mark("P8 key 21F0 5 s with upper point + lower whole")?;
    key(s, KEY_21F0)?;
    s.sleep(5.0)?;
    key(s, Dir::Stop)?;
    hold(s, "P8 after stop", 3.0)?;

    // --- lower mech ---
    zone(s, MechSelector::Lower, FocusZone::Partial)?;
    hold(s, "P9 lower partial (upper still point)", 30.0)?;
    for target in [40, 20, 60] {
        catch_lower(s, target, 45.0)?;
    }
    hold(s, "P10 lower caught on point", 4.0)?;
    s.mark("P11 key 21F0 5 s with both on point")?;
    key(s, KEY_21F0)?;
    s.sleep(5.0)?;
    key(s, Dir::Stop)?;
    hold(s, "P11 after stop", 3.0)?;

    zone(s, MechSelector::Upper, FocusZone::Whole)?;
    hold(s, "P12 upper back to whole (lower was point)", 12.0)?;
    s.mark("end")?;
    Ok(())
}
