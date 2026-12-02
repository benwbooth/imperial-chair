//! The clean mech-position probe.
//!
//! Earlier manual probes all started a technique right after power-on, which leaves the
//! chair in its pre-massage "shoulder adjusting" state (status byte 27 & 7 == 1) where
//! nothing selected actually runs. This probe instead:
//!
//!   A. maps the recline actuators at idle (backrest, legrest, leg extension, mech position),
//!   B. starts a built-in program so the body scan completes, then switches to manual and
//!      runs upper-only and lower-only sessions on Whole track / Point, nudging the mech
//!      position.
//!
//! With `settings`, after the scan it steps the 4D level, width and speed settings instead
//! of the track steps, which is how the status bytes holding those settings were found.

use crate::chair::{Chair, Res};
use crate::session::{Mech, Session};
use imperial_protocol::{ActuatorAxis as Axis, ActuatorDirection as Dir, ChairCommand as Cmd, FocusZone, MassageTechnique, MassageWidth, MechSelector};

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Leave out part A.
    pub skip_actuators: bool,
    /// Step the settings instead of the track steps.
    pub settings: bool,
    /// The session already running on the chair is used; nothing is powered on.
    pub attach: bool,
}

fn zone(mech: MechSelector, zone: FocusZone) -> Cmd {
    Cmd::FocusZone { mech, zone }
}

/// Upper mech on Point: step each setting so its status byte shows up.
fn settings_steps<C: Chair>(s: &mut Session<C>) -> Res<()> {
    s.ensure(Mech::Lower, 0)?;
    s.ensure(Mech::Upper, 1)?;
    s.cmd(zone(MechSelector::Upper, FocusZone::Point))?;
    s.hold("S upper knead point (baseline)", 8.0)?;
    for level in [1, 2, 3, 4, 5, 0, 3] {
        s.cmd(Cmd::Strength4D { level })?;
        s.hold(&format!("S strength4d {level}"), 6.0)?;
    }
    for level in [1, 3, 5, 2] {
        s.cmd(Cmd::Speed { mech: MechSelector::Upper, level })?;
        s.hold(&format!("S upper speed {level}"), 5.0)?;
    }
    s.ensure(Mech::Upper, 3)?;
    s.hold("S upper tap (baseline)", 6.0)?;
    for (width, name) in [(MassageWidth::Narrow, "narrow"), (MassageWidth::Medium, "medium"), (MassageWidth::Wide, "wide"), (MassageWidth::Medium, "medium")] {
        s.cmd(Cmd::Width { width })?;
        s.hold(&format!("S upper tap width {name}"), 6.0)?;
    }
    s.ensure(Mech::Upper, 0)?;
    s.ensure(Mech::Lower, 3)?;
    s.cmd(zone(MechSelector::Lower, FocusZone::Point))?;
    s.hold("S lower tap point (baseline)", 6.0)?;
    for level in [1, 3, 5, 2] {
        s.cmd(Cmd::Speed { mech: MechSelector::Lower, level })?;
        s.hold(&format!("S lower speed {level}"), 5.0)?;
    }
    s.mark("end")?;
    Ok(())
}

pub fn run<C: Chair>(s: &mut Session<C>, opt: Options) -> Res<()> {
    if !opt.attach {
        s.mark("power on")?;
        s.cmd(Cmd::Power { on: true })?;
        s.hold("idle baseline", 8.0)?;
    }

    if !opt.skip_actuators && !opt.attach {
        s.nudge("A backrest up_or_extend", Axis::Backrest, Dir::UpOrExtend, 4.0)?;
        s.nudge("A backrest down_or_retract", Axis::Backrest, Dir::DownOrRetract, 4.0)?;
        s.nudge("A footrest up_or_extend", Axis::Footrest, Dir::UpOrExtend, 4.0)?;
        s.nudge("A footrest down_or_retract", Axis::Footrest, Dir::DownOrRetract, 4.0)?;
        s.nudge("A leg_extension up_or_extend", Axis::LegExtension, Dir::UpOrExtend, 3.0)?;
        s.nudge("A leg_extension down_or_retract", Axis::LegExtension, Dir::DownOrRetract, 3.0)?;
        s.nudge("A mech_position key 21F0 (down the back)", Axis::MechPosition, Dir::DownOrRetract, 3.0)?;
        s.nudge("A mech_position key 21F1 (up the back)", Axis::MechPosition, Dir::UpOrExtend, 3.0)?;
    }

    if !opt.attach {
        s.mark("B start auto program 1 (scan)")?;
        s.cmd(Cmd::AutoProgram { program_id: 1 })?;
        let ok = s.wait_scan_done(1)?;
        s.mark(&format!("B scan finished={}", crate::session::yes_no(ok)))?;
    }
    s.hold("B auto reference (Morning running)", if opt.settings { 8.0 } else { 40.0 })?;

    s.mark("B1 switch to manual: upper knead")?;
    s.cmd(Cmd::UpperTechnique { technique: MassageTechnique::Knead })?;
    s.sleep(2.5)?;
    let st = s.mark("B1 after switch")?;
    if st.shoulder_scanning > 0 {
        let t0 = s.now();
        while s.now() - t0 < 200.0 && s.status()?.shoulder_scanning > 0 {
            s.sleep(2.0)?;
        }
        let cleared = s.status()?.shoulder_scanning == 0;
        s.mark(if cleared { "B1 scan state cleared" } else { "B1 STILL in scan state" })?;
    }
    if opt.settings {
        return settings_steps(s);
    }
    s.ensure(Mech::Lower, 0)?;
    s.ensure(Mech::Upper, 1)?;
    s.cmd(zone(MechSelector::Upper, FocusZone::Whole))?;
    s.hold("B1 upper-only knead, whole track", 55.0)?;

    s.cmd(zone(MechSelector::Upper, FocusZone::Point))?;
    s.hold("B2 upper-only knead, point", 12.0)?;
    s.nudge("B2 upper point: mech_position key 21F0 (down the back)", Axis::MechPosition, Dir::DownOrRetract, 3.0)?;
    s.nudge("B2 upper point: mech_position key 21F1 (up the back)", Axis::MechPosition, Dir::UpOrExtend, 3.0)?;

    s.ensure(Mech::Upper, 0)?;
    s.ensure(Mech::Lower, 1)?;
    s.cmd(zone(MechSelector::Lower, FocusZone::Whole))?;
    s.hold("B3 lower-only knead, whole track", 55.0)?;

    s.cmd(zone(MechSelector::Lower, FocusZone::Point))?;
    s.hold("B4 lower-only knead, point", 12.0)?;
    s.nudge("B4 lower point: mech_position key 21F0 (down the back)", Axis::MechPosition, Dir::DownOrRetract, 3.0)?;
    s.nudge("B4 lower point: mech_position key 21F1 (up the back)", Axis::MechPosition, Dir::UpOrExtend, 3.0)?;

    s.cmd(zone(MechSelector::Lower, FocusZone::Whole))?;
    s.ensure(Mech::Lower, 3)?;
    s.hold("B5 lower-only tap, whole track", 22.0)?;
    s.ensure(Mech::Lower, 4)?;
    s.hold("B5 lower-only knock, whole track", 22.0)?;
    s.ensure(Mech::Lower, 5)?;
    s.hold("B5 lower-only sync, whole track", 22.0)?;

    s.ensure(Mech::Lower, 1)?;
    s.ensure(Mech::Upper, 1)?;
    s.cmd(zone(MechSelector::Upper, FocusZone::Whole))?;
    s.hold("B6 both knead, whole track", 45.0)?;
    s.mark("end")?;
    Ok(())
}
