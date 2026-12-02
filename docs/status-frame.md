# RT8801A status frame (0x2001 / 0xA001), 128 bytes

What each byte means on the Infinity Ultra Imperial (Rongtai RT8801A), and how it was
verified. "Vendor" means the Rotai phone app's `StandardBleOrderConsumer` reads it that way;
"probe" means it was confirmed on the chair with `imperial-probe track` or the
airbag probe. Recordings from the probes are kept in `~/.config/imperial-chair/probes/`.

## The tool: `imperial-probe`

Everything in this document was measured or checked with `imperial-probe` (`crates/probe`;
`nix build .#probe`, or `cargo run -p imperial-probe --` in the dev shell). It signs in to
imperial-server and sends actions like the web app does. Until 2026-12-01 these were Python
scripts in `scripts/probes/`; each was ported with its key sequence compared against the
original, and the recordings and marks files they left keep their names.

| Command | What it does |
|---|---|
| `track [--settings] [--skip-actuators] [--attach]` | Actuators at idle, then upper-only and lower-only manual sessions after the scan; `--settings` steps 4D, width and speed instead |
| `calibrate` | Lower kneading rate per speed, kneading direction per technique, leg extension keys |
| `handoff [program]` | Whether a built-in hands its lower technique over to manual mode |
| `position` | How the position keys and focus zones steer each mech |
| `recline-keys [--skip-session]`, `recline-coupling` | How the recline keys behave, alone and together |
| `steering-check`, `recline-check` | A temporary routine run end to end: position steering, recline poses |
| `rerun [--minutes N] [programs]` | Every built-in at full rate, each from a cold start, unattended |
| `judge <recordings>` | Whether a recording shows its program really running, full length, full rate |
| `audit-bits [--all] [--lower] [--byte N...]` | Which bits of the frame change, and which the byte map does not explain |
| `builtin-extras [--manual]` | Recline, kneading direction, repeats and timer in the built-in recordings |
| `marks <capture> <marks> [--dump text]` | A probe's recording step by step |

The chair probes need the chair EMPTY and off, refuse to start otherwise, write
`probes/<name>-<time>.marks.jsonl` and copy their recording next to it. They stop on a pinch
sensor, sending only actuator STOP keys and no power-off.

## Read this first: the body-scan trap

Selecting any technique or program right after power-on starts the TrueFit body scan. With
nobody in the chair a *manual* session never leaves that state: byte 27 & 7 stays 1, byte 6
stays 10, and both mechs plus the recline run the same scan choreography no matter what is
selected (techniques even read back as set). A built-in program does time out of the scan
(about 110 s) and then really runs.

So a probe of mech behaviour must first get past the scan: start a built-in program, wait for
byte 27 & 7 == 0 and byte 6 == 0, then switch to manual. `imperial-probe track` does this. Probes
that skip it (the first three on 2026-11-30) only ever recorded the scan.

## Demo (program 199) does not massage an empty chair

Two recordings, both with nobody in the chair, and in neither do the mechs work:

| | Nov 28 (after 11 other programs, scan done) | Dec 1 (cold start, full rate) |
|---|---|---|
| Body scan | already done (26 bits 0–2 = 7, 27 = 0x08) | never starts (27 = 0x00, 26 = 0x90, byte 6 stays 10) |
| Recline | 177/193 → 99/156 | 0/0 → 100/158 in 47 s |
| Mechs | upper track 94–98, lower 0, byte 72 all high | parked 174/70, byte 72 all high |
| Timer | remaining frozen at 1800, elapsed wraps 0–59 | remaining frozen at 600, elapsed wraps 0–59 |
| Length | cut off by the batch at 8 min | still the same after 18 min |

So the "8 minutes" in the batch recorder was its own cut-off, not something the chair
reported, and the routine made from the Nov 28 recording holds only the recline. Whether
Demo does more with someone seated is not known. `imperial-probe rerun` (the unattended
full-rate recording of the built-ins, `crates/probe`) leaves it out.

A chair that is on with a program selected is therefore not proof that the program runs:
check that the timer counts down and that byte 26 bits 0–2 read 7.

## Session state

| Byte | Meaning | Source |
|---|---|---|
| 0–1 | Echo of the last key code the chair received (LE), for one frame; otherwise 0. Built-ins do not echo their internal technique changes. | probe |
| 2–3 | Remaining seconds (LE) | vendor |
| 4–5 | Elapsed seconds (LE) | vendor |
| 6 | Shoulder-adjust countdown; 10 while idle or scanning, counts down, 0 in massage | vendor + probe |
| 16 | Program: 1–11 built-ins, 199 Demo, 254 manual | probe |
| 24 | Low nibble running state (0 standby, 1 resetting, 2 on/idle, 3 running); bit 5 paused | vendor + probe |
| 27 | Bits 0–2 shoulder-adjust/scan state (1 scanning, 2 adjust prompt, 0 done); bit 3 "shoulder OK" | vendor + probe |

## Back mechanisms (the part the phone app does not show)

| Byte | Meaning | Source |
|---|---|---|
| 8 | **Upper mech track position.** ~65 at the neck end, up to 250 at the bottom of its travel. Parked 174. | vendor ("walk percent") + probe |
| 9 | **Lower mech track position** on its own section. 0 top, up to ~119. | probe |
| 28 | **Upper kneading-motor angle**, 0..=80 per turn (about one turn per 4 s at speed 2). Holds still unless that motor turns. | probe |
| 29 | **Lower kneading-motor angle**, same scale. | probe |
| 18 | Upper technique code (1 knead, 2 reverse knead, 3 tap, 4 knock, 5 sync, 7 knead-rub, 10 shiatsu, 11 bone relax, 13 rhythm tap, 14 tuina, 25 variable tap, 26 4D shiatsu). Reported in built-ins too. | vendor + probe |
| 19 | Lower technique code (1 knead, 3 tap, 4 knock, 5 sync). **Manual mode only; 0 during built-ins.** | vendor + probe |
| 20 | Focus zone: low nibble upper, high nibble lower (1 whole, 2 partial, 3 point) | vendor + probe |
| 21 bits 6–7, 22 bit 0 | Upper knead-arm width position: cycles 1→2→3 with byte 28 while kneading; with the motor still it is the width setting (1 narrow, 2 medium, 3 wide) | vendor ("SetKneadPos") + probe |
| 22 bits 1–3 | **Upper kneading speed**, 0 = kneading motor off. In a manual session it is the speed setting | vendor + built-in recordings |
| 23 bits 2–4 | **Upper percussion speed**, 0 = percussion off. In a manual session it equals the field above (which is why it was first read as a copy); built-ins set the two independently | built-in recordings |
| 22 bits 4–6 | Lower knead-arm width position; cycles while the lower mech kneads, and follows the width key otherwise | probe |
| 22 bit 7, 23 bits 0–1; 23 bits 5–7 | The same pair for the lower mech. Live in manual sessions (first field 0 when the lower mech is off). **In built-ins both read 2 in every frame**, whatever the lower mech does | vendor + probe + built-in recordings |
| 44 bits 3–5 | **4D level**, 0–5. Follows the 4D key (0x2200+n) exactly; built-ins vary it live. Bytes 46 (× 36) and 47 (× 9) hold the intensity setting: equal to this level in manual sessions, fixed at 5 throughout built-ins. | probe |
| 50 bits 6–7 | Upper mech travel direction (1 = byte 8 rising, 2 = falling, 0 = stopped) | probe |
| 51 bits 0–1 | 4D depth motor direction (1 = level rising, 2 = falling). Active through built-ins, which vary the depth; idle in manual sessions at a fixed level. | built-in recordings |

Evidence (track probe, 2026-11-30, all after the scan):

- Upper-only knead, whole track: byte 8 walks and byte 28 turns; byte 9 and byte 29 hold.
- Upper on Point: byte 8 holds, byte 28 keeps turning.
- Lower-only knead, whole track: byte 9 walks 0–80 and byte 29 turns; byte 8 holds at 127
  and byte 28 stops.
- Lower on Point: byte 9 holds, byte 29 keeps turning.
- Lower tap and knock: byte 9 walks, byte 29 parks at 0. **Tapping and knocking use a
  percussion motor that the frame does not report**, for either mech.
- Lower sync (knead + knock): byte 29 turns like knead.

What that allows for built-in programs: the lower mech's position and whether it is kneading
are measured. Lower tap versus knock cannot be told apart, and knead versus sync cannot
either.

Technique keys toggle: sending the technique that is already running switches it off.

The mech-position key 0x21F0 raised byte 8 (128 → 133) and 0x21F1 lowered it, with the upper
mech on Point. Since small values are the neck end, 0x21F0 moves the upper mech *down* the
back. With only the lower mech on Point, neither key moved anything.

## Recline

| Byte | Meaning | Source |
|---|---|---|
| 10 | Backrest recline, 0 upright .. 200 flat | probe (program start, stretch programs) |
| 11 | Legrest, 0 down .. 200 raised. The recline key raises it before the backrest moves. | probe (actuator nudges at idle) |
| 32 bits 0–1 | Zero-gravity preset | vendor |
| 48 bits 2–3 | Backrest motor direction (1 = reclining, 2 = returning) | built-in recordings (95–100% agreement with byte 10) |
| 48 bits 4–5 | Legrest motor direction (1 = rising, 2 = lowering) | built-in recordings (98–100% agreement with byte 11) |

**Recline keys and replay** (`crates/protocol/src/recline.rs`). A routine stage can carry a
pose (`recline: {backrest, legrest}`, raw 0–200). The converter fills it with the position
each actuator last rested at, so a new pose starts a new stage and the travel to it counts
for the stage before. While the routine runs, `ReclineSteering` holds the actuator keys
until the pose is reached.

How the keys behave, measured with the chair empty on 2026-12-01
(`imperial-probe recline-keys` and `recline-coupling`; recordings in the probes folder):

| Key | Effect |
|---|---|
| 0x2E20 / 0x2E21 / 0x2E22 | Legrest up (byte 11 rises) / down / stop. 12–14 units/s; stops within a frame, then coasts 1–3 units |
| 0x2E11 / 0x2E10 / 0x2E12 | Backrest recline (byte 10 rises) / upright / stop. 7–8 units/s |

- **A backrest key carries the legrest along.** Recline raises it, upright lowers it, at the
  legrest's normal speed: the upright key took the chair from 130/200 to 0/3 in 18 s.
- **Until the legrest gets a key of its own.** A legrest key, or a legrest STOP, sent after
  the backrest key makes the legrest do exactly that while the backrest carries on: recline
  plus legrest-down moved 63/200 to 107/116 in 6 s; recline followed by a legrest stop moved
  the backrest 63 → 94 with the legrest fixed at 97; and a legrest stopped mid-way stayed
  at 68 while the backrest ran on for 4 s.
- **Keys latch, and the chair stops at the end of the travel by itself** (legrest raise with
  no stop sent: ran to 200 and the direction flag cleared).
- **Lead-in.** The first recline after power-on is preceded by 24 s in which the backrest
  stands still with byte 48 bits 0–1 set (the legrest is carried up meanwhile). A second
  recline in the same power-on started at once.
- **Outside a session the recline key stops at 130** by itself. Inside a session it goes
  on to 200, like the built-ins (end-to-end check below).
- **Inside a manual session** (after the scan) the keys act the same: upright 5 s took
  102/200 to 62/144, recline 5 s took it back to 100/199, and both pairs of keys moved both
  actuators together.

So both actuators are driven at once, each to its own target, and whenever a backrest key
goes out the legrest's own command (its move key, or a stop) is sent right after it. A key is
released on arrival (within 5 units is left alone), when nothing has moved for 3 s (legrest)
or 6 s (backrest; the lead-in counts as movement), after 30 s / 75 s at most, on pause, on a
pinch sensor, and when the routine ends or is stopped. Steering waits for the body scan like
the mech steering. A stage with a pose does not send the zero-gravity preset: key 0x2440
(preset 0), which every stage used to send, drives the chair upright (the steering check of
2026-11-30 shows it going from 135/158 to 0/0 during the first stages).

End-to-end check on the chair (`imperial-probe recline-check`, 2026-12-01, empty chair, a
four-stage routine after the body scan):

| Stage | Pose wanted | Started at | Ended at | Time to arrive |
|---|---|---|---|---|
| 1 | 70 / 200 | 96 / 199 | 72 / 199 (see below) | 3.3 s |
| 2 | 200 / 5 | 72 / 96 | 200 / 2 | 28.9 s |
| 3 | 130 / 97 | 200 / 2 | 132 / 93 | 16.1 s |
| 4 | 70 / 200 | 132 / 93 | 72 / 200 | 11.2 s |

Every pose was reached within 4 units; each move was one key per actuator and one stop, and
no key was left held. The backrest ran at about 4.5 units/s on the long recline.

**The chair moves the legrest by itself while the foot and calf airbags grip.** In stage 1,
after the pose was reached and with no key from us, the legrest went 199 → 97, back to 200
and down to 97 again (about 8 s each way), each time with the foot and calf valves on and
never otherwise: the airbag program's leg stretch. The steering leaves a pose alone once it
has been reached, so it does not fight this; the price is that a stage can end with the
legrest mid-stretch. The legrest's 95–100 positions in the built-in recordings are mostly
poses of their own all the same: of the 154 moves there between about 200 and about 97 with
the backrest still, 49 had the foot and calf bags gripping, 55 only the foot bags and 50
neither, so gripping does not mark them out and the converter keeps them all. (The airbags were on in this
check because the built-in used to pass the scan had enabled them; a stage's `air_all: 0`
sends only key 0x251D, which does not switch the zones off.)

## Airbags

| Byte | Meaning | Source |
|---|---|---|
| 17 | Enabled zones: bits 1–2 shoulder+arm, 3 back, 4 hips, 5 calf/leg, 6 foot | vendor + probe |
| 68–71 | Live valves (1 = inflating): 71 & 0x03 or 70 & 0x09 shoulder/arm, 70 & 0xF0 back, 69 & 0x05 hips, 68 & 0x30 calf/leg, 68 & 0x03 foot | probe |
| 76–79 | Mirror of the valves, active-low; all zero in standby | probe |
| 116–118 | Per-zone pressure levels | vendor + probe |

Zone toggles (0x2501–0x2506) add to the enabled set and keep their own level; 0x250F clears
all. The Arm toggle (0x2502) does nothing on this chair.

Byte 109 low nibble is the session length: 1 = 10 min, 3 = 30 min (the Nov 28 recordings
ran at 3, the Nov 30 probes at 1).

## Rollers and heat

Bytes 34, 35, 37, 114, 115 (calf and foot rollers) and 40–42 (heat) follow the vendor
decoder. Bytes 34/35 change by themselves during sessions; they are program choreography,
not noise.

## Known non-signals

- Byte 28 >> 5 is what the vendor app calls "4D strength". On this chair byte 28 is the
  kneading-motor angle, so that reading is noise; the 4D level is byte 44 bits 3–5 (which the
  vendor app labels "3D strength").
- The one-frame dips of byte 72 every ~1.16 s (low nibble, and
  separately bits 5–7) happen in every manual mode and with the lower mech off. They are a
  refresh artefact, not a tap rhythm. The byte itself is not noise: see "Byte 72" below.
- Byte 73 bits 5 and 7 go low for seconds at a time only while the calf rollers run
  (byte 34 = 0x50); they belong to that mechanism.
- Byte 49 bits 0–1 are the leg extension motor (see the bit audit), not a mech signal.

## Byte 72: mech state flags (built-in programs only)

Found by the bit audit below; earlier versions of this file called it a heartbeat. The bits
are active-low. Bits 0–3 belong to the upper mech, bits 5–7 to the lower mech, bit 4 stays
high. In a manual session they sit high whatever runs, apart from a one-frame dip of each
group about every 1.16 s. In a built-in program they follow what the program has each mech
doing. Lower group, over all twelve built-in recordings (14,921 frames, each compared with
what bytes 9 and 29 show the mech doing):

| Bits 7 6 5 | Frames | Lower mech measured as |
|---|---|---|
| 1 0 1 | 6,402 | kneading in every frame (4,871 in place, 1,531 while travelling) |
| 1 1 0 | 4,444 | travelling in 4,408 (3,020 of them kneading as well) |
| 1 0 0 | 553 | kneading and travelling in 545 |
| 1 1 1 | 2,324 | idle in 1,987 |
| 0 0 0 | 1,188 | idle in 761; see below |

Bit 7 is never low by itself (10 frames in 14,921), and neither is bit 2 in the upper group:
each goes low only when its whole group does.

**The all-low state of the lower group is lower percussion on one spot.** Single frames of
it are the 1.16 s dip. Sustained, it occurs in only two programs: Morning (stretches of up to
371 s, about two thirds of the recording) and Neck & Shoulder (three stretches of 83–85 s).
In every such stretch the lower mech sits still at kneading angle 38 at position 2–3, and
nothing else in the frame distinguishes it from the plain idle state (1 1 1), which occurs at
any angle and position.

How that was settled: on 2026-11-30 the owner sat through the start of Neck & Shoulder and
felt tapping on his buttocks, with a break every few seconds, at about 60 s. In the Nov 28
recording the lower mech does nothing else in the first 87 s of that program: it sits at
position 2 in this state. The upper label in the same passage runs knead 13 s, then knock
10 s / knead 4 s five times over (knock at 18, 33, 48, 63 and 77 s), then shiatsu at 88 s,
which is the rhythm he described. So:

- The state marks the passage, not each burst: the flags stay low through the breaks.
- It does not say tap or knock. The converter calls it Tap, the owner's word for it.
- Lower position 2–3 is at the buttocks.

Limits of the evidence: that run was not recorded (the BLE link had dropped unnoticed, fixed
in 6dc7892), so the match is by timing against another run, and Morning's long stretches are
labelled by extension. Things that argued the other way before the owner's answer, kept for
the record: angle 38 is the lower mech's home angle (it also rests there after the body
scan), not one of the width angles at which the arms park for manual tap and knock (0, 22,
42; the upper mech's are 3, 20, 40); Morning holds the state on one spot for four to six
minutes at a time; and tapping never produces an equivalent state in manual sessions or for
the upper mech in built-ins. In Morning each stretch opens with about five quick jogs of the
lower mech, 3 → 0 → 3, some 7 s apart, during which the bits read 1 1 0.

`LiveMechs::lower_percussing` decodes the state (built-ins only, held for 500 ms or more),
and the capture converter turns stages where it holds into "Lower Tap in place" at the
recorded position.

**Lower percussion while travelling is not flagged either way.** Eight programs have the
lower mech sweeping back and forth with the kneading motor parked at a width angle (0, 42 or
78), which is exactly how manual tap and knock look (byte 9 walks, byte 29 parked). Bits 7 6 5
read 1 1 0 throughout. Time in such sweeps: Waist & Glutes 189 s, Extension 118 s, Night
108 s, Vigor 103 s, Back & Spine 55 s, Breathe 54 s, Post Workout 26 s, Mid-day 23 s; none in
Morning, Neck & Shoulder, Rest & Restore or Demo. There is no manual "rolling" technique on
this chair, so these are most likely tap or knock passes, but nothing in the frame says
which, or proves the percussion motor is on.

Upper group, same recordings: bit 0 low goes with the upper mech travelling under program
control, bit 1 low only ever occurs while it kneads, bit 3 low goes with shiatsu and tap
moves where the kneading motor is parked. The upper group is never all-low for longer than
the one-frame dip.

During the body scan the pattern is bit 1 and bit 6 low; with no session the byte is 0.

## Stage fields beyond the mechs' techniques

| Field | Meaning | Replay |
|---|---|---|
| `upper_range`, `lower_range` | Where each mech works (raw track units) | Steered, see "Steering the mechs" |
| `recline` | Backrest / legrest pose | Steered, see "Recline keys and replay" |
| `lower_speed` | The lower mech's own speed, when it differs from the stage's | Speed keys for each mech |
| `upper_off` | The upper mech rests: a lower-only stage, or a pause | No upper technique is sent, and a running one is switched off (the keys toggle) |
| `airbags` / `air_all` | Per-zone levels, or one level for all | With no airbags at all, 0x250F is sent: strength 0 (0x251D) leaves the zones on |

Not replayable: a lower-mech sweep over less than about half its track. The lower mech can be
let run its whole track or be caught on one spot; nothing found so far sets its direction or
turning points, so such a sweep becomes a held spot.

## What else the built-in recordings hold (2026-12-01)

From `imperial-probe builtin-extras`, over the twelve Nov 28 recordings.

**Recline, which the generated routines did not replay until 2026-12-01** (see "Recline keys and
replay" above). Every program moves the
backrest (byte 10, seen 69–200) and the legrest (byte 11, seen 0–200) through 7 to 19
resting poses, with the legrest motor running 134–247 s and the backrest up to 121 s per
program. Typical: Rest & Restore alternates 70/200 (back up, legs raised) with 200/0–6 (back
flat, legs down) about every minute; Vigor stays at 99/200 throughout. The zero-gravity
field (byte 32 bits 0–1) reads 0 in every frame of every program, and that field is all a
routine stage carries today, so a replayed routine leaves the chair wherever it stands. The
positions, the direction flags (byte 48) and the drive lines (byte 73 bits 1–2) are enough
to steer both actuators to each stage's pose with the actuator keys.

**Kneading direction.** Measured in a manual session (`imperial-probe calibrate`,
2026-12-01): Knead, Sync and the lower mech's Knead and Sync all turn the motor one way (angle
rising); Reverse Knead (label 2) turns it the other way at the same rate; Knead & Rub rocks
back and forth with no net rotation. Built-ins use both directions for long stretches. Upper
mech by label: Sync (5) runs reversed almost entirely (Rest & Restore 1 s forward / 416 s
reversed, Neck & Shoulder 0 / 282, Extension 0 / 237), Knead (1) is forward in Morning
(260 / 4) and Waist & Glutes (371 / 20) but reversed for all of Breathe (0 / 457) and most of
Mid-day (142 / 396). So a built-in "Sync" is reversed kneading plus percussion, which the
manual Sync (forward) does not reproduce, and a reversed built-in "Knead" is the manual
Reverse Knead. The lower mech runs both ways about equally in every program and has no
reverse key.

**Kneading speed.** The angle advances at a steady rate per speed level (units/s, 81 = one
turn; from the unwrapped angle):

| Level | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Upper | 12.8 | 20.1 | 25.0 | 27.1 | 33.5 |
| Lower | 21.3 | 25.7 | 29.9 | 31.6 | 34.2 |

A full-rate recording therefore gives the lower mech's real kneading speed in a built-in,
where its speed fields are frozen; the converter does this (`RawPhase::lower_speed`, from
frames at most 0.4 s apart over at least 3 s of kneading) and stores it as the stage's
`lower_speed`. The Nov 28 recordings are too coarse for it, so their stages carry none.

**Programs repeat.** Neck & Shoulder matches itself 85% at a lag of 1,495 s and 65% at
760 s (a block of about 12.5 minutes played twice and a bit), Morning 70% at 885 s, Waist &
Glutes 53% at 505 s. The session timer only cuts a program short: the first 90 s of Rest &
Restore are the same, bin for bin, at the 10-minute and the 30-minute setting.

## Bit audit (2026-11-30)

`imperial-probe audit-bits` loads every recording (37,362 frames from 24 recordings) and
classifies all 1,024 bits: 657 are never set, 63 always set, 304 change. Of the changing
bits 230 were in this file and 74 were not. What the 74 turned out to be:

| Bits | Meaning | Evidence |
|---|---|---|
| 72 (all) | Mech state flags, see above | built-in recordings |
| 68 bit 2, 69 bits 6–7, 70 bits 1–2 (and their mirror in 76–78) | More airbag valves. Active with the airbags enabled whether the lower mech is on (20%) or off (11–24%), never with the airbags off | post-scan probes |
| 73 bit 1 | Backrest motor drive, active-low: low in every frame where the backrest direction flag is set | all recordings |
| 73 bit 2 | Legrest motor drive, active-low, same test | all recordings |
| 73 bit 3 | One pulse (0.3–0.7 s) each time the legrest motor starts | recline probes |
| 73 bits 5, 7 | Leg airbag lines: they change in the same frame as the foot and calf valves (byte 68) in 57–64% of their edges. Earlier read as calf-roller lines, which run at the same times | full-rate recordings |
| 74 bit 2 with 75 bits 4–7 | Low between grips of the foot and calf airbags (the bags are vented), and bracketing the byte 49 motor below: they go low about 1.5 s before it starts and return with it | recline check |
| 49 bits 0–1 | **Leg extension motor**: 1 while extending (key 0x2E30), 2 while retracting (0x2E31), confirmed with the keys inside a session. The chair also runs it by itself for 3–4 s at a time between airbag grips, and as one out-and-back pair during the body scan. Outside a session the keys do nothing. There is no position byte | calibration probe 2026-12-01 |
| 37 bit 4 | Phase of the airbag cycle: it flips in the same frame as the shoulder/arm valves (69 bit 6, 70 bits 0–3) | 102 flips |
| 75 bits 0, 1 | One-frame pulses at those flips: bit 0 when 37 bit 4 sets (91%), bit 1 when it clears (96%) | same |
| 73 bit 0 | A 0.16 s pulse every 6–15 s in any session; nothing else changes with it. Unknown | 163 pulses |
| 120 bits 0–2; 121 bit 7 with 122 bits 0–1 | Two copies of the intensity setting. Both follow the 4D key; 5 in built-ins. Vendor names for 120–121: AutoIntensity and per-region levels | settings probe |
| 21 bit 3 | Manual sessions only; always set while a lower technique is selected | all recordings |
| 21 bits 0, 1, 4; 24 bit 4; 26 bits 4, 7 | Set whenever a session runs | all recordings |
| 26 bits 0–2 | 7 once the body scan has finished (same frames as byte 27 bit 3) | all recordings |
| 27 bit 6 | One-frame blip when a speed key is pressed at the limit | old probes |
| 27 bits 4–5 | Brief, around focus-zone changes | post-scan probes |
| 30 bit 3 | Set while program 1 (Morning) runs, in no other program | built-ins and probes |
| 32 bit 3 | A built-in stage flag in programs 1, 3, 4, 10, 11. Flips only at stage boundaries, and only ever set while the foot-roller speed field is 0 | built-in recordings |
| 37 bits 2, 6, 7 | Leg unit: on with the rollers | all recordings |
| 48 bits 0–1 | The lead-in before the first recline: set for about 24 s while the backrest still stands at 0 (at session start, and when the recline key is held from upright) | recline probes |
| 57 bit 1, 60 bit 0 | Constant except for a handful of single frames (60 bit 0 dips with the lower mech at the top of its track) | all recordings |
| 93 bit 1 | Unknown. Came on part-way through the Nov 28 batch and stayed on; never set since | built-in recordings |
| 112 bits 0–1 | Unknown. 3 until Nov 30 midday, 0 since; never changes within a session | all recordings |

None of these differs between lower tap, knock, knead and off in a manual session. The
vendor phone app reads 51 of the 128 bytes and nothing about the lower mech beyond its manual
settings (bytes 19, 20, 22–23); bytes 9, 29 and 72 are not read by it at all.

## Percussion: reported for the upper mech, not found for the lower

**Upper mech (found 2026-12-01).** Byte 23 bits 2–4 is its percussion speed and byte 22 bits
1–3 its kneading speed. Built-ins set them independently, so the frame says in every frame
whether each motor of the upper mech is on, and how fast:

| Label | Kneading / percussion in built-ins |
|---|---|
| Knead, Knead & Rub, Shiatsu | Percussion 0 always |
| Tap | Kneading 0, percussion 1–5 (mostly) |
| Knock | Both on: built-in "knock" kneads as well |
| Sync | Both on |
| Bone Relax | Mostly percussion 0, sometimes 1–2 |

The capture converter uses this for built-in recordings (`RawPhase::upper_technique`): a
stage gets the manual technique closest to what the upper mech's motors did under its label.
Kneading that turned in reverse becomes Reverse Knead; a "Knock" with the kneading motor on
becomes Sync; a "Sync" with percussion off becomes kneading, and with kneading off, Knock.
The stage speed is the kneading speed, or the percussion speed when only percussion runs. A
built-in "Sync" (reversed kneading plus percussion) has no manual equivalent and is replayed
as Sync, kneading forward. Manual sessions keep their labels, because there both fields just
show the speed setting.

**Lower mech.** Its two speed fields read 2 / 2 in all 18,573 built-in frames, and its label
(byte 19) reads 0. With the upper mech's percussion now known frame by frame, every other bit
was tested against it: none follows it (the best, byte 32 bit 3, is set in 80% of percussion
frames and 25% of the rest). So the frame has no "percussion motor running" line for either
mech; the upper's is known only because the program writes its speed into the settings
fields. Kneading with percussion (Sync) also leaves no mechanical trace: the lower kneading
motor turns at 25.0 units/s in Sync against 25.7–25.9 in Knead, with the same scatter.

**A reading that fits the one observation there is.** In Neck & Shoulder the lower mech is
in its all-low state from 0:02 to 1:26, and the upper percussion speed is 0 until 0:18, then
2 for 10 s / 0 for 4 s five times. The owner felt the lower mech start tapping about 60 s
after pressing start (scan included) and take a break every few seconds. That matches the
percussion speed field, not the state, which is continuous. If the program has one
percussion setting for both mechs and the lower-group state only says whether the lower mech
takes part, then for the lower mech: on/off and rhythm come from byte 23 bits 2–4, tap versus
knock from the label, and since bit 7 is low only in the all-low state, built-ins would never
combine lower kneading or lower travel with percussion. Not verified. Three passages of
Neck & Shoulder would test it by feel (times from the start of the massage):

| Time | Frame says | Question |
|---|---|---|
| 1:45–2:42 | upper Sync, percussion on; lower flags idle | Is the lower mech tapping? (No, if the state is what enables it) |
| 5:03–5:29 | upper Sync, percussion on; lower kneading | Does the lower mech knock while it kneads? |
| 0:18–1:26 | as observed | Does each lower burst start and stop with the upper knocking? |

## Percussion in manual sessions: nothing in the frame

Tapping pulses with a pause about every second; knocking is continuous. Neither leaves a
trace in this frame, for either mech (track and settings probes, 2026-11-30):

- Per-bit toggle rates over all 128 bytes are the same for lower tap, lower knock and lower
  knead-on-Point, apart from the technique code (byte 19, manual mode only) and the kneading
  bytes. Upper tap versus upper knead shows the same. That holds for manual sessions, the
  only place where the lower technique is named. In built-ins, byte 72 shows lower
  percussion on one spot (see above), but not tap versus knock.
- The mech's travel speed has no periodic component near 1 Hz in tap that knock lacks.
- The lower mech travels at the same speed in every technique (7.0–7.2 units/s at speed 2),
  so travel speed is no fingerprint either.
- Every 2-bit motion flag in bytes 48–51 is accounted for by another motor (see above); none
  belongs to percussion.
- The bridge relays no frames addressed to anything but us (the server logs any it sees as
  "RX frame for another address"); nothing arrives besides replies to our polls.

Telling lower tap from knock in a built-in therefore needs something outside the frame: a
microphone or accelerometer near the chair, or the main board's firmware.

Two more chair-only routes, both closed (2026-11-30):

- **Handing a built-in over to manual mode** (`imperial-probe handoff`). Manual mode
  reports the lower technique, so if the lower mech kept working across the switch, byte 19
  would name what it was doing. It does not: focus-zone keys leave the built-in running
  untouched, and the upper technique key switches to manual (program 254) with the upper
  technique kept, but the lower mech stops at that instant (byte 19 = 0, kneading-motor angle
  frozen, lower zone 0).
- **Firmware from the vendor's update server.** The Rotai app asks
  `https://iot3.xingzhuo.xyz/api/admin/1.0/v1/firmware/latest` with `channel_code=rt`,
  `product_model`, `nwm_model` (board name), `product_model_code` (bytes 36–37 of the board's
  0x5106 reply; 318 for this main board), `check_code` (bytes 52–55; `ffff0308`) and
  `check_version` (bytes 32–33; 1.01). No login is needed. For this chair's main board it
  returns `data: null` in every form tried, so no image is published there for the RT8801A.
  Querying other models was not done.

## Steering the mechs (position control)

Measured with `imperial-probe position` and verified end to end with
`imperial-probe steering-check` (2026-11-30). The logic lives in
`crates/protocol/src/position.rs`.

**Upper mech**

- On Point or Partial, key 0x21F0 moves it down the back (byte 8 rising) and 0x21F1 up. The
  key latches: the mech keeps moving until 0x21F2 (stop). A reverse key takes effect without
  a stop in between. Speed is about 2 units/s between ~118 and 149 and 5–8 units/s below
  that; the chair's own Whole travel is 1.1–1.7.
- It holds wherever it is stopped.
- Partial is not a fixed width. Selected at 133 it travelled 126–140, at 149 it travelled
  139–159, at 180 it travelled 157–207: it covers the body section the mech is in.
- The keys need the upper technique to be on. With only the lower mech running they do
  nothing.

**Lower mech**

- Switching Whole → Point as it passes a target stops it within 1–2 units, provided it has
  been travelling on Whole for a moment. Point sent 0.2 s after Whole was accepted (the zone
  read Point) but the mech ran on to the top of its track.
- Its Partial covered 0–79, most of the track, so it is not used.
- Its Whole travel does not always reach the same bottom: 69, 80, 86, 93, 108 and 114 were
  all seen as turning points.

**Coupling**

- The upper mech can sit on Point while the lower travels on Whole, and each zone can be set
  separately as long as the upper one is set first.
- Any position key makes the lower zone read Point. A lower mech that was travelling keeps
  travelling anyway; one that was pinned is dragged along with the upper mech, in the same
  direction, and stops with it.
- So: place the upper mech first, then pin the lower one, and do not press position keys
  afterwards. A stage that pins the lower mech cannot also sweep the upper one; it uses the
  chair's Partial instead.

**What the sequencer does with a stage's `upper_range` / `lower_range`**

| Range | Plan |
|---|---|
| Upper span ≥ 110 | Whole |
| Upper span ≤ 6 | Seek to the centre with the keys, then hold on Point |
| Upper, anything between, lower not pinned | Paced sweep between the bounds at 1.4 units/s |
| Upper, anything between, lower pinned | Seek to the centre, pin the lower mech, then Partial |
| Lower span ≥ 50 | Whole |
| Lower, narrower | Caught at the centre and held on Point |

A stage with no lower technique switches the lower mech off (its key toggles).

Steering only runs once the chair is actually massaging. An empty chair started cold never
leaves the body scan (see the top of this file), so testing a routine without a person needs
a built-in started first; `imperial-probe steering-check` does that.

## Querying the firmware

**Contents: cannot be read back.** The update protocol (`StandardFirmwareUpgradeRunnable` in the
vendor app) is: 0x6008 enter upgrade mode, 0x6000 jump to the bootloader, 0x6001 query state
(bootloader or application), 0x6002 query packet length, 0x6003 erase, 0x6004 write, 0x6006
verify, 0x6007 leave the bootloader, 0x6009 leave upgrade mode. Verify takes no arguments and
answers only pass or fail, so it cannot be used to recover contents. None of these commands
can be constructed by this project.

**Description: every board will give one.** Frames are routed to the board named in the target
byte. The read-only 0x5106 query, sent to each board the vendor app queries, returns its
version (bytes 32–33), address (35), board type id (36–37) and bootloader / application
memory ranges (40–55). `ClientAction::QueryBoardFirmware` does this; the Chair tab lists the
answers. On this chair (2026-11-30, in standby):

| Board | Addr | Version | Type id | Calls itself | Program memory |
|---|---|---|---|---|---|
| Main (RT_Main) | 0x01 | 1.01 | 318 | RT8801A / US047 | 0x08008000–0x0803FFFF, 224 KB |
| Tablet (RT_UserInterface) | 0x0F | 1.30 | 3854 | UIBoard | not reported |
| Upper mech (RT_UpCore) | 0xA4 | 2.11 | 41992 | RT52_DualCore | 0x08003000–0x0800EFFF, 48 KB |
| Lower mech (RT_DownCore) | 0xA6 | 2.11 | 42496 | RT23_CoreDn | 0x08003000–0x0800EFFF, 48 KB |
| Armrest keys (RT_ArmKey) | 0xAF | 1.00 | 44800 | RT8801A_QKEY_GD | 0x08003000–0x0800EFFF, 48 KB |
| Health sensor (RT_ECG) | 0xC4 | 1.02 | 50177 | JF_GD | 0x08004000–0x0800FFFF, 48 KB |

0xA2 (upper leg unit) did not answer. The mech boards are small motor controllers with generic
names, so the built-in program tables almost certainly sit in the main board's 224 KB.

**Vendor server: nothing for any of these.** Queried the way the vendor app would for each
board (product_model RT8801A, the board's name, type id and check code, check_version 1.01):
`data: null` every time.

**Asking a mech board for live status: it only acknowledges.** The vendor app only ever sends
individual boards the 0x5106 info query, the 0x6001 state query and update commands. On
2026-11-30, with the owner's go-ahead and the chair empty in standby, one empty 0x2001 was
addressed to the lower mech board (0xA6). It answered from 0xA6 with an empty 0xA001 (0 bytes),
where the main board answers the same request with its 128-byte status. The chair was
undisturbed. So the mech boards expose no status on this command; finding one that does
would mean guessing command numbers on a motor controller, which was not done. The code for
the request was removed again (commit b68822b has it).
