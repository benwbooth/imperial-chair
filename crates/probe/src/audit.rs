//! Account for every bit of the 128-byte status frame across all recordings.
//!
//! Loads every recording (see [`crate::recordings`]) and reports which bits ever change and
//! which of those the byte map in docs/status-frame.md does not explain.
//!
//!   audit-bits                 summary of unexplained bits
//!   audit-bits --all           the same, counting the bits the audit itself attributed
//!   audit-bits --byte N [...]  per-context detail for the given bytes
//!   audit-bits --lower         every byte/bit that differs between known lower techniques

use crate::recordings::{changes, head, most_common, Row};
use std::fmt::Write;

/// Bits the byte map explains (docs/status-frame.md plus the vendor decoder in status.rs).
const KNOWN: &[(usize, u8)] = &[
    (0, 0xFF), (1, 0xFF), (2, 0xFF), (3, 0xFF), (4, 0xFF), (5, 0xFF), (6, 0xFF),
    (8, 0xFF), (9, 0xFF), (10, 0xFF), (11, 0xFF),
    (16, 0xFF), (17, 0x7E), (18, 0xFF), (19, 0xFF), (20, 0xFF),
    (21, 0xC0), (22, 0xFF), (23, 0xFF), (24, 0x2F), (25, 0x08), (27, 0x0F), (28, 0xFF), (29, 0xFF),
    (32, 0x03), (33, 0x40), (34, 0xF0), (35, 0x0F), (37, 0x02),
    (40, 0x3F), (41, 0xFE), (42, 0x03), (44, 0x3F), (46, 0xFF), (47, 0xFF),
    (48, 0x3C), (49, 0x03), (50, 0xC0), (51, 0x03),
    (68, 0x33), (69, 0x05), (70, 0xF9), (71, 0x03), (72, 0xFF), (73, 0xA0),
    (76, 0x33), (77, 0x05), (78, 0xF9), (79, 0x03),
    (100, 0x4A), (101, 0x50), (108, 0x0F), (109, 0x0F),
    (114, 0xE0), (115, 0x38), (116, 0xF8), (117, 0xFF), (118, 0x1F), (119, 0x08),
];

/// Bits this audit attributed (docs/status-frame.md, "Bit audit"). `--all` counts them as
/// unexplained again.
const AUDITED: &[(usize, u8)] = &[
    (21, 0x1B), (24, 0x10), (26, 0x97), (27, 0x70), (30, 0x08), (32, 0x18), (37, 0xD4), (48, 0x03),
    (57, 0x02), (60, 0x01), (68, 0x04), (69, 0xC0), (70, 0x06), (73, 0x5F), (74, 0xFF), (75, 0xFF),
    (76, 0xCC), (77, 0xFA), (78, 0x06), (79, 0x44), (93, 0x02), (112, 0x03), (120, 0x07), (121, 0x80), (122, 0x03),
];

/// The steps of the 2026-11-30 probes in which the lower mech's technique is known.
const LOWER_STEPS: &[(&str, &str, &str)] = &[
    ("lower off, upper knead whole", "track-probe-1796089910", "B1 upper-only knead, whole track"),
    ("lower knead whole", "track-probe-1796089910", "B3 lower-only knead, whole track"),
    ("lower knead point", "track-probe-1796089910", "B4 lower-only knead, point"),
    ("lower tap whole", "track-probe-1796089910", "B5 lower-only tap, whole track"),
    ("lower knock whole", "track-probe-1796089910", "B5 lower-only knock, whole track"),
    ("lower sync whole", "track-probe-1796089910", "B5 lower-only sync, whole track"),
    ("lower tap point", "settings-probe-1796090905", "S lower tap point (baseline)"),
];

/// The mask of explained bits per byte; with `audited`, including what the audit attributed.
pub fn known_masks(audited: bool) -> [u8; 128] {
    let mut m = [0u8; 128];
    for (i, mask) in KNOWN {
        m[*i] |= mask;
    }
    if audited {
        for (i, mask) in AUDITED {
            m[*i] |= mask;
        }
    }
    m
}

fn bits(mask: u8) -> String {
    (0..8).filter(|k| mask >> k & 1 == 1).map(|k| k.to_string()).collect::<Vec<_>>().join(",")
}

fn shown(counts: &[(u8, usize)], n: usize) -> String {
    counts.iter().take(n).map(|(v, c)| format!("{v:02x}:{c}")).collect::<Vec<_>>().join(" ")
}

/// Which bits change at all, and which of those the byte map does not explain.
pub fn summary(rows: &[Row], known: &[u8; 128]) -> String {
    let mut out = String::new();
    let mut ones = [[0usize; 8]; 128];
    for r in rows {
        for (i, v) in r.b.iter().enumerate() {
            for (k, count) in ones[i].iter_mut().enumerate() {
                *count += (v >> k & 1) as usize;
            }
        }
    }
    let n = rows.len();
    let mut sources: Vec<&str> = rows.iter().map(|r| r.source.as_str()).collect();
    sources.sort_unstable();
    sources.dedup();
    writeln!(out, "{n} frames from {} recordings", sources.len()).unwrap();
    let (mut never, mut always, mut known_bits) = (0usize, 0usize, 0u32);
    let mut unknown: Vec<(usize, u8)> = Vec::new();
    for i in 0..128 {
        let mut vary = 0u8;
        for k in 0..8 {
            match ones[i][k] {
                0 => never += 1,
                c if c == n => always += 1,
                _ => vary |= 1 << k,
            }
        }
        known_bits += (vary & known[i]).count_ones();
        let extra = vary & !known[i];
        if extra != 0 {
            unknown.push((i, extra));
        }
    }
    let total_unknown: u32 = unknown.iter().map(|(_, e)| e.count_ones()).sum();
    writeln!(out, "bits never set: {never}   always set: {always}   changing and explained: {known_bits}   changing and NOT explained: {total_unknown}").unwrap();
    writeln!(out, "\nbyte  unexplained bits   distinct values (all recordings)").unwrap();
    for (i, extra) in unknown {
        let vals = most_common(rows.iter().map(|r| r.b[i] & extra));
        writeln!(out, "{i:4}  {:16}   {}{}", bits(extra), shown(&vals, 10), if vals.len() > 10 { " ..." } else { "" }).unwrap();
    }
    out
}

/// What each of the given bytes held in every recording and step.
pub fn detail(rows: &[Row], offsets: &[usize], known: &[u8; 128]) -> String {
    let mut out = String::new();
    for &i in offsets.iter().filter(|i| **i < 128) {
        writeln!(out, "\n=== byte {i} (known mask {:02x}) ===", known[i]).unwrap();
        let mut by: Vec<((&str, &str), Vec<u8>)> = Vec::new();
        for r in rows {
            let key = (r.source.as_str(), r.label.as_str());
            // Recordings come one after another, so a step seen before is nearly always the
            // last one; look from the back.
            match by.iter_mut().rev().find(|(k, _)| *k == key) {
                Some((_, v)) => v.push(r.b[i]),
                None => by.push((key, vec![r.b[i]])),
            }
        }
        for ((source, label), v) in by {
            let vals = most_common(v.iter().copied());
            if vals.len() == 1 && vals[0].0 == 0 {
                continue;
            }
            writeln!(out, "{:26} {:44} n={:4} chg={:4}  {}", head(source, 26), head(label, 44), v.len(), changes(&v), shown(&vals, 8)).unwrap();
        }
    }
    out
}

/// Every bit that differs between steps in which the lower mech's technique is known.
pub fn lower(rows: &[Row], known: &[u8; 128]) -> String {
    let mut out = String::new();
    let mut groups: Vec<(&str, Vec<&Vec<u8>>)> = Vec::new();
    for (name, source, label) in LOWER_STEPS {
        let frames: Vec<&Vec<u8>> = rows.iter().filter(|r| r.source == *source && r.label == *label).map(|r| &r.b).collect();
        // Skip the first ~1.3 s while the change takes effect.
        let frames: Vec<&Vec<u8>> = frames.into_iter().skip(8).collect();
        writeln!(out, "{name:30} {} frames", frames.len()).unwrap();
        groups.push((name, frames));
    }
    writeln!(out, "\nPer bit: share of frames with the bit set, and changes per 100 frames, in each step.").unwrap();
    writeln!(out, "Only bits where some pair of steps differs are listed.\n").unwrap();
    let heads: Vec<String> = groups.iter().map(|(n, _)| format!("{:>12}", n.chars().skip(6).take(12).collect::<String>())).collect();
    writeln!(out, "byte.bit  {}", heads.join("  ")).unwrap();
    for i in 0..128 {
        for k in 0..8 {
            let mut share: Vec<f64> = Vec::new();
            let mut rate: Vec<f64> = Vec::new();
            for (_, frames) in &groups {
                let v: Vec<u8> = frames.iter().map(|b| b[i] >> k & 1).collect();
                if v.is_empty() {
                    share.push(0.0);
                    rate.push(0.0);
                    continue;
                }
                share.push(v.iter().map(|x| *x as usize).sum::<usize>() as f64 / v.len() as f64);
                rate.push(100.0 * changes(&v) as f64 / v.len() as f64);
            }
            let spread = |x: &[f64]| x.iter().cloned().fold(f64::MIN, f64::max) - x.iter().cloned().fold(f64::MAX, f64::min);
            if spread(&share) < 0.08 && spread(&rate) < 4.0 {
                continue;
            }
            let tag = if known[i] >> k & 1 == 1 { "" } else { "  <-- not in the byte map" };
            let cells: Vec<String> = share.iter().zip(&rate).map(|(s, r)| format!("{s:5.2}/{r:5.1} ")).collect();
            writeln!(out, "{i:4}.{k}    {}{tag}", cells.join("  ")).unwrap();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(source: &str, label: &str, set: &[(usize, u8)]) -> Row {
        let mut b = vec![0u8; 128];
        for (i, v) in set {
            b[*i] = *v;
        }
        Row { source: source.into(), label: label.into(), t_ms: 0, b }
    }

    #[test]
    fn the_summary_lists_only_changing_bits_the_map_does_not_explain() {
        // Byte 8 (explained) changes, byte 60 bit 0 (audited) changes, byte 90 bit 3
        // (unexplained) changes, byte 91 is constant.
        let rows = vec![
            row("a", "-", &[(8, 1), (60, 1), (90, 8), (91, 0xFF)]),
            row("a", "-", &[(8, 2), (60, 0), (90, 0), (91, 0xFF)]),
            row("b", "-", &[(8, 3), (60, 0), (90, 8), (91, 0xFF)]),
        ];
        let text = summary(&rows, &known_masks(true));
        assert!(text.starts_with("3 frames from 2 recordings\n"), "{text}");
        assert!(text.contains("always set: 8 "), "{text}");
        assert!(text.contains("changing and explained: 3   changing and NOT explained: 1\n"), "{text}");
        assert!(text.ends_with("  90  3                  08:2 00:1\n"), "{text}");
        // Without the audit's own attributions byte 60 is unexplained again.
        assert!(summary(&rows, &known_masks(false)).contains("changing and NOT explained: 2\n"));
    }

    #[test]
    fn the_detail_goes_step_by_step_and_skips_steps_where_the_byte_is_zero() {
        let rows = vec![row("a", "one", &[(90, 8)]), row("a", "one", &[(90, 0)]), row("a", "two", &[]), row("b", "one", &[(90, 8)])];
        let text = detail(&rows, &[90], &known_masks(true));
        assert_eq!(
            text,
            "\n=== byte 90 (known mask 00) ===\n\
             a                          one                                          n=   2 chg=   1  08:1 00:1\n\
             b                          one                                          n=   1 chg=   0  08:1\n"
        );
    }
}
