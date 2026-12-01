#!/usr/bin/env python3
"""End-to-end check of recline replay on the chair (EMPTY, clear all round).

Gets past the body scan with a built-in, then runs a temporary routine whose stages each hold
a different recline pose, and reports for every stage how long the chair took to get there
and where it ended up. The routine is deleted afterwards.

Usage: recline_check.py
"""
import json
import sys
import time

import track_probe as tp

ROUTINE_ID = "zz-recline-check"


def stage(title, secs, back, legs):
    return {
        "title": title,
        "duration_secs": secs,
        "mode": {
            "kind": "manual",
            "upper_technique": "knead",
            "lower_technique": None,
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
        "recline": {"backrest": back, "legrest": legs},
    }


# The poses Rest & Restore alternates between, then a mid pose and back.
STAGES = [
    stage("massage posture 70/200", 45, 70, 200),
    stage("stretch posture 200/5", 70, 200, 5),
    stage("mid 130/97", 50, 130, 97),
    stage("massage posture again 70/200", 55, 70, 200),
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
    results = []
    try:
        tp.mark("power on")
        tp.cmd({"type": "power", "on": True})
        time.sleep(6)
        tp.mark("C start auto program 1 (scan)")
        tp.cmd({"type": "auto_program", "program_id": 1})
        ok = tp.wait_scan_done(1)
        tp.mark(f"C scan finished={ok}")
        time.sleep(3)

        routine = {"id": ROUTINE_ID, "name": "zz recline check", "description": "temporary",
                   "power_off_at_end": False, "steps": STAGES}
        tp.action({"action": "save_routine", "routine": routine})
        tp.action({"action": "start_routine", "routine_id": ROUTINE_ID})
        last, arrived, t_stage = None, None, time.time()
        t0 = time.time()
        while time.time() - t0 < sum(s["duration_secs"] for s in STAGES) + 60:
            snap = tp.snapshot()
            run, m = snap["routine_run"], snap["status"]["mechs"]
            if any(snap["status"].get("pinch", {}).values()):
                raise RuntimeError("pinch sensor triggered")
            if not run.get("active"):
                if last is not None:
                    break
            elif run["step_index"] != last:
                if last is not None:
                    results[-1]["end"] = (m["backrest"], m["legrest"])
                last, arrived, t_stage = run["step_index"], None, time.time()
                want = STAGES[last]["recline"]
                results.append({"stage": STAGES[last]["title"], "want": (want["backrest"], want["legrest"]),
                                "start": (m["backrest"], m["legrest"]), "arrived_s": None, "end": None})
                tp.mark(f"C stage {last + 1}: {run['step_title']}")
            if last is not None and arrived is None:
                want = results[-1]["want"]
                if abs(m["backrest"] - want[0]) <= 6 and abs(m["legrest"] - want[1]) <= 6 and not (m.get("backrest_dir") or m.get("legrest_dir")):
                    arrived = time.time() - t_stage
                    results[-1]["arrived_s"] = round(arrived, 1)
            if results:
                results[-1]["end"] = (m["backrest"], m["legrest"])
            time.sleep(0.4)
        tp.mark("end")
    finally:
        try:
            tp.action({"action": "stop_routine"})
            for axis in ("backrest", "footrest"):
                tp.cmd({"type": "actuator", "axis": axis, "direction": "stop"}, gap=0.15)
            tp.cmd({"type": "power", "on": False})
            time.sleep(1.0)
            tp.action({"action": "stop_capture"})
            tp.action({"action": "delete_routine", "routine_id": ROUTINE_ID})
            tp.action({"action": "set_read_only", "read_only": True})
        finally:
            print("marks:", tp.MARKS, flush=True)
            for r in results:
                print(json.dumps(r), flush=True)


if __name__ == "__main__":
    main()
