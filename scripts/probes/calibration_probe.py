#!/usr/bin/env python3
"""Three short calibrations in one manual session after the body scan (chair EMPTY):

  L  lower mech kneading at speed levels 1-5, so its turning rate can be mapped to a level
     (the speed field reads 2 throughout built-ins); and upper level 4, the one not yet measured
  T  which way the kneading motor turns for manual Reverse Knead, Sync and Knead & Rub
     (built-ins run the upper mech reversed for long stretches under the labels Knead and Sync)
  X  the leg extension keys, to see whether the motor flagged in byte 49 bits 0-1 is that one

The airbags are switched off first: with them on, the chair works the leg unit by itself.
Every frame is recorded by a passive capture. Usage: calibration_probe.py
"""
import sys
import time

import track_probe as tp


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
        tp.mark("K start auto program 1 (scan)")
        tp.cmd({"type": "auto_program", "program_id": 1})
        ok = tp.wait_scan_done(1)
        tp.mark(f"K scan finished={ok}")
        time.sleep(3)
        tp.cmd({"type": "upper_technique", "technique": "knead"})
        time.sleep(3)
        s = tp.mark("K manual session")
        if s["shoulder_scanning"] > 0:
            raise RuntimeError("still in the scan state; not continuing")

        # Airbags off (0x250F clears every zone) and rollers off, so the leg unit rests.
        tp.cmd({"type": "airbag_strength", "zone": "shoulder", "level": 0})
        tp.cmd({"type": "foot_rollers", "speed": 0})
        tp.cmd({"type": "calf_rollers", "speed": 0})
        time.sleep(2)
        st = tp.status()
        print("   airbag fields now:", {k: v for k, v in st.items() if "air" in k and not isinstance(v, dict)}, flush=True)

        # L: lower mech kneading at each speed, upper on Point so it stays out of the way.
        tp.cmd({"type": "focus_zone", "mech": "upper", "zone": "point"})
        tp.ensure("lower", 1)
        tp.cmd({"type": "focus_zone", "mech": "lower", "zone": "point"})
        for level in (1, 2, 3, 4, 5):
            tp.cmd({"type": "speed", "mech": "lower", "level": level})
            tp.hold(f"L lower knead speed {level}", 8)
        tp.cmd({"type": "speed", "mech": "lower", "level": 2})
        tp.cmd({"type": "speed", "mech": "upper", "level": 4})
        tp.hold("L upper knead speed 4", 7)
        tp.cmd({"type": "speed", "mech": "upper", "level": 2})
        tp.ensure("lower", 0)

        # T: which way the upper kneading motor turns for each technique.
        tp.hold("T upper knead (reference)", 6)
        for name in ("knead_reverse", "sync", "knead_rub"):
            tp.cmd({"type": "upper_technique", "technique": name})
            tp.hold(f"T upper {name}", 10)
        tp.cmd({"type": "upper_technique", "technique": "knead"})
        tp.hold("T upper knead again", 4)
        # The same for the lower mech's Sync (its Knead is the reference from L).
        tp.ensure("lower", 5)
        tp.hold("T lower sync", 8)
        tp.ensure("lower", 0)

        # X: the leg extension keys.
        tp.hold("X rest before the leg extension keys", 4)
        tp.mark("X leg extension up_or_extend")
        tp.cmd({"type": "actuator", "axis": "leg_extension", "direction": "up_or_extend"}, gap=0.15)
        time.sleep(4)
        tp.cmd({"type": "actuator", "axis": "leg_extension", "direction": "stop"}, gap=0.15)
        tp.hold("X after extend", 2.5)
        tp.mark("X leg extension down_or_retract")
        tp.cmd({"type": "actuator", "axis": "leg_extension", "direction": "down_or_retract"}, gap=0.15)
        time.sleep(4)
        tp.cmd({"type": "actuator", "axis": "leg_extension", "direction": "stop"}, gap=0.15)
        tp.hold("X after retract", 2.5)
        tp.mark("end")
    finally:
        try:
            tp.cmd({"type": "actuator", "axis": "leg_extension", "direction": "stop"}, gap=0.15)
            tp.cmd({"type": "power", "on": False})
            time.sleep(1.0)
            tp.action({"action": "stop_capture"})
            tp.action({"action": "set_read_only", "read_only": True})
        finally:
            print("marks:", tp.MARKS, flush=True)


if __name__ == "__main__":
    main()
