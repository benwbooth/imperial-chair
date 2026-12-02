#!/usr/bin/env python3
"""Record every built-in program at full rate, each from a cold start (chair EMPTY, ~6 hours).

The Nov 28 recordings were made back to back with the chair left on, so no program but the
first had its own body scan, and they hold a frame only every 0.6-5 s. This runs each
program on its own: power on, start it, let the scan time out, record every frame until the
chair switches itself off at the end of the 30 minutes, power off, wait, next.

Demo (199) is left out. It does not massage an empty chair: both after a finished scan
(Nov 28) and from a cold start (Dec 1 trial) the chair reclined to about 100/157 and then
sat still with the timer frozen. From a cold start it does not even begin a body scan.

It is meant to run unattended:
  - it refuses to start if the chair is already on (someone may be using it), and stops
    for good, sending the chair nothing more, if a pinch sensor triggers, a program ends
    early (the remote was used) or the chair is found on when it should be off;
  - stopping it from outside (`systemctl --user stop chair-rerun.service`) switches the
    chair off on the way out;
  - it rides out a restart of the server (waits for it, logs in again, records the rest of
    the program and repeats that program at the end);
  - a program that never got past the scan, stopped advancing, or whose recording does not
    show it running for its full length is repeated once at the end.

Usage:
  rerun_builtins.py                 all eleven programs
  rerun_builtins.py 3 1             only these, in this order
  rerun_builtins.py --minutes=10 3  a short trial: 10 minute timer (10, 15, 20, 25 or 30)
  rerun_builtins.py --check         look at the chair and the plan, send nothing
"""
import glob
import json
import os
import shutil
import signal
import sys
import time

import track_probe as tp

PROGRAMS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
NAMES = {1: "Morning", 2: "Breathe", 3: "Neck & Shoulder", 4: "Extension", 5: "Mid-day", 6: "Vigor",
         7: "Back & Spine", 8: "Post Workout", 9: "Night", 10: "Rest & Restore", 11: "Waist & Glutes"}
TIMERS = (10, 15, 20, 25, 30)
CAPTURES = os.environ.get("IMPERIAL_CAPTURES") or os.path.expanduser("~/.config/imperial-chair/captures")
KEEP = os.path.expanduser(f"~/.config/imperial-chair/probes/rerun-{time.strftime('%Y%m%d')}")
REST_BETWEEN_S = 90          # after power off: the chair returns upright and the motors rest
STALL_S = 180                # a running program whose timer has not moved for this long is stuck
LINK_LOST_S = 300            # give up on a program after this long without the Bluetooth link


class Abort(Exception):
    """Stop the whole run. `hands_off`: send the chair nothing more, not even power off
    (a pinch sensor triggered, or someone else switched the chair on)."""

    def __init__(self, msg, hands_off=False):
        super().__init__(msg)
        self.hands_off = hands_off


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
        raise Abort("a pinch sensor triggered", hands_off=True)


def wait_off(wait_s=300):
    """The chair connected and fully off. After a power-off it reports state 1 while it
    returns upright, which is waited for; state 2 or 3 means someone switched it on."""
    s = wait_connected()
    t0 = time.time()
    while s["status"]["powered_on"]:
        st = s["status"]
        check_pinch(st)
        if st["running_state"] >= 2:
            raise Abort("the chair is on although this run left it off: someone may be using it", hands_off=True)
        if time.time() - t0 > wait_s:
            raise Abort(f"the chair did not finish switching off within {wait_s} s")
        time.sleep(3)
        s = wait_connected()
    return s


def load_frames(path):
    """[(t_ms, 128 bytes)] of a saved recording; [] if it cannot be read.

    After the server has reconnected to the chair within one process, it receives every
    notification twice (seen 2026-12-01: identical frames 0-1 ms apart from the reconnect
    on). The chair answers one poll with one frame and polls are 150 ms apart, so an
    identical frame within 30 ms is such a copy and is dropped here."""
    try:
        c = json.load(open(path))
    except Exception:  # noqa: BLE001
        return []
    out = []
    for t, h in c.get("raw_frames") or []:
        if len(h) != 256:
            continue
        d = bytes.fromhex(h)
        if out and t - out[-1][0] < 30 and d == out[-1][1]:
            continue
        out.append((t, d))
    return out


def measure(frames, program_id):
    """What a recording shows of the program really running: (minutes, median gap between
    frames in ms, longest gap in s, distinct mech track positions). Only frames in which
    the chair reports this program in massage with the scan behind it count, so a chair
    that sat idle or never left the scan measures as nothing. Gaps over 10 s are holes
    and do not count towards the minutes."""
    live = [(t, d) for t, d in frames
            if d[16] == program_id and d[24] & 0x0F == 3 and d[26] & 7 == 7 and d[27] & 7 == 0 and d[6] == 0]
    if len(live) < 10:
        return 0.0, 0, 0.0, 0
    gaps = [b[0] - a[0] for a, b in zip(live, live[1:])]
    ran = sum(g for g in gaps if g <= 10_000) / 60000
    moved = len({d[8] for _, d in live}) + len({d[9] for _, d in live})
    return ran, sorted(gaps)[len(gaps) // 2], max(gaps) / 1000, moved


def recording_for(program_id, since_s):
    """Path of the newest saved recording of this program started at or after `since_s`
    (epoch seconds, which is what the file names carry), or None."""
    best = None
    for p in glob.glob(f"{CAPTURES}/auto-{program_id}-*.json"):
        try:
            started = int(os.path.basename(p)[:-5].rsplit("-", 1)[1])
        except ValueError:
            continue
        if started >= since_s - 5 and (best is None or started > best[0]):
            best = (started, p)
    return best[1] if best else None


def judge(path, program_id, minutes, trouble):
    """(ok, note) for one saved recording. `trouble` is what went wrong while it ran, if
    anything."""
    ran, gap, longest, moved = measure(load_frames(path), program_id)
    note = (f"{os.path.basename(path)}: ran {ran:.1f} min, a frame every {gap} ms, "
            f"longest gap {longest:.1f} s, {moved} mech positions")
    problems = [trouble] if trouble else []
    if ran < minutes - 4:
        problems.append(f"shorter than the {minutes - 4} min wanted")
    if not 0 < gap <= 300:
        problems.append("not at full rate")
    if longest > 60:
        problems.append("has a hole")
    if moved < 20:
        problems.append("the mechs hardly moved")
    return not problems, note + ("; " + ", ".join(problems) if problems else "")


def wait_scan(pid):
    """Body scan: nobody is in the chair, so it times out after about 110 s. The adjust
    prompt that follows is skipped. True once the program itself is running."""
    t0 = time.time()
    last_skip = 0.0
    while time.time() - t0 < 330:
        st = snapshot()["status"]
        check_pinch(st)
        wall = time.time() - t0
        if st["shoulder_adjust_countdown"] > 0 and wall >= 6 and time.time() - last_skip >= 8:
            send({"type": "skip_shoulder_adjust"})
            last_skip = time.time()
        if (wall >= 6 and st["running_state"] >= 2 and not st["paused"] and st["shoulder_scanning"] == 0
                and st["shoulder_adjust_countdown"] == 0 and st["auto_program_id"] == pid):
            return True
        if wall >= 20 and not st["powered_on"]:
            return False
        time.sleep(1.0)
    return False


def follow(pid, minutes):
    """Watch the program until the chair ends it. Returns what went wrong, or None."""
    limit = time.time() + minutes * 60 + 300
    gone_since = lost_since = None
    trouble = None
    last_remain = None
    last_tick = last_note = time.time()
    while True:
        if time.time() >= limit:
            return trouble or "still running 5 min past its time"
        time.sleep(2.0)
        s = snapshot()
        st = s["status"]
        now = time.time()
        if s["connection"] != "connected":
            # The server reconnects by itself; the status shown meanwhile is stale.
            lost_since = lost_since or now
            if now - lost_since > LINK_LOST_S:
                return f"the Bluetooth link was gone for {LINK_LOST_S} s"
            last_tick = now
            continue
        lost_since = None
        check_pinch(st)
        if not s["capture_run"].get("active"):
            # The server restarted under us: record what is left, and do this program again later.
            if not trouble:
                log("   the recording stopped (server restart?); recording the rest and repeating this program later")
            trouble = "interrupted by a server restart"
            if st["powered_on"]:
                act({"action": "set_read_only", "read_only": False})
                act({"action": "start_passive_capture"})
        running = st["powered_on"] and st["running_state"] >= 2 and st["auto_program_id"] == pid
        if running:
            gone_since = None
            if st["remain_seconds"] != last_remain:
                last_remain = st["remain_seconds"]
                last_tick = now
            elif last_remain == 0 and now - last_tick > 20:
                return trouble                      # time is up; the chair just has not said so
            elif now - last_tick > STALL_S:
                return f"the timer stopped at {last_remain} s left"
        else:
            gone_since = gone_since or now
            if now - gone_since >= 12:
                if last_remain is not None and last_remain > 30 and not trouble:
                    # Nothing in this script ends a program early; the remote does.
                    raise Abort(f"the program ended with {last_remain} s left: someone may be at the chair",
                                hands_off=True)
                return trouble
        if now - last_note >= 300:
            last_note = now
            m = st["mechs"]
            log(f"   ... {st['remain_seconds'] // 60}:{st['remain_seconds'] % 60:02d} left, "
                f"upper {m['upper_track']} lower {m['lower_track']} back {m['backrest']} legs {m['legrest']}")


def run_program(pid, minutes):
    """One program from a cold start. Returns (ok, note)."""
    s = wait_off()
    if s["capture_run"].get("active") or s["routine_run"].get("active"):
        raise Abort("a recording or routine is already running")

    act({"action": "set_read_only", "read_only": False})
    started_s = int(time.time())
    act({"action": "start_passive_capture"})
    time.sleep(1.0)
    send({"type": "power", "on": True})
    time.sleep(6)
    send({"type": "auto_program", "program_id": pid})
    send({"type": "session_timer", "minutes": minutes})

    t0 = time.time()
    scanned = wait_scan(pid)
    st = snapshot()["status"]
    log(f"   scan {'done' if scanned else 'NOT finished'} after {time.time() - t0:.0f} s; "
        f"remaining {st['remain_seconds']} s, elapsed {st['elapsed_seconds']} s")
    if scanned:
        if st["remain_seconds"] < minutes * 60 - 60:
            send({"type": "session_timer", "minutes": minutes})
        trouble = follow(pid, minutes)
        if trouble:
            log(f"   {trouble}")
    else:
        trouble = "the program never got past the body scan"

    act({"action": "stop_capture"})
    time.sleep(1.5)
    # State 1 is the chair already switching off by itself; only a chair still on gets the key.
    if snapshot()["status"]["running_state"] >= 2:
        send({"type": "power", "on": False})
    act({"action": "set_read_only", "read_only": True})

    path = recording_for(pid, started_s)
    if path is None:
        return False, "no recording was saved" + (f"; {trouble}" if trouble else "")
    os.makedirs(KEEP, exist_ok=True)
    shutil.copy2(path, KEEP)
    return judge(path, pid, minutes, trouble)


def main():
    flags = [a for a in sys.argv[1:] if a.startswith("--")]
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    minutes = 30
    for f in flags:
        if f.startswith("--minutes="):
            minutes = int(f.split("=", 1)[1])
        elif f != "--check":
            sys.exit(f"unknown option {f}")
    if minutes not in TIMERS:
        sys.exit(f"the chair's timer takes {TIMERS} minutes")
    programs = [int(a) for a in args] or PROGRAMS
    unknown = [p for p in programs if p not in NAMES]
    if unknown:
        sys.exit(f"not recorded by this script: {unknown} (Demo, 199, does not massage an empty chair)")

    # The server may be restarting at the moment this starts: wait for it.
    try:
        call(tp.post, "/api/auth/login", {"username": tp.USER, "password": tp.PASSWORD})
        s = wait_connected() if "--check" not in flags else snapshot()
    except Abort as e:
        sys.exit(f"not starting: {e}")
    st = s["status"]
    est = len(programs) * (minutes + 4)
    log(f"plan: {[NAMES[p] for p in programs]}, {minutes} min each, about {est // 60} h {est % 60:02d} min")
    log(f"chair: {s['connection']}, powered {st['powered_on']}, recording {s['capture_run'].get('active')}, "
        f"routine {s['routine_run'].get('active')}, pose {st['mechs']['backrest']}/{st['mechs']['legrest']}")
    if "--check" in flags:
        return
    if st["powered_on"]:
        sys.exit("the chair is on (someone may be using it); not starting")
    if s["capture_run"].get("active") or s["routine_run"].get("active"):
        sys.exit("a recording or routine is already running; not starting")

    # `systemctl stop` sends SIGTERM: leave through `finally`, so the chair is switched off.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit("stopped from outside"))
    results = {}
    again = []
    hands_off = False
    try:
        for round_no, queue in ((1, programs), (2, again)):
            for pid in list(queue):
                log(f"== {NAMES[pid]} (program {pid}){' again' if round_no == 2 else ''}")
                ok, note = run_program(pid, minutes)
                log(f"   {'ok' if ok else 'NOT GOOD'}: {note}")
                results[pid] = (ok, note)
                if not ok and round_no == 1:
                    again.append(pid)
                log(f"   resting {REST_BETWEEN_S} s")
                time.sleep(REST_BETWEEN_S)
    except Abort as e:
        hands_off = e.hands_off
        log(f"STOPPED: {e}" + (" (sending the chair nothing more)" if hands_off else ""))
    finally:
        try:
            st = tp.snapshot()["status"]
            if st["running_state"] >= 2 and not hands_off and not any(st.get("pinch", {}).values()):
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
