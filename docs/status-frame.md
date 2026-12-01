# RT8801A status frame (0x2001 / 0xA001), 128 bytes

What each byte means on the Infinity Ultra Imperial (Rongtai RT8801A), and how it was
verified. "Vendor" means the Rotai phone app's `StandardBleOrderConsumer` reads it that way;
"probe" means it was confirmed on the chair with `scripts/probes/track_probe.py` or the
airbag probe. Recordings from the probes are kept in `~/.config/imperial-chair/probes/`.

## Read this first: the body-scan trap

Selecting any technique or program right after power-on starts the TrueFit body scan. With
nobody in the chair a *manual* session never leaves that state: byte 27 & 7 stays 1, byte 6
stays 10, and both mechs plus the recline run the same scan choreography no matter what is
selected (techniques even read back as set). A built-in program does time out of the scan
(about 110 s) and then really runs.

So a probe of mech behaviour must first get past the scan: start a built-in program, wait for
byte 27 & 7 == 0 and byte 6 == 0, then switch to manual. `track_probe.py` does this. Probes
that skip it (the first three on 2026-11-30) only ever recorded the scan.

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
| 22 bits 1–3 | Upper speed (copy in 23 bits 2–4) | vendor + probe |
| 22 bits 4–6 | Lower knead-arm width position; cycles while the lower mech kneads, and follows the width key otherwise | probe |
| 22 bit 7, 23 bits 0–1 | Lower speed (copy in 23 bits 5–7) | vendor + probe |
| 44 bits 3–5 | **4D level**, 0–5. Follows the 4D key (0x2200+n) exactly; built-ins vary it live. Bytes 46 (level × 36) and 47 (level × 9) are scaled copies. | probe |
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

## Airbags

| Byte | Meaning | Source |
|---|---|---|
| 17 | Enabled zones: bits 1–2 shoulder+arm, 3 back, 4 hips, 5 calf/leg, 6 foot | vendor + probe |
| 68–71 | Live valves (1 = inflating): 71 & 0x03 or 70 & 0x09 shoulder/arm, 70 & 0xF0 back, 69 & 0x05 hips, 68 & 0x30 calf/leg, 68 & 0x03 foot | probe |
| 76–79 | Mirror of the valves, active-low; all zero in standby | probe |
| 116–118 | Per-zone pressure levels | vendor + probe |

Zone toggles (0x2501–0x2506) add to the enabled set and keep their own level; 0x250F clears
all. The Arm toggle (0x2502) does nothing on this chair.

## Rollers and heat

Bytes 34, 35, 37, 114, 115 (calf and foot rollers) and 40–42 (heat) follow the vendor
decoder. Bytes 34/35 change by themselves during sessions; they are program choreography,
not noise.

## Known non-signals

- Byte 28 >> 5 is what the vendor app calls "4D strength". On this chair byte 28 is the
  kneading-motor angle, so that reading is noise; the 4D level is byte 44 bits 3–5 (which the
  vendor app labels "3D strength").
- Byte 72 pulses (low nibble, then the high bits) every ~1.16 s in every mode, kneading
  included. It is a heartbeat, not a tap rhythm.
- Byte 73 bits 5 and 7 go low for seconds at a time only while the calf rollers run
  (byte 34 = 0x50); they belong to that mechanism.
- Byte 49 bits 0–1 take values 1 and 2 only while the upper mech travels on Whole track; they
  follow neither mech position nor the backrest. Undecoded (possibly leg extension).

## Percussion (tap / knock): searched for and not found

Tapping pulses with a pause about every second; knocking is continuous. Neither leaves a
trace in this frame, for either mech (track and settings probes, 2026-11-30):

- Per-bit toggle rates over all 128 bytes are the same for lower tap, lower knock and lower
  knead-on-Point, apart from the technique code (byte 19, manual mode only) and the kneading
  bytes. Upper tap versus upper knead shows the same.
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

- **Handing a built-in over to manual mode** (`scripts/probes/handoff_probe.py`). Manual mode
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

Measured with `scripts/probes/position_probe.py` and verified end to end with
`scripts/probes/steering_check.py` (2026-11-30). The logic lives in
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
a built-in started first; `steering_check.py` does that.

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
