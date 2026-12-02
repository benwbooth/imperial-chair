//! Summarize a full-rate recording against a probe's marks file: per marked step, the range
//! and number of changes of the position bytes, or (`--dump`) the frames of matching steps.

use crate::recordings::{changes, head, read_json, read_marks, unhex};
use std::fmt::Write;
use std::path::Path;

/// Upper / lower track position, backrest, legrest, upper / lower kneading angle.
const OFFSETS: [usize; 6] = [8, 9, 10, 11, 28, 29];

type Frames = Vec<(u64, Vec<u8>)>;
type Marks = Vec<(u64, String)>;

/// The recording's frames (epoch ms, bytes) and the marks, or what is wrong with the files.
pub fn load(capture: &Path, marks: &Path) -> Result<(Frames, Marks), String> {
    let c = read_json(capture).ok_or_else(|| format!("cannot read {}", capture.display()))?;
    let t0 = c["started_at_ms"].as_u64().unwrap_or(0);
    let frames: Frames = c["raw_frames"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|f| Some((t0 + f[0].as_u64()?, unhex(f[1].as_str()?)?)))
        .filter(|(_, b)| b.len() == 128)
        .collect();
    if frames.is_empty() {
        return Err(format!("{} holds no full-rate frames", capture.display()));
    }
    let marks = read_marks(marks);
    if marks.is_empty() {
        return Err("the marks file holds no marks".into());
    }
    Ok((frames, marks))
}

/// Each mark with the time its step ends (the next mark, or just after the last frame).
fn steps<'a>(frames: &Frames, marks: &'a Marks) -> Vec<(u64, &'a str, u64)> {
    let last = frames[frames.len() - 1].0 + 1;
    marks.iter().enumerate().map(|(i, (t, label))| (*t, label.as_str(), marks.get(i + 1).map(|m| m.0).unwrap_or(last))).collect()
}

/// One line per marked step.
pub fn summary(frames: &Frames, marks: &Marks) -> String {
    let mut out = String::new();
    let heads: Vec<String> = OFFSETS.iter().map(|o| format!("b{o:<2} range  chg")).collect();
    writeln!(out, "{:44}   n | b27 b6 | {} | up lo zone", "step", heads.join(" | ")).unwrap();
    for (start, label, end) in steps(frames, marks) {
        let fs: Vec<&Vec<u8>> = frames.iter().filter(|(t, _)| start <= *t && *t < end).map(|f| &f.1).collect();
        let Some(last) = fs.last() else {
            writeln!(out, "{:44}   0", head(label, 44)).unwrap();
            continue;
        };
        let cols: Vec<String> = OFFSETS
            .iter()
            .map(|o| {
                let v: Vec<u8> = fs.iter().map(|b| b[*o]).collect();
                format!("{:3}-{:3} {:4}", v.iter().min().unwrap(), v.iter().max().unwrap(), changes(&v))
            })
            .collect();
        writeln!(out, "{:44} {:3} | {:02x} {:3} | {} | {:2} {:2} {:02x}", head(label, 44), fs.len(), last[27], last[6], cols.join(" | "), last[18], last[19], last[20]).unwrap();
    }
    out
}

/// Every `step`th frame of the steps whose label contains `want`, from one second before
/// the mark.
pub fn dump(frames: &Frames, marks: &Marks, want: &str, step: usize) -> String {
    let mut out = String::new();
    for (start, label, end) in steps(frames, marks) {
        if !label.contains(want) {
            continue;
        }
        let fs: Vec<&(u64, Vec<u8>)> = frames.iter().filter(|(t, _)| start.saturating_sub(1000) <= *t && *t < end).collect();
        writeln!(out, "== {label} frames {}", fs.len()).unwrap();
        writeln!(out, "   t(s) | b6 b27 b24 |  b8  b9 b10 b11 | b28 b29 | b18 b19 b20 | b21 b22 b23 | b44 b48 b49 b50 b51").unwrap();
        for (t, b) in fs.into_iter().step_by(step.max(1)) {
            writeln!(
                out,
                "  {:6.1} | {:2} {:02x} {:02x} | {:3} {:3} {:3} {:3} | {:3} {:3} | {:2} {:2} {:02x} | {:02x} {:02x} {:02x} | {:02x} {:02x} {:02x} {:02x} {:02x}",
                (*t as f64 - start as f64) / 1000.0,
                b[6], b[27], b[24], b[8], b[9], b[10], b[11], b[28], b[29], b[18], b[19], b[20], b[21], b[22], b[23], b[44], b[48], b[49], b[50], b[51]
            )
            .unwrap();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rig() -> (Frames, Marks) {
        // Ten frames 200 ms apart; the upper mech walks 100..=109, everything else still.
        let frames: Frames = (0..10u64)
            .map(|i| {
                let mut b = vec![0u8; 128];
                b[8] = 100 + i as u8;
                b[18] = 1;
                b[27] = 8;
                (10_000 + i * 200, b)
            })
            .collect();
        (frames, vec![(10_000, "first".into()), (11_000, "second".into()), (20_000, "after the end".into())])
    }

    #[test]
    fn each_step_gets_the_frames_up_to_the_next_mark() {
        let (frames, marks) = rig();
        let text = summary(&frames, &marks);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 4);
        assert!(lines[1].starts_with("first                                          5 | 08   0 | 100-104    4 |   0-  0    0 |"), "{}", lines[1]);
        assert!(lines[2].starts_with("second                                         5 | 08   0 | 105-109    4 |"), "{}", lines[2]);
        assert!(lines[2].ends_with(" |  1  0 00"), "{}", lines[2]);
        assert_eq!(lines[3], "after the end                                  0");
    }

    #[test]
    fn a_dump_starts_a_second_before_the_mark() {
        let (frames, marks) = rig();
        let text = dump(&frames, &marks, "second", 2);
        let lines: Vec<&str> = text.lines().collect();
        // All ten frames are within a second before the mark or after it; every second one.
        assert_eq!(lines[0], "== second frames 10");
        assert_eq!(lines.len(), 2 + 5);
        assert!(lines[2].starts_with("    -1.0 |  0 08 00 | 100   0   0   0 |"), "{}", lines[2]);
        assert!(lines[6].starts_with("     0.6 |  0 08 00 | 108 "), "{}", lines[6]);
    }
}
