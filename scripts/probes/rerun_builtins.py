#!/usr/bin/env python3
"""Record every built-in program at full rate, each from a cold start (chair EMPTY, ~6 hours).

The Nov 28 recordings were made back to back with the chair left on, so no program but the
first had its own body scan, and they hold a frame only every 0.6-5 s. This runs each
program on its own: power on, start it, let the scan time out, record every frame until the
chair switches itself off at the end of the 30 minutes, power off, wait, next.

It is meant to run unattended:
  - it refuses to start if the chair is already on (someone may be using it), and stops
    for good if a pinch sensor triggers or the chair is found on when it should be off;
  - it rides out a restart of the server (waits for it, logs in again, records the rest of
    the program and repeats that program at the end);
  - a recording that came out short is repeated once at the end.

Usage:
  rerun_builtins.py                 all twelve programs
  rerun_builtins.py 199 3           only these, in this order
  rerun_builtins.py --check         look at the chair and the plan, send nothing
"""
import glob
import json
import os
import shutil
import sys
import time

import track_probe as tp

PROGRAMS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 199]
NAMES = {1: "Morning", 2: "Breathe", 3: "Neck & Shoulder", 4: "Extension", 5: "Mid-day", 6: "Vigor",
         7: "Back & Spine", 8: "Post Workout", 9: "Night", 10: "Rest & Restore", 11: "Waist & Glutes", 199: "Demo"}
DEMO = 199
CAPTURES = os.environ.get("IMPERIAL_CAPTURES") or os.path.expanduser("~/.config/imperial-chair/captures")
KEEP = os.path.expanduser(f"~/.config/imperial-chair/probes/rerun-{time.strftime('%Y%m%d')}")
REST_BETWEEN_S = 90          # after power off: the chair returns upright and the motors rest


class Abort(Exception):
    """Stop the whole run and leave the chair off."""


def log(msg):
    print(time.strftime("%H:%M:%S"), msg, flush=True)


def call(fn, *args, wait_s=600):
    """Call the server, waiting out a restart (connection refused, logged out)."""
    t0 = time.time()
    while True:
        try:
            return fn(*args)
        except Exception as e:  # noqa: BLE001 - any failure here means "server not answering"
            if time.time() - t0 > wait_s:
                raise Abort(f"server not answering for {wait_s} s: {e}")
            time.sleep(5)
            try:
                tp.post("/api/auth/login", {"username": tp.USER, "password": tp.PASSWORD})
            except Exception:  # noqa: BLE001
                pass


def snapshot():
    return call(tp.snapshot)


def send(command):
    r = call(tp.post, "/api/action", {"action": "send_command", "command": command})
    if not r.get("ok"):
        log(f"   command not accepted: {command} -> {r}")
    time.sleep(0.45)
    return r.get("ok", False)


def act(obj):
    return call(tp.post, "/api/action", obj)


def wait_connected(wait_s=600):
    t0 = time.time()
    while time.time() - t0 < wait_s:
        s = snapshot()
        if s["connection"] == "connected" and s["link_quality"].get("rx_frames", 0) > 3:
            return s
        time.sleep(3)
    raise Abort("the server did not get its Bluetooth link to the chair back")


def check_pinch(st):
    if any(st.get("pinch", {}).values()):
        raise Abort("a pinch sensor triggered")


def recording_for(program_id, since_s):
    """The newest saved recording of this program started at or after `since_s` (epoch
    seconds, which is what the file names carry): (path, minutes covered, median gap
    between frames in ms)."""
    best = None
    for p in glob.glob(f"{CAPTURES}/auto-{program_id}-*.json"):
        try:
            started = int(os.path.basename(p)[:-5].rsplit("-", 1)[1])
        except ValueError:
            continue
        if started >= since_s - 5 and (best is None or started > best[0]):
            best = (started, p)
    if best is None:
        return None
    try:
        c = json.load(open(best[1]))
    except Exception:  # noqa: BLE001
        return None
    ts = [f[0] for f in c.get("raw_frames") or []]
    if len(ts) < 10:
        return best[1], 0.0, 0
    gaps = sorted(b - a for a, b in zip(ts, ts[1:]))
    return best[1], (ts[-1] - ts[0]) / 60000, gaps[len(gaps) // 2]


def run_program(pid):
    """One program from a cold start. Returns (ok, note)."""
    minutes = 8 if pid == DEMO else 30
    s = wait_connected()
    st = s["status"]
    check_pinch(st)
    if st["powered_on"]:
        raise Abort("the chair is on although this run left it off: someone may be using it")
    if s["capture_run"].get("active") or s["routine_run"].get("active"):
        raise Abort("a recording or routine is already running")

    act({"action": "set_read_only", "read_only": False})
    started_s = int(time.time())
    act({"action": "start_passive_capture"})
    time.sleep(1.0)
    send({"type": "power", "on": True})
    time.sleep(6)
    send({"type": "auto_program", "program_id": pid})
    if pid != DEMO:
        send({"type": "session_timer", "minutes": 30})

    # Body scan: nobody is in the chair, so it times out after about 110 s.
    t0 = time.time()
    last_skip = 0.0
    scanned = False
    while time.time() - t0 < 330:
        st = snapshot()["status"]
        check_pinch(st)
        wall = time.time() - t0
        if st["shoulder_adjust_countdown"] > 0 and wall >= 6 and time.time() - last_skip >= 8:
            send({"type": "skip_shoulder_adjust"})
            last_skip = time.time()
        if (wall >= 6 and st["running_state"] >= 2 and not st["paused"] and st["shoulder_scanning"] == 0
                and st["shoulder_adjust_countdown"] == 0 and st["auto_program_id"] == pid):
            scanned = True
            break
        if wall >= 20 and not st["powered_on"]:
            break
        time.sleep(1.0)
    st = snapshot()["status"]
    log(f"   scan {'done' if scanned else 'NOT finished'} after {time.time() - t0:.0f} s; "
        f"remaining {st['remain_seconds']} s, elapsed {st['elapsed_seconds']} s")
    if pid != DEMO and scanned and st["remain_seconds"] + st["elapsed_seconds"] < 1700:
        send({"type": "session_timer", "minutes": 30})

    # The program itself: until the chair switches itself off, or well past its length.
    limit = time.time() + minutes * 60 + 300
    gone_since = None
    restarted = False
    last_note = time.time()
    while time.time() < limit:
        time.sleep(2.0)
        s = snapshot()
        st = s["status"]
        check_pinch(st)
        if not s["capture_run"].get("active"):
            # The server restarted under us: record what is left, and do this program again later.
            if not restarted:
                log("   the recording stopped (server restart?); recording the rest and repeating this program later")
            restarted = True
            if st["powered_on"]:
                act({"action": "set_read_only", "read_only": False})
                act({"action": "start_passive_capture"})
        running = st["powered_on"] and st["running_state"] >= 2 and st["auto_program_id"] == pid
        if running:
            gone_since = None
        else:
            gone_since = gone_since or time.time()
            if time.time() - gone_since >= 12:
                break
        if time.time() - last_note >= 300:
            last_note = time.time()
            m = st["mechs"]
            log(f"   ... {st['remain_seconds'] // 60}:{st['remain_seconds'] % 60:02d} left, "
                f"upper {m['upper_track']} lower {m['lower_track']} back {m['backrest']} legs {m['legrest']}")
    else:
        log("   still running past its time; stopping it")

    act({"action": "stop_capture"})
    time.sleep(1.5)
    if snapshot()["status"]["powered_on"]:
        send({"type": "power", "on": False})
    act({"action": "set_read_only", "read_only": True})

    rec = recording_for(pid, started_s)
    if rec is None:
        return False, "no recording was saved"
    path, mins, gap = rec
    os.makedirs(KEEP, exist_ok=True)
    shutil.copy2(path, KEEP)
    want = 6.0 if pid == DEMO else 26.0
    ok = mins >= want and 0 < gap <= 300 and not restarted
    return ok, f"{os.path.basename(path)}: {mins:.1f} min recorded, a frame every {gap} ms" + (", interrupted" if restarted else "")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    programs = [int(a) for a in args] or PROGRAMS
    unknown = [p for p in programs if p not in NAMES]
    if unknown:
        sys.exit(f"unknown program numbers: {unknown}")

    # The server may be restarting at the moment this starts: wait for it.
    try:
        call(tp.post, "/api/auth/login", {"username": tp.USER, "password": tp.PASSWORD})
        s = wait_connected() if "--check" not in sys.argv else snapshot()
    except Abort as e:
        sys.exit(f"not starting: {e}")
    st = s["status"]
    est = sum(8 if p == DEMO else 30 for p in programs) + len(programs) * 4
    log(f"plan: {[NAMES[p] for p in programs]}, about {est // 60} h {est % 60:02d} min")
    log(f"chair: {s['connection']}, powered {st['powered_on']}, recording {s['capture_run'].get('active')}, "
        f"routine {s['routine_run'].get('active')}, pose {st['mechs']['backrest']}/{st['mechs']['legrest']}")
    if "--check" in sys.argv:
        return
    if st["powered_on"]:
        sys.exit("the chair is on (someone may be using it); not starting")
    if s["capture_run"].get("active") or s["routine_run"].get("active"):
        sys.exit("a recording or routine is already running; not starting")

    results = {}
    again = []
    try:
        for round_no, queue in ((1, programs), (2, again)):
            for pid in list(queue):
                log(f"== {NAMES[pid]} (program {pid}){' again' if round_no == 2 else ''}")
                ok, note = run_program(pid)
                log(f"   {'ok' if ok else 'SHORT'}: {note}")
                results[pid] = (ok, note)
                if not ok and round_no == 1:
                    again.append(pid)
                log(f"   resting {REST_BETWEEN_S} s")
                time.sleep(REST_BETWEEN_S)
    except Abort as e:
        log(f"STOPPED: {e}")
    finally:
        try:
            st = tp.snapshot()["status"]
            if st["powered_on"] and not any(st.get("pinch", {}).values()):
                tp.post("/api/action", {"action": "send_command", "command": {"type": "power", "on": False}})
            tp.post("/api/action", {"action": "stop_capture"})
            tp.post("/api/action", {"action": "set_read_only", "read_only": True})
        except Exception as e:  # noqa: BLE001
            log(f"could not tidy up: {e}")
        log("summary:")
        for pid in programs:
            ok, note = results.get(pid, (False, "not run"))
            log(f"   {NAMES[pid]:16s} {'ok   ' if ok else 'CHECK'} {note}")
        log(f"copies of the recordings: {KEEP}")


if __name__ == "__main__":
    main()
