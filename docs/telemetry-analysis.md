# Telemetry-derived routines, 2026-11-29

The completed batch contains 11 standard programs and Demo. All stored frames pass the existing powered-on, unpaused, running-state and shoulder-scan filters. These are editable approximations, not firmware program exports or exact reproductions of the original choreography. Original built-in routines and earlier saved routines are preserved.

## Decoder corrections

The locally decompiled Rongtai `StandardBleOrderConsumer.java` reads byte 18 as the skill value and byte 19 as the lower manual value. The runtime command table already used by this project selects upper skills with `0x2040 + value` and lower skills with `0x2080 + value`. The old converter incorrectly treated those values as consecutive Rust enum positions. Values observed in this batch are 1 (Knead), 3 (Tap), 4 (Knock), 5 (Sync), 7 (Knead & Rub), 10 (Shiatsu), and 11 (Bone Relax). No 4D Shiatsu (26), Tuina (14), or variable tapping (25) was observed.

Only the upper speed and 4D depth are used for upper controls; taking the maximum of independent upper/lower speeds or 3D/4D depth could increase pressure or speed beyond the corresponding recorded setting. Per-zone air pressure is no longer promoted to global air strength.

Stage time is computed from timestamp differences, capped at 15 seconds per sample to avoid extrapolating through long gaps. The final sample has a 600ms tail. Cumulative rounding preserves the resulting total to the nearest second. The previous 600ms minimum per frame inflated dense telemetry, and rounding every stage to a minute changed totals further. Captures are debounced (under 12s) and reduced to at most 16 stages, so brief techniques can disappear. There is no automatic extension to 30 minutes; use the existing proportional duration editor if desired.

## Fidelity limits

- Lower mode is zero throughout this batch. This means no lower technique command can be inferred; the generated stage leaves it unchanged, rather than substituting kneading.
- The editable stage model cannot reproduce track positions, separate lower speed or focus, 3D depth, per-zone air valve choreography, or hidden firmware behaviors. Track percentages in titles are observations only. Invalid values above 100 are not displayed.
- The global air setting is zero throughout these captures even while the firmware reports air mode bits. Generated routines therefore do not reproduce that airbag activity.
- Unknown upper skills use one native-program stage for the whole recording, rather than restarting the program for every detected phase. Scan-only recordings produce no routine.
- Native stage command delivery and physical movement add runtime overhead. Generated durations describe captured massage time; physical replay equivalence has not been tested.
- Each capture has its own routine ID. Conversion never changes a built-in routine. No firmware writes or new BLE opcodes were introduced.

## Capture inventory

The source JSON files remain in the private application data directory. Hashes bind this analysis to the exact input files; only derived editable routines are checked into this repository.

| Program | Samples / stored frames | Capture seconds | Generated seconds | Stages | Source SHA-256 |
|---|---:|---:|---:|---:|---|
| Morning | 2992 / 1205 | 1795 | 1792 | 16 | `c72b1eff8f426a58c26695865b5eaaffb898da06aea57be09e07528943caa38b` |
| Breathe | 2993 / 1915 | 1795 | 1796 | 12 | `21a350b2ef8dea142577ccee1267d51ae902cd2ed07c7c89171a4a9a467b182e` |
| Neck & Shoulder | 2993 / 2027 | 1795 | 1793 | 11 | `ea26d61f19ae578764465261274803a2e8e2d162dbda8f9fe8f982492898383c` |
| Extension | 2994 / 1645 | 1796 | 1796 | 16 | `09ff76e38cd9ebd1a378780788be8608f88c9c4ca0bfa91152536d181a8e2485` |
| Mid-day | 2994 / 1623 | 1796 | 1796 | 16 | `3039016a2ceb1e7fea76e9806f1cdbd9df7776934ce629e3643946481e5f6d06` |
| Vigor | 2994 / 966 | 1796 | 1796 | 16 | `0a326df2a06deb0665bfc65ac32f6917f50ee63c1b6834fa754286db46a8517c` |
| Back & Spine | 2993 / 1484 | 1795 | 1795 | 16 | `ec9ca0f05815e6d836476b6c0afae21c8b9920efe886e422515f59412984f64f` |
| Post Workout | 2993 / 1120 | 1795 | 1795 | 16 | `23ceb14adb8dd06f47339f7a0f23d7f5396f4eda272dab1ae9f9785746af2133` |
| Night | 2991 / 1568 | 1795 | 1794 | 16 | `9fc7c7a523448c1cf2a8bdbd949cf9c253ddc519bd4ad0b7186918000c96072d` |
| Rest & Restore | 2992 / 1728 | 1795 | 1793 | 16 | `4402c385d507499a2422889bed3094d80d914be3c6927233ff65346c6d651483` |
| Waist & Glutes | 2995 / 1397 | 1796 | 1796 | 16 | `20e399230047e06d86959a9f47a416775cc564f22c28517cfd8fe2ca85136dd0` |
| Demo | 807 / 104 | 484 | 482 | 1 | `d352ea9f6121634e81d056e79650eda50fd17af10d4f59bf1fa1834ccda5c739` |

## Reproduction

```sh
nix develop -c cargo test --workspace --exclude imperial-web
nix develop -c cargo run -q -p imperial-protocol --example export_captures -- \
  /home/ben/.config/imperial-chair/captures/*.json > /tmp/telemetry-routines.json
```

`export_captures` reads logs and emits JSON only. It does not connect to the chair or update application storage. `telemetry-routines.json` is the reviewed export for this batch. Import through the authenticated SaveRoutine API or use the capture UI's transform action on the updated server. Neither action starts a routine.

## Verification and deployment

All 17 protocol/server tests passed. The existing devloop deployment built the updated server and web frontend and confirmed the container runs that build. The authenticated HTTPS snapshot confirmed all 12 new Telemetry routines exactly match the reviewed export, all 26 previously saved routines are unchanged, Bluetooth is connected, and no error is reported. Neither a routine nor a capture was started during verification. The pre-import routines file was backed up under the private application data directory. Physical replay of these generated copies remains unverified.

## Offline review of saved copies

Run `python3 scripts/audit_telemetry.py ~/.config/imperial-chair` from the
repository root. The script only reads files. It checks the 12 reviewed IDs
against the inventory and the local saved routines, ignoring later captures.
It recomputes historical stage totals from the stored frame timestamps and
checks frame sizes, active states, counts and saved durations.

Exit code 0 means the reviewed hashes and saved routines match. Code 2
flags differences such as reserialized capture files, missing backlinks or
edited stages. Code 1 signals an audit error such as a duplicate routine ID
or a duration mismatch. Review changes before considering a new conversion.
Matching timing alone cannot establish that every sample was recorded or
that the chair would reproduce the original motion.

Run `python3 -B scripts/test_audit_telemetry.py` for synthetic offline tests.
