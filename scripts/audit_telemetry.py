"""Check the November 2026 batch against private local files, without device access."""

import argparse
import hashlib
import json
import re
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def timing(frames):
    """Historical converter timing for this batch of active, deduplicated frames."""
    require(frames, "no frames")
    total = 600  # final frame
    previous = None
    for frame in frames:
        t = frame["t_ms"]
        require(type(t) is int and t >= 0, "invalid timestamp")
        if previous is not None:
            require(t >= previous, "timestamps out of order")
            total += min(t - previous, 15_000)
        previous = t
        status = frame["status"]
        require(status["powered_on"] and not status["paused"]
                and status["running_state"] >= 2
                and not status["shoulder_scanning"]
                and not status["shoulder_adjust_countdown"], "inactive frame")
        require(len(bytes.fromhex(frame["raw_hex"])) == 128, "invalid frame size")
    return (total + 500) // 1000


def duration(routine):
    steps = routine["steps"]
    require(steps, "empty routine")
    seconds = [step["duration_secs"] for step in steps]
    require(all(type(n) is int and n > 0 for n in seconds), "invalid stage duration")
    return sum(seconds)


def check(root, routines, export, row):
    name, counts, recorded, generated, stages, digest = row
    routine_id = export["id"]
    require(re.fullmatch(r"captured-auto-\d+-\d+", routine_id), "unexpected export ID")
    capture_id = routine_id.removeprefix("captured-")
    source = (root / "captures" / (capture_id + ".json")).read_bytes()
    record = json.loads(source)
    require(record["id"] == capture_id, "source ID mismatch")
    # The original files may predate saving the generated routine link.
    require(record.get("generated_routine_id") in (None, routine_id), "wrong link")
    require(record["program_name"] == name, "wrong program")
    frames = record["frames"]
    require(counts == f"{record['sample_count']} / {len(frames)}", "count mismatch")
    require(record["duration_secs"] == int(recorded), "capture duration mismatch")
    require(len(export["steps"]) == int(stages), "export stage count mismatch")
    matches = [item for item in routines if item["id"] == routine_id]
    require(len(matches) == 1, "missing or duplicate saved routine")
    saved = matches[0]
    seconds = timing(frames)
    require(seconds == int(generated) == duration(export) == duration(saved),
            "generated duration mismatch")
    changes = []
    if hashlib.sha256(source).hexdigest() != digest.strip("`"):
        changes.append("capture hash")
    if record.get("generated_routine_id") is None:
        changes.append("missing capture link")
    if saved["steps"] != export["steps"]:
        changes.append("saved stages")
    if {k: v for k, v in saved.items() if k != "steps"} != {
            k: v for k, v in export.items() if k != "steps"}:
        changes.append("saved metadata")
    return seconds, changes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, help="directory with captures/ and routines.json")
    args = parser.parse_args()
    routines = json.loads((args.root / "routines.json").read_bytes())
    exports = json.loads((DOCS / "telemetry-routines.json").read_bytes())
    rows = {}
    for line in (DOCS / "telemetry-analysis.md").read_text().splitlines():
        if line.startswith("| ") and re.search(r"`[0-9a-f]{64}`", line):
            row = [s.strip() for s in line.strip("|").split("|")]
            require(row[0] not in rows, "duplicate inventory row")
            rows[row[0]] = row
    require(len(rows) == len(exports) == len({e["id"] for e in exports}) == 12,
            "expected 12 distinct inventory entries and exports")
    errors = changed = 0
    for export in exports:
        name = export["name"].removeprefix("Telemetry: ")
        try:
            seconds, changes = check(args.root, routines, export, rows.pop(name))
        except (OSError, KeyError, ValueError, TypeError) as exc:
            errors += 1
            print(f"{name}: ERROR {exc}")
            continue
        changed += bool(changes)
        detail = "changed " + ", ".join(changes) if changes else "matches review"
        print(f"{name}: {seconds}s, {detail}")
    print(f"{len(exports)} reviewed, {errors} errors, {changed} changed")
    return 1 if errors else 2 if changed else 0


if __name__ == "__main__":
    raise SystemExit(main())
