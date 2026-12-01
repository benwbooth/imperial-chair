#!/usr/bin/env python3
"""Account for every bit of the 128-byte status frame across all recordings.

Loads every built-in recording (~/.config/imperial-chair/captures) and every probe recording
(~/.config/imperial-chair/probes, with its marks), then reports which bits ever change and
which of those the byte map in docs/status-frame.md does not explain.

Usage:
  audit_bits.py                 summary of unexplained bits
  audit_bits.py --all           the same, counting the bits the audit itself attributed
  audit_bits.py --byte N [...]  per-context detail for the given bytes
  audit_bits.py --lower         every byte/bit that differs between known lower techniques
"""
import collections
import glob
import json
import os
import sys

ROOT = os.path.expanduser("~/.config/imperial-chair")

# Bits the byte map explains (docs/status-frame.md plus the vendor decoder in status.rs).
KNOWN = {
    0: 0xFF, 1: 0xFF, 2: 0xFF, 3: 0xFF, 4: 0xFF, 5: 0xFF, 6: 0xFF,
    8: 0xFF, 9: 0xFF, 10: 0xFF, 11: 0xFF,
    16: 0xFF, 17: 0x7E, 18: 0xFF, 19: 0xFF, 20: 0xFF,
    21: 0xC0, 22: 0xFF, 23: 0xFF, 24: 0x2F, 25: 0x08, 27: 0x0F, 28: 0xFF, 29: 0xFF,
    32: 0x03, 33: 0x40, 34: 0xF0, 35: 0x0F, 37: 0x02,
    40: 0x3F, 41: 0xFE, 42: 0x03, 44: 0x3F, 46: 0xFF, 47: 0xFF,
    48: 0x3C, 49: 0x03, 50: 0xC0, 51: 0x03,
    68: 0x33, 69: 0x05, 70: 0xF9, 71: 0x03, 72: 0xFF, 73: 0xA0,
    76: 0x33, 77: 0x05, 78: 0xF9, 79: 0x03,
    100: 0x4A, 101: 0x50, 108: 0x0F, 109: 0x0F,
    114: 0xE0, 115: 0x38, 116: 0xF8, 117: 0xFF, 118: 0x1F, 119: 0x08,
}

# Bits this audit attributed (docs/status-frame.md, "Bit audit"). Pass --all to count them as
# unexplained again.
AUDITED = {
    21: 0x1B, 24: 0x10, 26: 0x97, 27: 0x70, 30: 0x08, 32: 0x18, 37: 0xD4, 48: 0x03,
    57: 0x02, 60: 0x01, 68: 0x04, 69: 0xC0, 70: 0x06, 73: 0x5F, 74: 0xFF, 75: 0xFF,
    76: 0xCC, 77: 0xFA, 78: 0x06, 79: 0x44, 93: 0x02, 112: 0x03, 120: 0x07, 121: 0x80, 122: 0x03,
}


def load_all():
    """Returns [(source, context, t_ms, frame_bytes)] for every recorded frame."""
    out = []
    for p in sorted(glob.glob(f"{ROOT}/captures/*.json")):
        c = json.load(open(p))
        name = os.path.basename(p)[:-5]
        t0 = c["started_at_ms"]
        if c.get("raw_frames"):
            segs = c.get("segments") or []
            for t, h in c["raw_frames"]:
                label = next((s["label"] for s in segs if s["start_ms"] <= t < s["end_ms"]), "-")
                out.append((name, label, t0 + t, bytes.fromhex(h)))
        else:
            for f in c.get("frames") or []:
                b = bytes.fromhex(f["raw_hex"].replace(" ", ""))
                out.append((name, f"builtin {c.get('program_name')}", t0 + f["t_ms"], b))
    for p in sorted(glob.glob(f"{ROOT}/probes/*.capture.json")):
        c = json.load(open(p))
        name = os.path.basename(p)[: -len(".capture.json")]
        t0 = c["started_at_ms"]
        marks_path = p.replace(".capture.json", ".marks.jsonl")
        marks = [json.loads(line) for line in open(marks_path)] if os.path.exists(marks_path) else []
        for t, h in c["raw_frames"]:
            label = "-"
            for m in marks:
                if m["t_ms"] <= t0 + t:
                    label = m["label"]
                else:
                    break
            out.append((name, label, t0 + t, bytes.fromhex(h)))
    return [r for r in out if len(r[3]) == 128]


def bits(mask):
    return ",".join(str(i) for i in range(8) if mask >> i & 1)


def summary(rows):
    ones = [[0] * 8 for _ in range(128)]
    for _, _, _, b in rows:
        for i in range(128):
            v = b[i]
            if v:
                for k in range(8):
                    if v >> k & 1:
                        ones[i][k] += 1
    n = len(rows)
    print(f"{n} frames from {len({r[0] for r in rows})} recordings")
    never, always, known_bits, unknown = 0, 0, 0, []
    for i in range(128):
        vary = 0
        for k in range(8):
            c = ones[i][k]
            if c == 0:
                never += 1
            elif c == n:
                always += 1
            else:
                vary |= 1 << k
        known_bits += bin(vary & KNOWN.get(i, 0)).count("1")
        extra = vary & ~KNOWN.get(i, 0)
        if extra:
            unknown.append((i, extra, vary))
    total_unknown = sum(bin(e).count("1") for _, e, _ in unknown)
    print(f"bits never set: {never}   always set: {always}   changing and explained: {known_bits}   "
          f"changing and NOT explained: {total_unknown}")
    print("\nbyte  unexplained bits   distinct values (all recordings)")
    for i, extra, vary in unknown:
        vals = collections.Counter(b[i] & extra for _, _, _, b in rows)
        shown = " ".join(f"{v:02x}:{c}" for v, c in vals.most_common(10))
        print(f"{i:4d}  {bits(extra):16s}   {shown}{' ...' if len(vals) > 10 else ''}")
    return unknown


def detail(rows, offs):
    for i in offs:
        print(f"\n=== byte {i} (known mask {KNOWN.get(i, 0):02x}) ===")
        by = collections.OrderedDict()
        for src, label, _, b in rows:
            by.setdefault((src, label), []).append(b[i])
        for (src, label), v in by.items():
            vals = collections.Counter(v)
            if len(vals) == 1 and next(iter(vals)) == 0:
                continue
            chg = sum(1 for a, c in zip(v, v[1:]) if a != c)
            shown = " ".join(f"{x:02x}:{c}" for x, c in vals.most_common(8))
            print(f"{src[:26]:26s} {label[:44]:44s} n={len(v):4d} chg={chg:4d}  {shown}")


LOWER_STEPS = {
    "lower off, upper knead whole": ("track-probe-1796089910", "B1 upper-only knead, whole track"),
    "lower knead whole": ("track-probe-1796089910", "B3 lower-only knead, whole track"),
    "lower knead point": ("track-probe-1796089910", "B4 lower-only knead, point"),
    "lower tap whole": ("track-probe-1796089910", "B5 lower-only tap, whole track"),
    "lower knock whole": ("track-probe-1796089910", "B5 lower-only knock, whole track"),
    "lower sync whole": ("track-probe-1796089910", "B5 lower-only sync, whole track"),
    "lower tap point": ("settings-probe-1796090905", "S lower tap point (baseline)"),
}


def lower(rows):
    groups = {}
    for name, (src, label) in LOWER_STEPS.items():
        fs = [b for s, lab, _, b in rows if s == src and lab == label]
        groups[name] = fs[8:]  # skip the first ~1.3 s while the change takes effect
        print(f"{name:30s} {len(groups[name])} frames")
    names = list(groups)
    print("\nPer bit: share of frames with the bit set, and changes per 100 frames, in each step.")
    print("Only bits where some pair of steps differs are listed.\n")
    print("byte.bit  " + "  ".join(f"{n[6:18]:>12s}" for n in names))
    for i in range(128):
        for k in range(8):
            share, rate = [], []
            for n in names:
                v = [b[i] >> k & 1 for b in groups[n]]
                if not v:
                    share.append(0.0)
                    rate.append(0.0)
                    continue
                share.append(sum(v) / len(v))
                rate.append(100 * sum(1 for a, c in zip(v, v[1:]) if a != c) / len(v))
            if max(share) - min(share) < 0.08 and max(rate) - min(rate) < 4:
                continue
            tag = "" if KNOWN.get(i, 0) >> k & 1 else "  <-- not in the byte map"
            print(f"{i:4d}.{k}    " + "  ".join(f"{s:5.2f}/{r:5.1f} " for s, r in zip(share, rate)) + tag)


def main():
    if "--all" not in sys.argv:
        for i, mask in AUDITED.items():
            KNOWN[i] = KNOWN.get(i, 0) | mask
    rows = load_all()
    if "--byte" in sys.argv:
        detail(rows, [int(x) for x in sys.argv[sys.argv.index("--byte") + 1:]])
    elif "--lower" in sys.argv:
        lower(rows)
    else:
        summary(rows)


if __name__ == "__main__":
    main()
