//! The measurements made on the chair, one module each. Every one starts from a chair that
//! is off and EMPTY, records every frame, and marks its steps (see [`crate::session`]).
//! What each found is written up in docs/status-frame.md.

pub mod calibration;
pub mod checks;
pub mod handoff;
pub mod position;
pub mod recline;
pub mod track;

#[cfg(test)]
mod tests {
    //! Each probe run start to finish on the simulated chair. What the probes send, key
    //! for key, was also compared with the Python scripts they were ported from, both
    //! driving the server's demo mode (2026-12-01); these keep the shape from drifting.

    use super::*;
    use crate::chair::Chair;
    use crate::session::sim::SimChair;
    use crate::session::{run_probe, Ending, Start};
    use imperial_protocol::ActuatorAxis;

    const POWER_OFF: &str = r#"{"type":"power","on":false}"#;

    fn finished_tidily(c: &SimChair) {
        assert_eq!(c.keys.last().map(String::as_str), Some(POWER_OFF));
        assert!(c.snap.read_only && !c.snap.capture_run.active && !c.snap.status.powered_on && !c.snap.routine_run.active);
        assert!(c.saved_routines().is_empty());
        assert_eq!(c.marks().last(), Some(&"end"));
    }

    #[test]
    fn the_track_probe_walks_through_its_steps_after_a_real_length_scan() {
        let mut c = SimChair::new();
        c.scan_s = 110.0;
        run_probe(&mut c, "track-probe", None, Start::Fresh, Ending::default(), |s| track::run(s, track::Options::default())).unwrap();
        finished_tidily(&c);
        let marks = c.marks();
        for label in [
            "idle baseline",
            "A backrest up_or_extend start",
            "A mech_position key 21F1 (up the back) stopped",
            "B scan finished=True",
            "B1 upper-only knead, whole track",
            "B3 lower-only knead, whole track",
            "B4 lower-only knead, point",
            "B5 lower-only tap, whole track",
            "B5 lower-only knock, whole track",
            "B5 lower-only sync, whole track",
            "B6 both knead, whole track",
        ] {
            assert!(marks.contains(&label), "missing {label:?} in {marks:#?}");
        }
        // The lower technique changes in B5 are single key presses, and the session ends
        // with both mechs kneading.
        let lower: Vec<&String> = c.keys.iter().filter(|k| k.contains("lower_technique")).collect();
        assert_eq!(lower.len(), 5, "{lower:#?}");
        // About 8 minutes: 8 s idle, 8 nudges, the scan, and 305 s of holds.
        assert!((480.0..560.0).contains(&c.t), "{}", c.t);
    }

    #[test]
    fn the_settings_variant_steps_the_settings_instead() {
        let mut c = SimChair::new();
        let opt = track::Options { skip_actuators: true, settings: true, attach: false };
        run_probe(&mut c, "settings-probe", None, Start::Fresh, Ending::default(), |s| track::run(s, opt)).unwrap();
        finished_tidily(&c);
        let marks = c.marks();
        assert!(!marks.iter().any(|m| m.starts_with("A ") || m.starts_with("B2")), "{marks:#?}");
        assert_eq!(marks.iter().filter(|m| m.starts_with("S strength4d ")).count(), 7);
        assert_eq!(marks.iter().filter(|m| m.starts_with("S upper tap width ")).count(), 4);
        assert!(marks.contains(&"S lower tap point (baseline)"));
    }

    #[test]
    fn the_calibration_runs_each_speed_and_technique_and_ends_with_the_leg_keys() {
        let mut c = SimChair::new();
        let ending = Ending { stop_axes: vec![ActuatorAxis::LegExtension], routine_id: None };
        run_probe(&mut c, "calibration-probe", None, Start::Fresh, ending, calibration::run).unwrap();
        finished_tidily(&c);
        let marks = c.marks();
        let wanted = [
            "K manual session",
            "L lower knead speed 1",
            "L lower knead speed 5",
            "L upper knead speed 4",
            "T upper knead (reference)",
            "T upper knead_reverse",
            "T upper sync",
            "T upper knead_rub",
            "T upper knead again",
            "T lower sync",
            "X leg extension up_or_extend",
            "X after extend",
            "X leg extension down_or_retract",
            "X after retract",
        ];
        let found: Vec<&&str> = marks.iter().filter(|m| wanted.contains(*m)).collect();
        assert_eq!(found.len(), wanted.len(), "{marks:#?}");
        let n = c.keys.len();
        assert_eq!(c.keys[n - 2], r#"{"type":"actuator","axis":"leg_extension","direction":"stop"}"#);
    }

    #[test]
    fn the_handoff_probe_falls_back_to_the_technique_key_when_the_zone_keys_change_nothing() {
        let mut c = SimChair::new();
        run_probe(&mut c, "handoff-probe", None, Start::Fresh, Ending::default(), |s| handoff::run(s, 10)).unwrap();
        finished_tidily(&c);
        let marks = c.marks();
        assert!(marks.contains(&"H start auto program 10 (scan)"));
        // The simulated built-in never kneads with the lower mech, so that wait runs out.
        assert!(marks.contains(&"H lower kneading=False"));
        assert!(marks.contains(&"H key: upper technique knead (program was on code 1)"), "{marks:#?}");
        assert!(marks.contains(&"H flipped to manual=True"));
    }

    #[test]
    fn the_position_probe_gets_through_every_step() {
        let mut c = SimChair::new();
        run_probe(&mut c, "position-probe", None, Start::Fresh, Ending::default(), position::run).unwrap();
        finished_tidily(&c);
        let marks = c.marks();
        assert_eq!(marks.iter().filter(|m| m.starts_with("P catch lower at ") && m.ends_with(": travelling")).count(), 3);
        assert!(marks.contains(&"P12 upper back to whole (lower was point)"));
        // Six presses of a position key, each ended by a stop, plus the reversal in P3 that
        // deliberately has none.
        let mech: Vec<&String> = c.keys.iter().filter(|k| k.contains("mech_position")).collect();
        assert_eq!(mech.len(), 13, "{mech:#?}");
        assert_eq!(mech.iter().filter(|k| k.contains(r#""stop""#)).count(), 6);
    }

    #[test]
    fn the_recline_keys_are_held_to_the_limit_and_the_chair_is_left_upright() {
        let mut c = SimChair::new();
        let ending = Ending { stop_axes: vec![ActuatorAxis::Backrest, ActuatorAxis::Footrest], routine_id: None };
        run_probe(&mut c, "recline-probe", None, Start::Fresh, ending, |s| recline::keys(s, false)).unwrap();
        finished_tidily(&c);
        let said = |needle: &str| c.logs.iter().any(|l| l.contains(needle));
        // Held until the backrest reads 197, at the simulated 10 units/s, and back until 2.
        assert!(said("P1 recline key from upright, held to the limit: 0/0 -> 199/0 in 19.8 s (target reached)"), "{:#?}", c.logs);
        assert!(said("P2 upright key, held to the limit: 199/0 -> 2/0"), "{:#?}", c.logs);
        // No stop was sent in P3; the chair stopped the motor itself at the limit.
        assert!(said("P3 legrest raise with no stop sent: 2/0 -> 2/200 in 24.3 s (nothing changed for 4 s)"), "{:#?}", c.logs);
        assert!(said("P3: direction flag after it came to rest: 0 "));
        // Both at once, each its own way.
        assert!(said("P4 both: backrest recline + legrest lower 6 s: 61/200 -> 124/137"), "{:#?}", c.logs);
        assert!(said("P7 legrest down: 2/200 -> 2/0"));
        assert!(c.marks().contains(&"S6 both: backrest upright + legrest raise 5 s end (time limit)"), "{:#?}", c.marks());
    }

    #[test]
    fn the_coupling_probe_runs_its_three_cases() {
        let mut c = SimChair::new();
        let ending = Ending { stop_axes: vec![ActuatorAxis::Backrest, ActuatorAxis::Footrest], routine_id: None };
        run_probe(&mut c, "recline-probe2", None, Start::Fresh, ending, recline::coupling).unwrap();
        finished_tidily(&c);
        assert!(c.logs.iter().any(|l| l.contains("F0a recline to 60 (through the lead-in): 0/0 -> 5")), "{:#?}", c.logs);
        for case in ["F1", "F2", "F3"] {
            assert!(c.logs.iter().any(|l| l.contains(&format!("   {case} end: ("))), "{case}");
        }
    }

    #[test]
    fn the_steering_check_marks_each_stage_of_its_routine_and_deletes_it() {
        let mut c = SimChair::new();
        let ending = Ending { stop_axes: vec![], routine_id: Some(checks::STEERING_ROUTINE.into()) };
        run_probe(&mut c, "steering-check", None, Start::Fresh, ending, checks::steering).unwrap();
        finished_tidily(&c);
        let stages: Vec<&str> = c.marks().into_iter().filter(|m| m.starts_with("S stage ")).collect();
        assert_eq!(
            stages,
            ["S stage 1: upper point 150, lower point 40", "S stage 2: upper sweep 110-150, lower whole", "S stage 3: upper partial 180, lower point 20", "S stage 4: upper whole, lower off"]
        );
        assert!(c.logs.iter().any(|l| l.starts_with(r#"targets: [["upper point 150, lower point 40",{"max":152,"min":148},{"max":50,"min":30}]"#)), "{:#?}", c.logs);
        // 215 s of stages after the scan wait.
        assert!((215.0..260.0).contains(&c.t), "{}", c.t);
    }

    #[test]
    fn the_recline_check_reports_how_long_each_pose_took() {
        let mut c = SimChair::new();
        let ending = Ending { stop_axes: vec![ActuatorAxis::Backrest, ActuatorAxis::Footrest], routine_id: Some(checks::RECLINE_ROUTINE.into()) };
        let mut reached = Vec::new();
        run_probe(&mut c, "recline-check", None, Start::Fresh, ending, |s| {
            reached = checks::recline(s)?;
            Ok(())
        })
        .unwrap();
        finished_tidily(&c);
        assert_eq!(reached.iter().map(|r| r.want).collect::<Vec<_>>(), [(70, 200), (200, 5), (130, 97), (70, 200)]);
        assert_eq!(reached[0].start, (0, 0));
        for r in &reached {
            // The simulated recline moves 10 units/s, so the longest move (195) takes 20 s.
            let took = r.arrived_s.unwrap_or_else(|| panic!("never arrived: {r:?}"));
            assert!((5.0..=21.0).contains(&took), "{r:?}");
            assert!(r.end.0.abs_diff(r.want.0) <= 1 && r.end.1.abs_diff(r.want.1) <= 1, "{r:?}");
        }
        assert!(c.logs.iter().any(|l| l.starts_with(r#"{"arrived_s":"#)), "{:#?}", c.logs);
    }

    #[test]
    fn a_check_stopped_from_outside_still_stops_and_deletes_its_routine() {
        let mut c = SimChair::new();
        c.outside_at = Some(60.0);
        let ending = Ending { stop_axes: vec![ActuatorAxis::Backrest, ActuatorAxis::Footrest], routine_id: Some(checks::RECLINE_ROUTINE.into()) };
        let r = run_probe(&mut c, "recline-check", None, Start::Fresh, ending, |s| checks::recline(s).map(|_| ()));
        assert_eq!(r, Err(crate::chair::Stop::Outside));
        assert_eq!(c.keys.last().map(String::as_str), Some(POWER_OFF));
        assert!(c.saved_routines().is_empty() && !c.snap.routine_run.active && c.snap.read_only);
        // Nothing keeps moving afterwards.
        let at = c.snapshot().unwrap().status.mechs.backrest;
        c.outside_at = None;
        c.sleep(10.0).unwrap();
        assert_eq!(c.snapshot().unwrap().status.mechs.backrest, at);
    }
}
