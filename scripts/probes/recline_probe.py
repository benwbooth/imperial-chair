#!/usr/bin/env python3
"""How the recline keys behave on the chair, for recline replay.

Known before this probe: the legrest keys (0x2E20 up, 0x2E21 down, 0x2E22 stop) move byte 11 at
about 12 units/s. From upright, 4.5 s of the backrest recline key (0x2E11) raised the legrest
and ran a lead-in motor but did not move the backrest yet.

This probe finds out, with the chair EMPTY and clear all round (it reclines fully):
  P1  what the recline key does when held from upright until the backrest reaches its limit
  P2  what the upright key does from there
  P3  whether a key stops by itself at the limit (legrest up, no stop sent)
  P4  whether both actuators can be driven at once (backrest reclining, legrest lowering)
  P5  the same the other way (backrest rising, legrest rising)
  S*  the same keys inside a manual session, after the body scan

Every frame is recorded by a passive capture; this script prints a line per second while a key
is held. Usage: recline_probe.py [--skip-session]
"""
import json
import sys
import time

import track_probe as tp

BACK, LEGS = "backrest", "footrest"
RECLINE, UPRIGHT = "down_or_retract", "up_or_extend"   # backrest: 0x2E11 / 0x2E10
RAISE, LOWER = "up_or_extend", "down_or_retract"       # legrest: 0x2E20 / 0x2E21


def pose():
    s = tp.status()
    if any(s.get("pinch", {}).values()):
        raise RuntimeError("pinch sensor triggered")
    m = s["mechs"]
    return m["backrest"], m["legrest"], m.get("backrest_dir", 0), m.get("legrest_dir", 0), int(m.get("recline_lead_in", False))


def key(axis, direction):
    tp.cmd({"type": "actuator", "axis": axis, "direction": direction}, gap=0.15)


def stop_all():
    key(BACK, "stop")
    key(LEGS, "stop")


def hold(label, keys, max_s, done=lambda b, l: False, quiet_s=8.0, send_stop=True):
    """Press `keys` (list of (axis, direction)), watch until `done`, nothing has changed for
    `quiet_s`, or `max_s`. Returns (start pose, end pose, seconds)."""
    tp.mark(f"{label} start")
    start = pose()
    for axis, direction in keys:
        key(axis, direction)
    t0 = time.time()
    last_change, last, shown = t0, start, -1
    reason = "time limit"
    while time.time() - t0 < max_s:
        time.sleep(0.25)
        cur = pose()
        if cur != last:
            last_change, last = time.time(), cur
        sec = int(time.time() - t0)
        if sec != shown:
            shown = sec
            print(f"      {sec:3d}s backrest {cur[0]:3d} dir {cur[2]} | legrest {cur[1]:3d} dir {cur[3]} | lead-in {cur[4]}", flush=True)
        if done(cur[0], cur[1]):
            reason = "target reached"
            break
        if time.time() - last_change > quiet_s:
            reason = f"nothing changed for {quiet_s:.0f} s"
            break
    took = time.time() - t0
    if send_stop:
        stop_all()
    time.sleep(1.5)
    end = pose()
    tp.mark(f"{label} end ({reason})")
    print(f"   {label}: {start[0]}/{start[1]} -> {end[0]}/{end[1]} in {took:.1f} s ({reason})", flush=True)
    return start, end, took


def key_tests(prefix, short):
    """The keys one at a time and in pairs; `short` keeps every move to a few seconds."""
    if short:
        hold(f"{prefix}1 backrest upright key 5 s", [(BACK, UPRIGHT)], 5)
        hold(f"{prefix}2 backrest recline key 5 s", [(BACK, RECLINE)], 5)
        hold(f"{prefix}3 legrest lower 4 s", [(LEGS, LOWER)], 4)
        hold(f"{prefix}4 legrest raise 4 s", [(LEGS, RAISE)], 4)
        hold(f"{prefix}5 both: backrest recline + legrest lower 5 s", [(BACK, RECLINE), (LEGS, LOWER)], 5)
        hold(f"{prefix}6 both: backrest upright + legrest raise 5 s", [(BACK, UPRIGHT), (LEGS, RAISE)], 5)
        return
    hold(f"{prefix}1 recline key from upright, held to the limit", [(BACK, RECLINE)], 90, done=lambda b, l: b >= 197)
    hold(f"{prefix}2 upright key, held to the limit", [(BACK, UPRIGHT)], 90, done=lambda b, l: b <= 2)
    # No stop is sent here until the chair has had the chance to stop by itself.
    start, end, took = hold(f"{prefix}3 legrest raise with no stop sent", [(LEGS, RAISE)], 30, quiet_s=4.0, send_stop=False)
    print(f"   {prefix}3: direction flag after it came to rest: {pose()[3]} (0 = the chair stopped the motor itself)", flush=True)
    stop_all()
    hold(f"{prefix}4a backrest recline alone 8 s (to get off the upright stop)", [(BACK, RECLINE)], 30, done=lambda b, l: b >= 60)
    hold(f"{prefix}4 both: backrest recline + legrest lower 6 s", [(BACK, RECLINE), (LEGS, LOWER)], 6)
    hold(f"{prefix}5 both: backrest upright + legrest raise 6 s", [(BACK, UPRIGHT), (LEGS, RAISE)], 6)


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
        print("== idle, no session", flush=True)
        key_tests("P", short=False)
        hold("P6 back to upright", [(BACK, UPRIGHT)], 60, done=lambda b, l: b <= 2)
        hold("P7 legrest down", [(LEGS, LOWER)], 30, done=lambda b, l: l <= 2)

        if "--skip-session" not in sys.argv:
            print("== manual session after the body scan", flush=True)
            tp.mark("S start auto program 1 (scan)")
            tp.cmd({"type": "auto_program", "program_id": 1})
            ok = tp.wait_scan_done(1)
            tp.mark(f"S scan finished={ok}")
            time.sleep(3)
            tp.cmd({"type": "upper_technique", "technique": "knead"})
            time.sleep(3)
            s = tp.mark("S manual session")
            print(f"   program {s['auto_program_id']}, scan state {s['shoulder_scanning']}, pose {pose()[:2]}", flush=True)
            key_tests("S", short=True)
        tp.mark("end")
    finally:
        try:
            stop_all()
            tp.cmd({"type": "power", "on": False})
            time.sleep(1.0)
            tp.action({"action": "stop_capture"})
            tp.action({"action": "set_read_only", "read_only": True})
        finally:
            print("marks:", tp.MARKS, flush=True)


if __name__ == "__main__":
    main()
