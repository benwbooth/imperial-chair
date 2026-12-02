//! What the built-in recordings hold beyond the mechs' techniques.
//!
//! Reads the same recordings as the bit audit and prints, per program:
//!   1. recline: backrest / legrest ranges, motor time and resting poses
//!   2. kneading direction of each mech (and, with `--manual`, the same for manual sessions,
//!      where the technique is known, with the turning rate per speed level)
//!   3. the lag at which the program repeats itself
//!   4. the first 90 s of Rest & Restore at the 30-minute and the 10-minute timer

use crate::recordings::{head, most_common, round_half_even, Row};
use std::fmt::Write;

/// Bits 7, 6, 5 of byte 72 (the lower mech's state flags, active-low): `_` where low.
fn lower_bits(b: &[u8]) -> String {
    [7, 6, 5].iter().map(|i| if b[72] >> i & 1 == 0 { '_' } else { '1' }).collect()
}

/// Signed change of a kneading angle (0..=80 per turn), shortest way round.
fn sdelta(a: u8, b: u8) -> i32 {
    let d = (b as i32 - a as i32).rem_euclid(81);
    if d <= 40 {
        d
    } else {
        d - 81
    }
}

/// Frames in massage with the scan behind them.
fn running<'a>(rows: &[&'a Row]) -> Vec<&'a Row> {
    rows.iter().copied().filter(|r| r.b[24] & 0x0F == 3 && r.b[27] & 7 == 0 && r.b[6] == 0).collect()
}

/// The recordings in load order, each with its rows.
fn by_source(rows: &[Row]) -> Vec<(&str, Vec<&Row>)> {
    let mut by: Vec<(&str, Vec<&Row>)> = Vec::new();
    for r in rows {
        match by.last_mut() {
            Some((s, v)) if *s == r.source => v.push(r),
            _ => by.push((r.source.as_str(), vec![r])),
        }
    }
    by
}

/// Seconds each way, as two totals in milliseconds.
#[derive(Default, Clone, Copy)]
struct Turned {
    plus: u64,
    minus: u64,
}

impl Turned {
    fn add(&mut self, delta: i32, dt: u64) {
        if delta > 0 {
            self.plus += dt;
        } else {
            self.minus += dt;
        }
    }
    fn any(&self) -> bool {
        self.plus + self.minus > 0
    }
}

fn median(mut x: Vec<f64>) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    x.sort_by(|a, b| a.partial_cmp(b).unwrap());
    x[x.len() / 2]
}

/// Kneading direction and rate in manual sessions, step by step.
pub fn manual(rows: &[Row]) -> String {
    let mut out = String::new();
    writeln!(out, "Kneading direction and rate in manual sessions after the scan (+ = angle rising, units/s)").unwrap();
    writeln!(out, "   {:16} {:46} up lo spU spL | upper +s   -s  rate | lower +s   -s  rate", "recording", "step").unwrap();
    let mut steps: Vec<((&str, &str), Vec<&Row>)> = Vec::new();
    for r in rows {
        let key = (r.source.as_str(), r.label.as_str());
        match steps.iter_mut().rev().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(r),
            None => steps.push((key, vec![r])),
        }
    }
    for ((source, label), fs) in steps {
        if fs.len() < 25 {
            continue;
        }
        let mid = &fs[fs.len() / 2].b;
        if mid[16] != 254 || mid[27] & 7 != 0 {
            continue;
        }
        let (mut up, mut lo) = (Turned::default(), Turned::default());
        let (mut up_rate, mut lo_rate) = (Vec::new(), Vec::new());
        for w in fs.windows(2) {
            let dt = w[1].t_ms.saturating_sub(w[0].t_ms);
            if !(100..=400).contains(&dt) {
                continue;
            }
            let (du, dl) = (sdelta(w[0].b[28], w[1].b[28]), sdelta(w[0].b[29], w[1].b[29]));
            if du != 0 {
                up.add(du, dt);
                up_rate.push(du.abs() as f64 / dt as f64 * 1000.0);
            }
            if dl != 0 {
                lo.add(dl, dt);
                lo_rate.push(dl.abs() as f64 / dt as f64 * 1000.0);
            }
        }
        if !up.any() && !lo.any() {
            continue;
        }
        let (sp_u, sp_l) = (mid[22] >> 1 & 7, (mid[22] >> 7) | ((mid[23] & 3) << 1));
        writeln!(
            out,
            "   {:16} {:46} {:2} {:2}  {sp_u}   {sp_l}  | {:5.1} {:5.1} {:5.1} | {:5.1} {:5.1} {:5.1}",
            head(source, 16),
            head(label, 46),
            mid[18],
            mid[19],
            up.plus as f64 / 1000.0,
            up.minus as f64 / 1000.0,
            median(up_rate),
            lo.plus as f64 / 1000.0,
            lo.minus as f64 / 1000.0,
            median(lo_rate),
        )
        .unwrap();
    }
    out
}

/// The four sections about the built-in programs.
pub fn builtins(rows: &[Row]) -> String {
    let mut out = String::new();
    let by = by_source(rows);
    // The second, cut-off Post Workout recording of Nov 29 is left out, as are manual
    // sessions and recordings too short to say anything.
    let progs: Vec<Vec<&Row>> = by
        .iter()
        .filter(|(s, rs)| s.starts_with("auto-") && !s.starts_with("auto-254") && rs.len() > 300 && *s != "auto-8-1795984158")
        .map(|(_, rs)| running(rs))
        .filter(|rs| !rs.is_empty())
        .collect();
    // "builtin Neck & Shoulder" -> "Neck & Shoulder"; full-rate recordings carry no name.
    let name = |rs: &[&Row]| head(&rs[0].label.chars().skip(8).collect::<String>(), 16);

    writeln!(out, "1) Recline: backrest b10 / legrest b11 (0-200), motor time, resting poses of 20 s or more").unwrap();
    for rs in &progs {
        let moving = |mask: u8| (1..rs.len()).filter(|k| rs[*k].b[48] & mask != 0).map(|k| (rs[k].t_ms - rs[k - 1].t_ms).min(3000)).sum::<u64>() as f64 / 1000.0;
        let mut poses: Vec<(u8, u8, i64)> = Vec::new();
        let mut start = 0;
        for k in 1..=rs.len() {
            let moved = k == rs.len() || rs[k].b[10].abs_diff(rs[start].b[10]) > 3 || rs[k].b[11].abs_diff(rs[start].b[11]) > 3;
            if moved {
                let held = rs[k - 1].t_ms - rs[start].t_ms;
                if held >= 20000 {
                    poses.push((rs[start].b[10], rs[start].b[11], round_half_even(held as f64 / 1000.0)));
                }
                start = k;
            }
        }
        let range = |i: usize| (rs.iter().map(|r| r.b[i]).min().unwrap(), rs.iter().map(|r| r.b[i]).max().unwrap());
        let (back, legs) = (range(10), range(11));
        let mut zero_g: Vec<u8> = rs.iter().map(|r| r.b[32] & 3).collect();
        zero_g.sort_unstable();
        zero_g.dedup();
        let zero_g: Vec<String> = zero_g.iter().map(u8::to_string).collect();
        let shown: Vec<String> = poses.iter().take(8).map(|(a, b, d)| format!("{a}/{b}({d}s)")).collect();
        writeln!(
            out,
            "   {:16} backrest {:3}-{:3} moving {:4.0}s | legrest {:3}-{:3} moving {:4.0}s | zero-g field [{}] | {:2} poses: {}",
            name(rs),
            back.0,
            back.1,
            moving(0x0C),
            legs.0,
            legs.1,
            moving(0x30),
            zero_g.join(", "),
            poses.len(),
            shown.join(" "),
        )
        .unwrap();
    }

    writeln!(out, "\n2) Kneading direction (seconds each way; + = angle rising, the only way it turns in a manual knead)").unwrap();
    for rs in &progs {
        let (mut up, mut lo) = (Turned::default(), Turned::default());
        let mut by_label: std::collections::BTreeMap<u8, Turned> = Default::default();
        for w in rs.windows(2) {
            let dt = w[1].t_ms - w[0].t_ms;
            if dt > 1300 {
                continue;
            }
            let (du, dl) = (sdelta(w[0].b[28], w[1].b[28]), sdelta(w[0].b[29], w[1].b[29]));
            if (1..=30).contains(&du.abs()) {
                up.add(du, dt);
                by_label.entry(w[1].b[18]).or_default().add(du, dt);
            }
            if (1..=30).contains(&dl.abs()) {
                lo.add(dl, dt);
            }
        }
        let labels: Vec<String> = by_label.iter().map(|(c, v)| format!("t{c}:{}/{}", v.plus / 1000, v.minus / 1000)).collect();
        writeln!(
            out,
            "   {:16} upper +{:4}s -{:4}s | lower +{:4}s -{:4}s | upper by label (+/-): {}",
            name(rs),
            up.plus / 1000,
            up.minus / 1000,
            lo.plus / 1000,
            lo.minus / 1000,
            labels.join(" "),
        )
        .unwrap();
    }

    writeln!(out, "\n3) Repeat: the lag at which the program best matches itself (upper label, lower state, zones; 5 s bins)").unwrap();
    for rs in &progs {
        let t0 = rs[0].t_ms;
        let n = ((rs[rs.len() - 1].t_ms - t0) / 5000) as usize + 1;
        let mut seq: Vec<Option<(u8, String, u8)>> = vec![None; n];
        for r in rs {
            let i = ((r.t_ms - t0) / 5000) as usize;
            if seq[i].is_none() {
                seq[i] = Some((r.b[18], lower_bits(&r.b), r.b[20]));
            }
        }
        for i in 1..n {
            if seq[i].is_none() {
                seq[i] = seq[i - 1].clone();
            }
        }
        let mut best: Vec<(f64, usize)> = (36..n.saturating_sub(36))
            .map(|lag| ((0..n - lag).filter(|i| seq[*i] == seq[*i + lag]).count() as f64 / (n - lag) as f64, lag))
            .collect();
        best.sort_by(|a, b| b.partial_cmp(a).unwrap());
        if best.len() < 3 {
            writeln!(out, "   {:16} too short to say", name(rs)).unwrap();
            continue;
        }
        let pct = |x: f64| format!("{:.0}%", x * 100.0);
        writeln!(
            out,
            "   {:16} best at {:4}s (match {}), then {}s ({}), {}s ({})",
            name(rs),
            best[0].1 * 5,
            pct(best[0].0),
            best[1].1 * 5,
            pct(best[1].0),
            best[2].1 * 5,
            pct(best[2].0),
        )
        .unwrap();
    }

    writeln!(out, "\n4) Timer: Rest & Restore, first 90 s after the scan (upper label / lower bits / upper position, 6 s bins)").unwrap();
    for source in ["auto-10-1795925305", "handoff-probe-1796095074"] {
        let Some((_, all)) = by.iter().find(|(s, _)| *s == source) else { continue };
        let rs: Vec<&Row> = running(all).into_iter().filter(|r| r.b[16] == 10).collect();
        if rs.is_empty() {
            continue;
        }
        let t0 = rs[0].t_ms;
        let mut bins: Vec<String> = Vec::new();
        for i in 0..15u64 {
            let fs: Vec<&Row> = rs.iter().copied().filter(|r| (i * 6000..(i + 1) * 6000).contains(&(r.t_ms - t0))).collect();
            if fs.is_empty() {
                continue;
            }
            let label = most_common(fs.iter().map(|r| r.b[18]))[0].0;
            let lower = most_common(fs.iter().map(|r| lower_bits(&r.b))).swap_remove(0).0;
            bins.push(format!("{label}/{lower}/{}", fs[0].b[8]));
        }
        writeln!(out, "   timer code {}: {}", rs[0].b[109] & 15, bins.join(" ")).unwrap();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_changes_take_the_shortest_way_round() {
        assert_eq!(sdelta(10, 15), 5);
        assert_eq!(sdelta(15, 10), -5);
        assert_eq!(sdelta(78, 2), 5);
        assert_eq!(sdelta(2, 78), -5);
        assert_eq!(sdelta(0, 40), 40);
        assert_eq!(sdelta(0, 41), -40);
    }

    #[test]
    fn the_lower_flags_read_low_as_an_underscore() {
        let mut b = vec![0u8; 128];
        b[72] = 0b1010_0000;
        assert_eq!(lower_bits(&b), "1_1");
        b[72] = 0b0001_1111;
        assert_eq!(lower_bits(&b), "___");
    }

    #[test]
    fn a_manual_step_reports_which_way_each_motor_turned_and_how_fast() {
        // A manual session past the scan: the upper motor turns +5 units every 200 ms
        // (25 units/s), the lower one -3 (15 units/s), for 40 frames.
        let rows: Vec<Row> = (0..40u64)
            .map(|i| {
                let mut b = vec![0u8; 128];
                b[16] = 254;
                b[18] = 1;
                b[19] = 1;
                b[22] = 2 << 1; // upper speed 2
                b[28] = (i * 5 % 81) as u8;
                b[29] = ((81 * 40 - i * 3) % 81) as u8;
                Row { source: "calibration-probe".into(), label: "L lower knead speed 1".into(), t_ms: 1000 + i * 200, b }
            })
            .collect();
        let text = manual(&rows);
        let line = text.lines().nth(2).unwrap();
        assert_eq!(
            line,
            "   calibration-prob L lower knead speed 1                           1  1  2   0  |   7.8   0.0  25.0 |   0.0   7.8  15.0"
        );
    }
}
