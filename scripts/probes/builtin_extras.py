#!/usr/bin/env python3
"""What the built-in recordings hold beyond the mechs' techniques.

Reads the same recordings as audit_bits.py and prints, per program:
  1. recline: backrest / legrest ranges, motor time and resting poses
  2. kneading direction of each mech (and, with --manual, the same for manual sessions,
     where the technique is known, with the turning rate per speed level)
  3. the lag at which the program repeats itself
  4. the first 90 s of Rest & Restore at the 30-minute and the 10-minute timer

Usage: builtin_extras.py [--manual]
"""
import collections
import sys

import audit_bits as ab


def lower_bits(b):
    return "".join("_" if not b[72] >> i & 1 else "1" for i in (7, 6, 5))


def sdelta(a, b):
    """Signed change of a kneading angle (0..=80 per turn), shortest way round."""
    d = (b - a) % 81
    return d if d <= 40 else d - 81


def running(rs):
    return [r for r in rs if r[3][24] & 0x0F == 3 and r[3][27] & 7 == 0 and r[3][6] == 0]


def manual(by):
    print("Kneading direction and rate in manual sessions after the scan (+ = angle rising, units/s)")
    print(f"   {'recording':16s} {'step':46s} up lo spU spL | upper +s   -s  rate | lower +s   -s  rate")
    steps = collections.OrderedDict()
    for src, rs in by.items():
        for _, label, t, b in rs:
            steps.setdefault((src, label), []).append((t, b))
    for (src, label), fs in steps.items():
        if len(fs) < 25:
            continue
        mid = fs[len(fs) // 2][1]
        if mid[16] != 254 or mid[27] & 7:
            continue
        up, lo, ur, lr = collections.Counter(), collections.Counter(), [], []
        for (t0, a), (t1, b) in zip(fs, fs[1:]):
            dt = t1 - t0
            if not 100 <= dt <= 400:
                continue
            du, dl = sdelta(a[28], b[28]), sdelta(a[29], b[29])
            if du:
                up["+" if du > 0 else "-"] += dt
                ur.append(abs(du) / dt * 1000)
            if dl:
                lo["+" if dl > 0 else "-"] += dt
                lr.append(abs(dl) / dt * 1000)
        if not up and not lo:
            continue
        med = lambda x: sorted(x)[len(x) // 2] if x else 0
        sp_u, sp_l = mid[22] >> 1 & 7, (mid[22] >> 7) | ((mid[23] & 3) << 1)
        print(f"   {src[:16]:16s} {label[:46]:46s} {mid[18]:2d} {mid[19]:2d}  {sp_u}   {sp_l}  | "
              f"{up['+'] / 1000:5.1f} {up['-'] / 1000:5.1f} {med(ur):5.1f} | {lo['+'] / 1000:5.1f} {lo['-'] / 1000:5.1f} {med(lr):5.1f}")


def main():
    by = collections.OrderedDict()
    for r in ab.load_all():
        by.setdefault(r[0], []).append(r)
    if "--manual" in sys.argv:
        manual(by)
        return
    progs = [(s, running(rs)) for s, rs in by.items()
             if s.startswith("auto-") and not s.startswith("auto-254") and len(rs) > 300 and s != "auto-8-1795984158"]

    print("1) Recline: backrest b10 / legrest b11 (0-200), motor time, resting poses of 20 s or more")
    for _, rs in progs:
        moving = lambda mask: sum(min(rs[k][2] - rs[k - 1][2], 3000) for k in range(1, len(rs)) if rs[k][3][48] & mask) / 1000
        poses, start = [], 0
        for k in range(1, len(rs) + 1):
            if k == len(rs) or abs(rs[k][3][10] - rs[start][3][10]) > 3 or abs(rs[k][3][11] - rs[start][3][11]) > 3:
                if rs[k - 1][2] - rs[start][2] >= 20000:
                    poses.append((rs[start][3][10], rs[start][3][11], round((rs[k - 1][2] - rs[start][2]) / 1000)))
                start = k
        b10, b11 = [r[3][10] for r in rs], [r[3][11] for r in rs]
        print(f"   {rs[0][1][8:][:16]:16s} backrest {min(b10):3d}-{max(b10):3d} moving {moving(0x0C):4.0f}s | "
              f"legrest {min(b11):3d}-{max(b11):3d} moving {moving(0x30):4.0f}s | zero-g field {sorted({r[3][32] & 3 for r in rs})} | "
              f"{len(poses):2d} poses: " + " ".join(f"{a}/{b}({d}s)" for a, b, d in poses[:8]))

    print("\n2) Kneading direction (seconds each way; + = angle rising, the only way it turns in a manual knead)")
    for _, rs in progs:
        up, lo, by_label = collections.Counter(), collections.Counter(), collections.defaultdict(collections.Counter)
        for k in range(1, len(rs)):
            dt = rs[k][2] - rs[k - 1][2]
            if dt > 1300:
                continue
            a, b = rs[k - 1][3], rs[k][3]
            du, dl = sdelta(a[28], b[28]), sdelta(a[29], b[29])
            if 1 <= abs(du) <= 30:
                up["+" if du > 0 else "-"] += dt
                by_label[b[18]]["+" if du > 0 else "-"] += dt
            if 1 <= abs(dl) <= 30:
                lo["+" if dl > 0 else "-"] += dt
        labels = " ".join(f"t{c}:{v['+'] // 1000}/{v['-'] // 1000}" for c, v in sorted(by_label.items()))
        print(f"   {rs[0][1][8:][:16]:16s} upper +{up['+'] // 1000:4d}s -{up['-'] // 1000:4d}s | "
              f"lower +{lo['+'] // 1000:4d}s -{lo['-'] // 1000:4d}s | upper by label (+/-): {labels}")

    print("\n3) Repeat: the lag at which the program best matches itself (upper label, lower state, zones; 5 s bins)")
    for _, rs in progs:
        t0 = rs[0][2]
        n = int((rs[-1][2] - t0) / 5000) + 1
        seq = [None] * n
        for _, _, t, b in rs:
            i = int((t - t0) / 5000)
            if seq[i] is None:
                seq[i] = (b[18], lower_bits(b), b[20])
        for i in range(1, n):
            if seq[i] is None:
                seq[i] = seq[i - 1]
        best = sorted(((sum(1 for i in range(n - lag) if seq[i] == seq[i + lag]) / (n - lag), lag)
                       for lag in range(36, n - 36)), reverse=True)
        print(f"   {rs[0][1][8:][:16]:16s} best at {best[0][1] * 5:4d}s (match {best[0][0]:.0%}), "
              f"then {best[1][1] * 5}s ({best[1][0]:.0%}), {best[2][1] * 5}s ({best[2][0]:.0%})")

    print("\n4) Timer: Rest & Restore, first 90 s after the scan (upper label / lower bits / upper position, 6 s bins)")
    for src in ("auto-10-1795925305", "handoff-probe-1796095074"):
        rs = [r for r in running(by.get(src, [])) if r[3][16] == 10]
        if not rs:
            continue
        t0, out = rs[0][2], []
        for i in range(15):
            fs = [b for _, _, t, b in rs if i * 6000 <= t - t0 < (i + 1) * 6000]
            if fs:
                out.append(f"{collections.Counter(b[18] for b in fs).most_common(1)[0][0]}/"
                           f"{collections.Counter(lower_bits(b) for b in fs).most_common(1)[0][0]}/{fs[0][8]}")
        print(f"   timer code {rs[0][3][109] & 15}: " + " ".join(out))


if __name__ == "__main__":
    main()
