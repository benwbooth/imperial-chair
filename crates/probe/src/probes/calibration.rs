//! Three short calibrations in one manual session after the body scan (chair EMPTY):
//!
//!   L  lower mech kneading at speed levels 1-5, so its turning rate can be mapped to a
//!      level (the speed field reads 2 throughout built-ins); and upper level 4
//!   T  which way the kneading motor turns for manual Reverse Knead, Sync and Knead & Rub
//!      (built-ins run the upper mech reversed for long stretches under the labels Knead
//!      and Sync)
//!   X  the leg extension keys, to see whether the motor flagged in byte 49 bits 0-1 is
//!      that one
//!
//! The airbags are switched off first: with them on, the chair works the leg unit by itself.

use crate::chair::{abort, Chair, Res};
use crate::session::{wire_name, Mech, Session};
use imperial_protocol::{ActuatorAxis as Axis, ActuatorDirection as Dir, AirbagZone, ChairCommand as Cmd, FocusZone, MassageTechnique, MechSelector};

pub fn run<C: Chair>(s: &mut Session<C>) -> Res<()> {
    s.power_on_and_scan("K", 1)?;
    s.sleep(3.0)?;
    s.cmd(Cmd::UpperTechnique { technique: MassageTechnique::Knead })?;
    s.sleep(3.0)?;
    let st = s.mark("K manual session")?;
    if st.shoulder_scanning > 0 {
        return abort("still in the scan state; not continuing");
    }

    // Airbags off (0x250F clears every zone) and rollers off, so the leg unit rests.
    s.cmd(Cmd::AirbagStrength { zone: AirbagZone::Shoulder, level: 0 })?;
    s.cmd(Cmd::FootRollers { speed: 0 })?;
    s.cmd(Cmd::CalfRollers { speed: 0 })?;
    s.sleep(2.0)?;
    let st = s.status()?;
    s.say(&format!(
        "   airbag fields now: all {} shoulder {} arm {} back {} hip {} leg {} foot {} mode bits {:#04x}",
        st.air_all_level, st.air_shoulder_level, st.air_arm_level, st.air_back_level, st.air_hip_level, st.air_leg_level, st.air_foot_level, st.air_mode_bits
    ));

    // L: lower mech kneading at each speed, upper on Point so it stays out of the way.
    s.cmd(Cmd::FocusZone { mech: MechSelector::Upper, zone: FocusZone::Point })?;
    s.ensure(Mech::Lower, 1)?;
    s.cmd(Cmd::FocusZone { mech: MechSelector::Lower, zone: FocusZone::Point })?;
    for level in 1..=5 {
        s.cmd(Cmd::Speed { mech: MechSelector::Lower, level })?;
        s.hold(&format!("L lower knead speed {level}"), 8.0)?;
    }
    s.cmd(Cmd::Speed { mech: MechSelector::Lower, level: 2 })?;
    s.cmd(Cmd::Speed { mech: MechSelector::Upper, level: 4 })?;
    s.hold("L upper knead speed 4", 7.0)?;
    s.cmd(Cmd::Speed { mech: MechSelector::Upper, level: 2 })?;
    s.ensure(Mech::Lower, 0)?;

    // T: which way the upper kneading motor turns for each technique.
    s.hold("T upper knead (reference)", 6.0)?;
    for technique in [MassageTechnique::KneadReverse, MassageTechnique::Sync, MassageTechnique::KneadRub] {
        s.cmd(Cmd::UpperTechnique { technique })?;
        s.hold(&format!("T upper {}", wire_name(&technique)), 10.0)?;
    }
    s.cmd(Cmd::UpperTechnique { technique: MassageTechnique::Knead })?;
    s.hold("T upper knead again", 4.0)?;
    // The same for the lower mech's Sync (its Knead is the reference from L).
    s.ensure(Mech::Lower, 5)?;
    s.hold("T lower sync", 8.0)?;
    s.ensure(Mech::Lower, 0)?;

    // X: the leg extension keys.
    s.hold("X rest before the leg extension keys", 4.0)?;
    for (direction, after) in [(Dir::UpOrExtend, "X after extend"), (Dir::DownOrRetract, "X after retract")] {
        s.mark(&format!("X leg extension {}", wire_name(&direction)))?;
        s.cmd_gap(Cmd::Actuator { axis: Axis::LegExtension, direction }, 0.15)?;
        s.sleep(4.0)?;
        s.cmd_gap(Cmd::Actuator { axis: Axis::LegExtension, direction: Dir::Stop }, 0.15)?;
        s.hold(after, 2.5)?;
    }
    s.mark("end")?;
    Ok(())
}
