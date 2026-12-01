#!/usr/bin/env python3
"""Summarize a full-rate capture against a track_probe marks file.

Usage: analyze_marks.py CAPTURE.json MARKS.jsonl [--dump "label substring" [step]]
Prints, per marked step, the range and number of changes of the candidate position bytes.
"""
import json
import sys

OFFS = [8, 9, 10, 11, 28, 29]


def load(capture, marks):
    d = json.load(open(capture))
    t0 = d["started_at_ms"]
    frames = [(t0 + t, bytes.fromhex(h)) for t, h in d["raw_frames"]]
    ms = [json.loads(line) for line in open(marks)]
    return frames, ms


def main():
    capture, marks = sys.argv[1], sys.argv[2]
    frames, ms = load(capture, marks)
    ends = [m["t_ms"] for m in ms[1:]] + [frames[-1][0] + 1]
    if "--dump" in sys.argv:
        i = sys.argv.index("--dump")
        want = sys.argv[i + 1]
        step = int(sys.argv[i + 2]) if len(sys.argv) > i + 2 else 3
        for m, end in zip(ms, ends):
            if want not in m["label"]:
                continue
            fs = [(t, b) for t, b in frames if m["t_ms"] - 1000 <= t < end]
            print("==", m["label"], "frames", len(fs))
            print("   t(s) | b6 b27 b24 |  b8  b9 b10 b11 | b28 b29 | b18 b19 b20 | b21 b22 b23 | b44 b48 b49 b50 b51")
            for t, b in fs[::step]:
                print(f"  {(t - m['t_ms']) / 1000:6.1f} | {b[6]:2d} {b[27]:02x} {b[24]:02x} | {b[8]:3d} {b[9]:3d} {b[10]:3d} {b[11]:3d} | "
                      f"{b[28]:3d} {b[29]:3d} | {b[18]:2d} {b[19]:2d} {b[20]:02x} | {b[21]:02x} {b[22]:02x} {b[23]:02x} | "
                      f"{b[44]:02x} {b[48]:02x} {b[49]:02x} {b[50]:02x} {b[51]:02x}")
        return
    print(f"{'step':44s}   n | b27 b6 | " + " | ".join(f"b{o:<2d} range  chg" for o in OFFS) + " | up lo zone")
    for m, end in zip(ms, ends):
        fs = [b for t, b in frames if m["t_ms"] <= t < end]
        if not fs:
            print(f"{m['label'][:44]:44s}   0")
            continue
        cols = []
        for o in OFFS:
            v = [b[o] for b in fs]
            chg = sum(1 for a, c in zip(v, v[1:]) if a != c)
            cols.append(f"{min(v):3d}-{max(v):3d} {chg:4d}")
        last = fs[-1]
        print(f"{m['label'][:44]:44s} {len(fs):3d} | {last[27]:02x} {last[6]:3d} | " + " | ".join(cols)
              + f" | {last[18]:2d} {last[19]:2d} {last[20]:02x}")


if __name__ == "__main__":
    main()
