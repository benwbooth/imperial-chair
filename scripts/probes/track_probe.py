#!/usr/bin/env python3
"""Clean mech-position probe for the RT8801A (run against the local imperial-server).

Earlier manual probes all started a technique right after power-on, which leaves the chair
in its pre-massage "shoulder adjusting" state (status byte 27 & 7 == 1) where nothing we
select actually runs. This probe instead:

  A. maps the recline actuators at idle (backrest, legrest, leg extension, mech position),
  B. starts a built-in program so the body scan completes, then switches to manual and runs
     upper-only and lower-only sessions on Whole track / Point, nudging the mech position.

Every step is written to a marks file; the server's passive capture records every raw frame.
Usage: track_probe.py [--skip-actuators] [--settings] [--attach]
  --attach     use the session already running on the chair (past its scan) instead of
               powering on and starting a program
  --settings   after the scan, step the 4D level, width and speed settings instead of the
               upper/lower track steps (finds which status bytes hold those settings)
"""
import http.cookiejar
import json
import os
import sys
import time
import urllib.request

BASE = os.environ.get("IMPERIAL_URL", "http://localhost:8792")
USER = os.environ.get("IMPERIAL_USER", "admin")
PASSWORD = os.environ.get("IMPERIAL_PASS", "admin")
OUT = os.path.expanduser("~/.config/imperial-chair/probes")
os.makedirs(OUT, exist_ok=True)
RUN_ID = int(time.time())
MARKS = f"{OUT}/track-probe-{RUN_ID}.marks.jsonl"

_opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))


def post(path, obj):
    req = urllib.request.Request(
        BASE + path, data=json.dumps(obj).encode(), headers={"content-type": "application/json"}
    )
    return json.load(_opener.open(req, timeout=10))


def snapshot():
    return json.load(_opener.open(BASE + "/api/snapshot", timeout=10))


def status():
    return snapshot()["status"]


def action(obj):
    r = post("/api/action", obj)
    if not r.get("ok"):
        print("action failed:", obj, r, flush=True)
    return r


def cmd(c, gap=0.45):
    action({"action": "send_command", "command": c})
    time.sleep(gap)


KEYS = ("running_state", "powered_on", "paused", "auto_program_id", "upper_manual_mode",
        "lower_manual_mode", "upper_focus_zone", "lower_focus_zone", "shoulder_scanning",
        "shoulder_adjust_countdown", "walk_percent", "remain_seconds")


def mark(label):
    s = status()
    rec = {"t_ms": int(time.time() * 1000), "label": label, **{k: s.get(k) for k in KEYS}}
    with open(MARKS, "a") as f:
        f.write(json.dumps(rec) + "\n")
    print(time.strftime("%H:%M:%S"), label, {k: rec[k] for k in KEYS[:10]}, flush=True)
    if any(s.get("pinch", {}).values()):
        raise RuntimeError("pinch sensor triggered")
    return s


def hold(label, secs):
    mark(label)
    end = time.time() + secs
    while time.time() < end:
        time.sleep(min(2.0, max(0.05, end - time.time())))
        if any(status().get("pinch", {}).values()):
            raise RuntimeError("pinch sensor triggered")


UPPER = {1: "knead", 3: "tap", 4: "knock", 5: "sync", 10: "shiatsu", 11: "bone_relax"}
LOWER = {1: "knead", 3: "tap", 4: "knock", 5: "sync"}


def ensure(mech, want):
    """Set the upper/lower technique to code `want` (0 = off). Technique keys toggle."""
    key = "upper_manual_mode" if mech == "upper" else "lower_manual_mode"
    names = UPPER if mech == "upper" else LOWER
    ctype = "upper_technique" if mech == "upper" else "lower_technique"
    for _ in range(3):
        cur = status()[key]
        if cur == want:
            return True
        if want == 0:
            name = names.get(cur)
            if name is None:  # unknown running technique: switch to knead, then toggle it off
                cmd({"type": ctype, "technique": "knead"})
                time.sleep(1.0)
                continue
            cmd({"type": ctype, "technique": name})
        else:
            cmd({"type": ctype, "technique": names[want]})
        time.sleep(1.2)
    print(f"ensure({mech},{want}) did not take; now {status()[key]}", flush=True)
    return False


def actuator(axis, direction):
    cmd({"type": "actuator", "axis": axis, "direction": direction})


def nudge(label, axis, direction, secs):
    mark(f"{label} start")
    actuator(axis, direction)
    time.sleep(secs)
    actuator(axis, "stop")
    hold(f"{label} stopped", 2.5)


def wait_scan_done(program_id, timeout=330):
    t0 = time.time()
    last_skip = 0.0
    while time.time() - t0 < timeout:
        s = status()
        wall = time.time() - t0
        if s["shoulder_adjust_countdown"] > 0 and wall >= 6 and time.time() - last_skip >= 8:
            cmd({"type": "skip_shoulder_adjust"})
            last_skip = time.time()
        if (wall >= 6 and s["running_state"] >= 2 and not s["paused"]
                and s["shoulder_scanning"] == 0 and s["shoulder_adjust_countdown"] == 0
                and s["auto_program_id"] == program_id):
            return True
        time.sleep(1.0)
    return False


def settings_steps():
    """Upper mech on Point: step each setting so its status byte shows up."""
    ensure("lower", 0)
    ensure("upper", 1)
    cmd({"type": "focus_zone", "mech": "upper", "zone": "point"})
    hold("S upper knead point (baseline)", 8)
    for level in (1, 2, 3, 4, 5, 0, 3):
        cmd({"type": "strength4_d", "level": level})
        hold(f"S strength4d {level}", 6)
    for level in (1, 3, 5, 2):
        cmd({"type": "speed", "mech": "upper", "level": level})
        hold(f"S upper speed {level}", 5)
    ensure("upper", 3)
    hold("S upper tap (baseline)", 6)
    for width in ("narrow", "medium", "wide", "medium"):
        cmd({"type": "width", "width": width})
        hold(f"S upper tap width {width}", 6)
    ensure("upper", 0)
    ensure("lower", 3)
    cmd({"type": "focus_zone", "mech": "lower", "zone": "point"})
    hold("S lower tap point (baseline)", 6)
    for level in (1, 3, 5, 2):
        cmd({"type": "speed", "mech": "lower", "level": level})
        hold(f"S lower speed {level}", 5)
    mark("end")


def main():
    skip_actuators = "--skip-actuators" in sys.argv
    post("/api/auth/login", {"username": USER, "password": PASSWORD})
    snap = snapshot()
    attach = "--attach" in sys.argv
    if snap["routine_run"].get("active") or snap["capture_run"].get("mode") in ("batch", "probe"):
        sys.exit("a routine, batch or probe is already running; not starting")
    if attach:
        st = snap["status"]
        if not st["powered_on"] or st["running_state"] < 2 or st["shoulder_scanning"] > 0:
            sys.exit("--attach needs a session that is running and past its scan")
    else:
        if snap["capture_run"].get("active"):
            sys.exit("a capture is already running; not starting")
        if snap["status"]["powered_on"]:
            sys.exit("chair is already powered on (someone may be using it); not starting")
    action({"action": "set_read_only", "read_only": False})
    action({"action": "start_passive_capture"})
    time.sleep(1.0)
    try:
        if not attach:
            mark("power on")
            cmd({"type": "power", "on": True})
            hold("idle baseline", 8)

        if not skip_actuators and not attach:
            nudge("A backrest up_or_extend", "backrest", "up_or_extend", 4)
            nudge("A backrest down_or_retract", "backrest", "down_or_retract", 4)
            nudge("A footrest up_or_extend", "footrest", "up_or_extend", 4)
            nudge("A footrest down_or_retract", "footrest", "down_or_retract", 4)
            nudge("A leg_extension up_or_extend", "leg_extension", "up_or_extend", 3)
            nudge("A leg_extension down_or_retract", "leg_extension", "down_or_retract", 3)
            nudge("A mech_position key 21F0 (down the back)", "mech_position", "down_or_retract", 3)
            nudge("A mech_position key 21F1 (up the back)", "mech_position", "up_or_extend", 3)

        if not attach:
            mark("B start auto program 1 (scan)")
            cmd({"type": "auto_program", "program_id": 1})
            ok = wait_scan_done(1)
            mark(f"B scan finished={ok}")
        hold("B auto reference (Morning running)", 8 if "--settings" in sys.argv else 40)

        mark("B1 switch to manual: upper knead")
        cmd({"type": "upper_technique", "technique": "knead"})
        time.sleep(2.5)
        s = mark("B1 after switch")
        if s["shoulder_scanning"] > 0:
            t0 = time.time()
            while time.time() - t0 < 200 and status()["shoulder_scanning"] > 0:
                time.sleep(2)
            mark("B1 scan state cleared" if status()["shoulder_scanning"] == 0 else "B1 STILL in scan state")
        if "--settings" in sys.argv:
            settings_steps()
            return
        ensure("lower", 0)
        ensure("upper", 1)
        cmd({"type": "focus_zone", "mech": "upper", "zone": "whole"})
        hold("B1 upper-only knead, whole track", 55)

        cmd({"type": "focus_zone", "mech": "upper", "zone": "point"})
        hold("B2 upper-only knead, point", 12)
        nudge("B2 upper point: mech_position key 21F0 (down the back)", "mech_position", "down_or_retract", 3)
        nudge("B2 upper point: mech_position key 21F1 (up the back)", "mech_position", "up_or_extend", 3)

        ensure("upper", 0)
        ensure("lower", 1)
        cmd({"type": "focus_zone", "mech": "lower", "zone": "whole"})
        hold("B3 lower-only knead, whole track", 55)

        cmd({"type": "focus_zone", "mech": "lower", "zone": "point"})
        hold("B4 lower-only knead, point", 12)
        nudge("B4 lower point: mech_position key 21F0 (down the back)", "mech_position", "down_or_retract", 3)
        nudge("B4 lower point: mech_position key 21F1 (up the back)", "mech_position", "up_or_extend", 3)

        cmd({"type": "focus_zone", "mech": "lower", "zone": "whole"})
        ensure("lower", 3)
        hold("B5 lower-only tap, whole track", 22)
        ensure("lower", 4)
        hold("B5 lower-only knock, whole track", 22)
        ensure("lower", 5)
        hold("B5 lower-only sync, whole track", 22)

        ensure("lower", 1)
        ensure("upper", 1)
        cmd({"type": "focus_zone", "mech": "upper", "zone": "whole"})
        hold("B6 both knead, whole track", 45)
        mark("end")
    finally:
        try:
            cmd({"type": "power", "on": False})
            time.sleep(1.0)
            action({"action": "stop_capture"})
        finally:
            print("marks:", MARKS, flush=True)


if __name__ == "__main__":
    main()
