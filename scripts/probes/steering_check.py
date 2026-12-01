#!/usr/bin/env python3
"""End-to-end check of position steering on the chair.

Gets past the body scan with a built-in, then runs a temporary routine whose stages each use
one steering mode, recording every frame. Prints, per stage, where each mech actually was
against its target. The routine is deleted afterwards.

Usage: steering_check.py
"""
import json
import sys
import time

import track_probe as tp

ROUTINE_ID = "zz-steering-check"


def stage(title, secs, upper, lower, lower_on=True):
    step = {
        "title": title,
        "duration_secs": secs,
        "mode": {
            "kind": "manual",
            "upper_technique": "knead",
            "lower_technique": "knead" if lower_on else None,
            "focus_zone": "whole",
            "width": "medium",
            "speed": 2,
            "strength_4d": 2,
        },
        "zero_gravity": 0,
        "heat_back": 0,
        "heat_foot": 0,
        "air_all": 0,
        "foot_rollers": 0,
        "calf_rollers": 0,
    }
    if upper:
        step["upper_range"] = {"min": upper[0], "max": upper[1]}
    if lower:
        step["lower_range"] = {"min": lower[0], "max": lower[1]}
    return step


STAGES = [
    stage("upper point 150, lower point 40", 50, (148, 152), (30, 50)),
    stage("upper sweep 110-150, lower whole", 75, (110, 150), (0, 80)),
    stage("upper partial 180, lower point 20", 55, (170, 190), (10, 30)),
    stage("upper whole, lower off", 35, (70, 240), None, lower_on=False),
]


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
        tp.mark("S start auto program 1 (scan)")
        tp.cmd({"type": "auto_program", "program_id": 1})
        ok = tp.wait_scan_done(1)
        tp.mark(f"S scan finished={ok}")
        time.sleep(3)

        routine = {"id": ROUTINE_ID, "name": "zz steering check", "description": "temporary",
                   "power_off_at_end": False, "steps": STAGES}
        tp.action({"action": "save_routine", "routine": routine})
        tp.action({"action": "start_routine", "routine_id": ROUTINE_ID})
        last = None
        t0 = time.time()
        while time.time() - t0 < sum(s["duration_secs"] for s in STAGES) + 60:
            run = tp.snapshot()["routine_run"]
            if not run.get("active"):
                if last is not None:
                    break
            elif run["step_index"] != last:
                last = run["step_index"]
                tp.mark(f"S stage {last + 1}: {run['step_title']}")
            time.sleep(0.5)
        tp.mark("end")
    finally:
        try:
            tp.action({"action": "stop_routine"})
            tp.cmd({"type": "power", "on": False})
            time.sleep(1.0)
            tp.action({"action": "stop_capture"})
            tp.action({"action": "delete_routine", "routine_id": ROUTINE_ID})
        finally:
            print("marks:", tp.MARKS, flush=True)
            print("targets:", json.dumps([(s["title"], s.get("upper_range"), s.get("lower_range")) for s in STAGES]), flush=True)


if __name__ == "__main__":
    main()
