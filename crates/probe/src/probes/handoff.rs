//! Does a built-in program hand its lower-mech technique over to manual mode?
//!
//! Built-ins never report the lower technique (status byte 19 stays 0); manual mode does.
//! This probe starts a built-in, waits until the lower mech is measurably kneading, then
//! sends keys that should be no-ops (focus zone Whole, which the program already uses) and
//! finally the upper technique key, watching whether the chair flips to manual (program
//! 254) and whether byte 19 then names what the lower mech is doing.
//!
//! The default program is 10, Rest & Restore: its lower mech kneads from the start.

use crate::chair::{Chair, Res};
use crate::recordings::round_half_even;
use crate::session::{upper_technique, wire_name, yes_no, Session};
use imperial_protocol::{ChairCommand as Cmd, ChairStatus, FocusZone, MassageTechnique, MechSelector};

fn snap_line<C: Chair>(s: &mut Session<C>, label: &str) -> Res<ChairStatus> {
    let st = s.status()?;
    s.say(&format!(
        "{label}: program={} upper={} lower={} zones={}/{} lower_kneading={} lower_track={} lower_angle={}",
        st.auto_program_id, st.upper_manual_mode, st.lower_manual_mode, st.upper_focus_zone, st.lower_focus_zone, st.mechs.lower_kneading, st.mechs.lower_track, st.mechs.lower_knead_angle
    ));
    Ok(st)
}

/// True once the lower mech has been kneading for `need` seconds on end.
fn wait_lower_kneading<C: Chair>(s: &mut Session<C>, timeout: f64, need: f64) -> Res<bool> {
    let t0 = s.now();
    let mut since: Option<f64> = None;
    while s.now() - t0 < timeout {
        if s.status()?.mechs.lower_kneading {
            let since = *since.get_or_insert(s.now());
            if s.now() - since >= need {
                return Ok(true);
            }
        } else {
            since = None;
        }
        s.sleep(0.5)?;
    }
    Ok(false)
}

/// Press a key and see whether the chair left the program for manual mode.
fn try_key<C: Chair>(s: &mut Session<C>, label: &str, command: Cmd, program_id: u8) -> Res<bool> {
    s.mark(&format!("H key: {label}"))?;
    s.cmd(command)?;
    s.sleep(5.0)?;
    Ok(snap_line(s, &format!("after {label}"))?.auto_program_id != program_id)
}

pub fn run<C: Chair>(s: &mut Session<C>, program_id: u8) -> Res<()> {
    s.power_on_and_scan("H", program_id)?;
    let kneading = wait_lower_kneading(s, 300.0, 6.0)?;
    s.mark(&format!("H lower kneading={}", yes_no(kneading)))?;
    snap_line(s, "built-in running, before any key")?;
    s.sleep(8.0)?;
    snap_line(s, "built-in running, 8 s later")?;

    let mut flipped = false;
    for (label, mech) in [("focus zone upper whole", MechSelector::Upper), ("focus zone lower whole", MechSelector::Lower)] {
        flipped = try_key(s, label, Cmd::FocusZone { mech, zone: FocusZone::Whole }, program_id)?;
        if flipped {
            break;
        }
    }
    if !flipped {
        // Last resort: the upper technique the program is using right now.
        let cur = s.status()?.upper_manual_mode;
        let technique = upper_technique(cur).unwrap_or(MassageTechnique::Knead);
        let label = format!("upper technique {} (program was on code {cur})", wire_name(&technique));
        flipped = try_key(s, &label, Cmd::UpperTechnique { technique }, program_id)?;
    }
    s.mark(&format!("H flipped to manual={}", yes_no(flipped)))?;
    for i in 1..=8 {
        s.sleep(2.5)?;
        snap_line(s, &format!("t+{}s", round_half_even(i as f64 * 2.5)))?;
    }
    s.mark("end")?;
    Ok(())
}
