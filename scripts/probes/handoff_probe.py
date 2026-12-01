#!/usr/bin/env python3
"""Does a built-in program hand its lower-mech technique over to manual mode?

Built-ins never report the lower technique (status byte 19 stays 0); manual mode does. This
probe starts a built-in, waits until the lower mech is measurably kneading, then sends keys
that should be no-ops (focus zone Whole, which the program already uses) and finally the upper
technique key, watching whether the chair flips to manual (program 254) and whether byte 19
then names what the lower mech is doing.

Usage: handoff_probe.py [program_id]   (default 10, Rest & Restore: lower kneads from the start)
"""
import sys
import time

import track_probe as tp

UPPER = {1: "knead", 2: "knead_reverse", 3: "tap", 4: "knock", 5: "sync", 7: "knead_rub",
         10: "shiatsu", 11: "bone_relax"}


def snap_line(label):
    s = tp.status()
    m = s.get("mechs", {})
    print(time.strftime("%H:%M:%S"), f"{label}: program={s['auto_program_id']} upper={s['upper_manual_mode']} "
          f"lower={s['lower_manual_mode']} zones={s['upper_focus_zone']}/{s['lower_focus_zone']} "
          f"lower_kneading={m.get('lower_kneading')} lower_track={m.get('lower_track')} "
          f"lower_angle={m.get('lower_knead_angle')}", flush=True)
    return s


def wait_lower_kneading(timeout=300, need=6):
    t0 = time.time()
    since = None
    while time.time() - t0 < timeout:
        s = tp.status()
        if s.get("mechs", {}).get("lower_kneading"):
            since = since or time.time()
            if time.time() - since >= need:
                return True
        else:
            since = None
        time.sleep(0.5)
    return False


def try_key(label, command, program_id, settle=5.0):
    tp.mark(f"H key: {label}")
    tp.cmd(command)
    time.sleep(settle)
    s = snap_line(f"after {label}")
    return s["auto_program_id"] != program_id


def main():
    program_id = int(sys.argv[1]) if len(sys.argv) > 1 else 10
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
        tp.mark(f"H start auto program {program_id} (scan)")
        tp.cmd({"type": "auto_program", "program_id": program_id})
        ok = tp.wait_scan_done(program_id)
        tp.mark(f"H scan finished={ok}")
        kneading = wait_lower_kneading()
        tp.mark(f"H lower kneading={kneading}")
        snap_line("built-in running, before any key")
        time.sleep(8)
        s = snap_line("built-in running, 8 s later")

        flipped = False
        for label, command in [
            ("focus zone upper whole", {"type": "focus_zone", "mech": "upper", "zone": "whole"}),
            ("focus zone lower whole", {"type": "focus_zone", "mech": "lower", "zone": "whole"}),
        ]:
            flipped = try_key(label, command, program_id)
            if flipped:
                break
        if not flipped:
            # Last resort: the upper technique the program is using right now.
            cur = tp.status()["upper_manual_mode"]
            name = UPPER.get(cur, "knead")
            flipped = try_key(f"upper technique {name} (program was on code {cur})",
                              {"type": "upper_technique", "technique": name}, program_id)
        tp.mark(f"H flipped to manual={flipped}")
        for i in range(8):
            time.sleep(2.5)
            snap_line(f"t+{(i + 1) * 2.5:.0f}s")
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
