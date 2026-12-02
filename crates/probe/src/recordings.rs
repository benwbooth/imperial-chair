//! Every recorded status frame, with where it came from: the server's own recordings
//! (`captures/*.json`) and the probes' recordings with their marks
//! (`probes/<name>.capture.json` + `<name>.marks.jsonl`).

use serde_json::Value;
use std::path::{Path, PathBuf};

/// One recorded 128-byte status frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The recording's file name without `.json` / `.capture.json`.
    pub source: String,
    /// What was going on: the probe's last mark, a capture segment, `builtin <program>`
    /// for the coarse Nov 28 recordings, or `-`.
    pub label: String,
    /// Milliseconds since 1970.
    pub t_ms: u64,
    pub b: Vec<u8>,
}

/// Where the server keeps its data (`captures/`, `probes/`).
pub fn default_root() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config/imperial-chair")
}

pub fn unhex(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len() / 2).map(|i| u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()).collect()
}

pub fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// The probe's marks: `(t_ms, label)` in file order.
pub fn read_marks(path: &Path) -> Vec<(u64, String)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|m| Some((m["t_ms"].as_u64()?, m["label"].as_str()?.to_string())))
        .collect()
}

/// Files in `dir` whose name ends with `suffix`, sorted by name.
fn files(dir: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(suffix)))
        .collect();
    out.sort();
    out
}

fn name_without(path: &Path, suffix: &str) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    name.strip_suffix(suffix).unwrap_or(&name).to_string()
}

/// Every recorded frame under `root`, recording by recording, in time order within each.
///
/// After the server has reconnected to the chair within one process it stores every frame
/// twice (identical, 0-1 ms apart). Those copies are dropped unless `keep_copies`: an
/// identical frame less than 30 ms after the last one can only be such a copy, because the
/// chair answers one poll with one frame and polls are 150 ms apart.
pub fn load_all(root: &Path, keep_copies: bool) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let push = |out: &mut Vec<Row>, first_of_source: usize, row: Row| {
        if row.b.len() != 128 {
            return;
        }
        if !keep_copies && out.len() > first_of_source {
            let last = &out[out.len() - 1];
            if row.t_ms.saturating_sub(last.t_ms) < 30 && row.b == last.b {
                return;
            }
        }
        out.push(row);
    };

    for path in files(&root.join("captures"), ".json") {
        let Some(c) = read_json(&path) else { continue };
        let source = name_without(&path, ".json");
        let t0 = c["started_at_ms"].as_u64().unwrap_or(0);
        let first = out.len();
        let raw = c["raw_frames"].as_array().filter(|a| !a.is_empty());
        if let Some(raw) = raw {
            let segments: Vec<(u64, u64, String)> = c["segments"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|s| Some((s["start_ms"].as_u64()?, s["end_ms"].as_u64()?, s["label"].as_str()?.to_string())))
                        .collect()
                })
                .unwrap_or_default();
            for f in raw {
                let (Some(t), Some(b)) = (f[0].as_u64(), f[1].as_str().and_then(unhex)) else { continue };
                let label = segments.iter().find(|(a, e, _)| *a <= t && t < *e).map(|s| s.2.clone()).unwrap_or_else(|| "-".into());
                push(&mut out, first, Row { source: source.clone(), label, t_ms: t0 + t, b });
            }
        } else {
            let label = format!("builtin {}", c["program_name"].as_str().unwrap_or("None"));
            for f in c["frames"].as_array().map(Vec::as_slice).unwrap_or_default() {
                let (Some(t), Some(b)) = (f["t_ms"].as_u64(), f["raw_hex"].as_str().and_then(|h| unhex(&h.replace(' ', "")))) else { continue };
                push(&mut out, first, Row { source: source.clone(), label: label.clone(), t_ms: t0 + t, b });
            }
        }
    }

    for path in files(&root.join("probes"), ".capture.json") {
        let Some(c) = read_json(&path) else { continue };
        let source = name_without(&path, ".capture.json");
        let t0 = c["started_at_ms"].as_u64().unwrap_or(0);
        let marks = read_marks(&path.with_file_name(format!("{source}.marks.jsonl")));
        let first = out.len();
        for f in c["raw_frames"].as_array().map(Vec::as_slice).unwrap_or_default() {
            let (Some(t), Some(b)) = (f[0].as_u64(), f[1].as_str().and_then(unhex)) else { continue };
            let label = marks.iter().take_while(|(mt, _)| *mt <= t0 + t).last().map(|m| m.1.clone()).unwrap_or_else(|| "-".into());
            push(&mut out, first, Row { source: source.clone(), label, t_ms: t0 + t, b });
        }
    }
    out
}

/// Counts of the values seen, most frequent first; equal counts stay in the order first
/// seen.
pub fn most_common<T: PartialEq + Clone>(values: impl IntoIterator<Item = T>) -> Vec<(T, usize)> {
    let mut counts: Vec<(T, usize)> = Vec::new();
    for v in values {
        match counts.iter_mut().find(|(x, _)| *x == v) {
            Some(c) => c.1 += 1,
            None => counts.push((v, 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    counts
}

/// How often consecutive values differ.
pub fn changes<T: PartialEq>(values: &[T]) -> usize {
    values.windows(2).filter(|w| w[0] != w[1]).count()
}

/// The first `n` characters.
pub fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Round half to even, as the figures in docs/status-frame.md were rounded.
pub fn round_half_even(x: f64) -> i64 {
    let floor = x.floor();
    let diff = x - floor;
    let f = floor as i64;
    if diff > 0.5 || (diff == 0.5 && f % 2 != 0) {
        f + 1
    } else {
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn loads_both_kinds_of_recording_with_their_labels() {
        let root = std::env::temp_dir().join(format!("imperial-probe-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("captures")).unwrap();
        std::fs::create_dir_all(root.join("probes")).unwrap();
        let frame = |v: u8| hex(&[v; 128]);
        // A coarse recording (frames with spaced hex), a full-rate one with a copy and a
        // short frame, and a probe recording with marks.
        let spaced = frame(1).as_bytes().chunks(2).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(" ");
        std::fs::write(
            root.join("captures/auto-2-100.json"),
            serde_json::json!({ "started_at_ms": 1000, "program_name": "Breathe", "frames": [{ "t_ms": 5, "raw_hex": spaced }] }).to_string(),
        )
        .unwrap();
        std::fs::write(
            root.join("captures/auto-1-200.json"),
            serde_json::json!({ "started_at_ms": 2000, "raw_frames": [[0, frame(2)], [1, frame(2)], [180, frame(2)], [360, "00"]],
                "segments": [{ "start_ms": 100, "end_ms": 300, "label": "Airbag: Shoulder" }] })
            .to_string(),
        )
        .unwrap();
        std::fs::write(root.join("probes/x-probe-1.capture.json"), serde_json::json!({ "started_at_ms": 5000, "raw_frames": [[0, frame(3)], [500, frame(4)]] }).to_string())
            .unwrap();
        std::fs::write(root.join("probes/x-probe-1.marks.jsonl"), "{\"t_ms\": 5400, \"label\": \"step one\"}\n{\"t_ms\": 9000, \"label\": \"later\"}\n").unwrap();

        let rows = load_all(&root, false);
        let got: Vec<(&str, &str, u64, u8)> = rows.iter().map(|r| (r.source.as_str(), r.label.as_str(), r.t_ms, r.b[0])).collect();
        assert_eq!(
            got,
            vec![
                ("auto-1-200", "-", 2000, 2),
                ("auto-1-200", "Airbag: Shoulder", 2180, 2),
                ("auto-2-100", "builtin Breathe", 1005, 1),
                ("x-probe-1", "-", 5000, 3),
                ("x-probe-1", "step one", 5500, 4),
            ]
        );
        // With the copies kept, the frame stored twice is there twice.
        assert_eq!(load_all(&root, true).len(), 6);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn helpers_behave_like_the_figures_in_the_docs_expect() {
        assert_eq!(most_common([3, 1, 3, 2, 1, 3]), vec![(3, 3), (1, 2), (2, 1)]);
        assert_eq!(most_common(["b", "a", "a", "b"]), vec![("b", 2), ("a", 2)]);
        assert_eq!(changes(&[1, 1, 2, 2, 1]), 2);
        assert_eq!(head("Neck & Shoulder", 6), "Neck &");
        assert_eq!([0.5, 1.5, 2.5, 2.4, 2.6, 20.5].map(round_half_even), [0, 2, 2, 2, 3, 20]);
    }
}
