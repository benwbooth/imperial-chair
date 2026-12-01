#!/usr/bin/env python3
"""Follow-up to recline_probe.py: does the legrest stay put while a backrest key is held?

The backrest keys carry the legrest along (recline raises it, upright lowers it) unless a
legrest key is held too. This checks, at idle with the chair EMPTY:
  F1  recline key, then a legrest STOP: does the legrest hold?
  F2  upright key, then a legrest STOP
  F3  recline + legrest lower together, then a legrest STOP after 2 s with recline still held:
      does the legrest stay where it stopped, or start rising with the backrest again?
Usage: recline_probe2.py
"""
import sys
import time

import recline_probe as rp
import track_probe as tp


def watch(label, secs):
    t0 = time.time()
    while time.time() - t0 < secs:
        b, l, bd, ld, lead = rp.pose()
        print(f"      {label} {time.time() - t0:4.1f}s backrest {b:3d} dir {bd} | legrest {l:3d} dir {ld} | lead-in {lead}", flush=True)
        time.sleep(0.5)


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
        rp.hold("F0a recline to 60 (through the lead-in)", [(rp.BACK, rp.RECLINE)], 90, done=lambda b, l: b >= 58)
        rp.hold("F0b legrest down to 100", [(rp.LEGS, rp.LOWER)], 30, done=lambda b, l: l <= 103)

        tp.mark("F1 recline key, then legrest stop")
        rp.key(rp.BACK, rp.RECLINE)
        time.sleep(0.3)
        rp.key(rp.LEGS, "stop")
        watch("F1", 4)
        rp.stop_all()
        time.sleep(1.5)
        print("   F1 end:", rp.pose()[:2], flush=True)

        tp.mark("F2 upright key, then legrest stop")
        rp.key(rp.BACK, rp.UPRIGHT)
        time.sleep(0.3)
        rp.key(rp.LEGS, "stop")
        watch("F2", 4)
        rp.stop_all()
        time.sleep(1.5)
        print("   F2 end:", rp.pose()[:2], flush=True)

        tp.mark("F3 recline + legrest lower, legrest stop after 2 s, recline held 4 s more")
        rp.key(rp.BACK, rp.RECLINE)
        rp.key(rp.LEGS, rp.LOWER)
        watch("F3 both", 2)
        rp.key(rp.LEGS, "stop")
        watch("F3 legs stopped", 4)
        rp.stop_all()
        time.sleep(1.5)
        print("   F3 end:", rp.pose()[:2], flush=True)

        rp.hold("F9 back to upright", [(rp.BACK, rp.UPRIGHT)], 60, done=lambda b, l: b <= 2)
        rp.hold("F9 legrest down", [(rp.LEGS, rp.LOWER)], 30, done=lambda b, l: l <= 2)
        tp.mark("end")
    finally:
        try:
            rp.stop_all()
            tp.cmd({"type": "power", "on": False})
            time.sleep(1.0)
            tp.action({"action": "stop_capture"})
            tp.action({"action": "set_read_only", "read_only": True})
        finally:
            print("marks:", tp.MARKS, flush=True)


if __name__ == "__main__":
    main()
