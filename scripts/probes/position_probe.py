#!/usr/bin/env python3
"""How can each back mech be steered? Groundwork for position-faithful routine stages.

Gets past the body scan with a built-in, switches to manual, then measures:
  - upper mech: do the position keys (0x21F0 / 0x21F1) latch until stop, can they reverse
    without a stop, how far does Partial travel, does a nudge shift the Partial centre
  - coupling: does pinning the upper mech force the lower zone, and can the lower then be put
    back on Whole
  - lower mech: Partial travel, and how precisely it can be stopped at a target by switching
    Whole -> Point as it passes ("catch")

Usage: position_probe.py
"""
import sys
import time

import track_probe as tp


def line(label):
    s = tp.status()
    m = s.get("mechs", {})
    print(time.strftime("%H:%M:%S"), f"{label}: upper={s['upper_manual_mode']} lower={s['lower_manual_mode']} "
          f"zones={s['upper_focus_zone']}/{s['lower_focus_zone']} upper_track={m.get('upper_track')} "
          f"lower_track={m.get('lower_track')}", flush=True)
    return s


def hold(label, secs):
    tp.hold(label, secs)
    line(f"  end of {label}")


# Wire codes: 0x21F0 raises status byte 8 (mech moves toward the low back), 0x21F1 lowers it.
KEY_21F0 = "down_or_retract"
KEY_21F1 = "up_or_extend"


def key(axis_dir):
    tp.cmd({"type": "actuator", "axis": "mech_position", "direction": axis_dir}, gap=0.3)


def catch_lower(target, timeout=45):
    """Lower on Whole; switch it to Point as it passes `target`. Returns where it stopped."""
    tp.cmd({"type": "focus_zone", "mech": "lower", "zone": "whole"})
    tp.mark(f"P catch lower at {target}: travelling")
    t0 = time.time()
    prev = None
    while time.time() - t0 < timeout:
        pos = tp.status()["mechs"]["lower_track"]
        if prev is not None and prev != pos and min(prev, pos) <= target <= max(prev, pos):
            break
        if abs(pos - target) <= 1 and prev is not None and prev != pos:
            break
        prev = pos
        time.sleep(0.05)
    seen = tp.status()["mechs"]["lower_track"]
    tp.cmd({"type": "focus_zone", "mech": "lower", "zone": "point"}, gap=0.1)
    tp.mark(f"P catch lower at {target}: point sent at {seen}")
    time.sleep(3.0)
    stopped = tp.status()["mechs"]["lower_track"]
    print(time.strftime("%H:%M:%S"), f"  catch target {target}: sent Point at {seen}, stopped at {stopped}", flush=True)
    return stopped


def main():
    tp.post("/api/auth/login", {"username": tp.USER, "password": tp.PASSWORD})
    snap = tp.snapshot()
    if snap["capture_run"].get("active") or snap["routine_run"].get("active"):
        sys.exit("a capture or routine is already running; not starting")
    if snap["status"]["powered_on"]:
        sys.exit("chair is already powered on (someone may be using it); not starting")
    tp.action({"action": "set_read_only", "read_only": False})
    tp.action({"action": "start_passive_capture"})
    time.sleep(1.0)
    try:
        tp.mark("power on")
        tp.cmd({"type": "power", "on": True})
        time.sleep(6)
        tp.mark("P start auto program 1 (scan)")
        tp.cmd({"type": "auto_program", "program_id": 1})
        ok = tp.wait_scan_done(1)
        tp.mark(f"P scan finished={ok}")
        time.sleep(4)

        # --- upper mech ---
        tp.cmd({"type": "upper_technique", "technique": "knead"})
        time.sleep(2.5)
        tp.ensure("lower", 0)
        tp.ensure("upper", 1)
        tp.cmd({"type": "focus_zone", "mech": "upper", "zone": "point"})
        hold("P1 upper knead, point", 6)

        tp.mark("P2 key 21F0 held 8 s")
        key(KEY_21F0)
        time.sleep(8)
        key("stop")
        hold("P2 after stop", 3)

        tp.mark("P3 key 21F0 for 4 s, then 21F1 with no stop for 6 s")
        key(KEY_21F0)
        time.sleep(4)
        line("  P3 before reversing")
        key(KEY_21F1)
        time.sleep(6)
        key("stop")
        hold("P3 after stop", 3)

        tp.mark("P3b key 21F1 left running 14 s (does it stop by itself?)")
        key(KEY_21F1)
        time.sleep(14)
        line("  P3b after 14 s, before stop")
        key("stop")
        hold("P3b after stop", 2)

        tp.cmd({"type": "focus_zone", "mech": "upper", "zone": "partial"})
        hold("P4 upper partial", 30)
        tp.mark("P5 nudge 21F0 4 s during partial")
        key(KEY_21F0)
        time.sleep(4)
        key("stop")
        hold("P5 upper partial after nudge", 22)

        # --- coupling ---
        tp.cmd({"type": "focus_zone", "mech": "upper", "zone": "point"})
        time.sleep(1.5)
        tp.ensure("lower", 1)
        hold("P6 upper point, lower knead just switched on", 6)
        tp.cmd({"type": "focus_zone", "mech": "lower", "zone": "whole"})
        hold("P7 upper point + lower whole", 22)
        tp.mark("P8 key 21F0 5 s with upper point + lower whole")
        key(KEY_21F0)
        time.sleep(5)
        key("stop")
        hold("P8 after stop", 3)

        # --- lower mech ---
        tp.cmd({"type": "focus_zone", "mech": "lower", "zone": "partial"})
        hold("P9 lower partial (upper still point)", 30)
        for target in (40, 20, 60):
            catch_lower(target)
        hold("P10 lower caught on point", 4)
        tp.mark("P11 key 21F0 5 s with both on point")
        key(KEY_21F0)
        time.sleep(5)
        key("stop")
        hold("P11 after stop", 3)

        tp.cmd({"type": "focus_zone", "mech": "upper", "zone": "whole"})
        hold("P12 upper back to whole (lower was point)", 12)
        tp.mark("end")
    finally:
        try:
            tp.cmd({"type": "power", "on": False})
            time.sleep(1.0)
            tp.action({"action": "stop_capture"})
        finally:
            print("marks:", tp.MARKS, flush=True)


if __name__ == "__main__":
    main()
