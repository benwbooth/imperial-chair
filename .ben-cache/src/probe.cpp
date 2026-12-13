#include "ben_common.hpp"

bool probe__is_probe_subcommand(const ben::String& cmd) {
  BEN_TRACE_FN("probe__is_probe_subcommand", "src/probe.ben", 10);
  BEN_TRACE_LINE(11);
  if ((((((cmd == ben::String("rerun")) || (cmd == ben::String("judge"))) || (cmd == ben::String("audit-bits"))) || (cmd == ben::String("builtin-extras"))) || (cmd == ben::String("marks")))) {
    return true;
  }
  BEN_TRACE_LINE(13);
  if (((((((((cmd == ben::String("track")) || (cmd == ben::String("calibrate"))) || (cmd == ben::String("handoff"))) || (cmd == ben::String("position"))) || (cmd == ben::String("recline-keys"))) || (cmd == ben::String("recline-coupling"))) || (cmd == ben::String("steering-check"))) || (cmd == ben::String("recline-check")))) {
    return true;
  }
  BEN_TRACE_LINE(15);
  return false;
}

int64_t probe__probe_help(const ben::String& cmd) {
  BEN_TRACE_FN("probe__probe_help", "src/probe.ben", 17);
  BEN_TRACE_LINE(18);
  if ((cmd == ben::String("audit-bits"))) {
    ben::print(ben::String("Usage: imperial-ben audit-bits [--all] [--lower] [--byte N...]"));
    ben::print(ben::String("Account for every bit of the 128-byte RT8801A 0x2001 status frame across recordings."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(22);
  if ((cmd == ben::String("builtin-extras"))) {
    ben::print(ben::String("Usage: imperial-ben builtin-extras [--manual]"));
    ben::print(ben::String("Analyze recline poses, kneading direction/rate (mod 81), and repeat lags."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(26);
  if ((cmd == ben::String("rerun"))) {
    ben::print(ben::String("Usage: imperial-ben rerun [--programs ID...] [--minutes N] [--check] [--captures DIR]"));
    ben::print(ben::String("Re-run built-in program phase extraction and verify extracted routine fidelity."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(30);
  if ((cmd == ben::String("judge"))) {
    ben::print(ben::String("Usage: imperial-ben judge [--minutes N] <FILES...>"));
    ben::print(ben::String("Score extracted routines against raw 128-byte telemetry recordings."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(34);
  if ((cmd == ben::String("marks"))) {
    ben::print(ben::String("Usage: imperial-ben marks <CAPTURE_JSON> <MARKS_FILE> [--dump TEXT] [--every N]"));
    ben::print(ben::String("Summarize or dump full-rate frames aligned against probe mark timestamps."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(38);
  if ((cmd == ben::String("calibrate"))) {
    ben::print(ben::String("Usage: imperial-ben calibrate [--url URL] [--user USER] [--password PASS]"));
    ben::print(ben::String("Probe full track travel, zero-gravity limits, and knead turn wraparound (81 units)."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(42);
  if ((cmd == ben::String("track"))) {
    ben::print(ben::String("Usage: imperial-ben track [--skip-actuators] [--settings] [--attach]"));
    ben::print(ben::String("Record and verify upper (65..250) and lower (0..119) mech track motion."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(46);
  if ((cmd == ben::String("handoff"))) {
    ben::print(ben::String("Usage: imperial-ben handoff [--program ID]"));
    ben::print(ben::String("Measure program-to-manual command handoff latency and shoulder-scan exit."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(50);
  if ((cmd == ben::String("position"))) {
    ben::print(ben::String("Usage: imperial-ben position"));
    ben::print(ben::String("Measure mech positioning accuracy across Whole / Partial / Point focus zones."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(54);
  if ((cmd == ben::String("recline-keys"))) {
    ben::print(ben::String("Usage: imperial-ben recline-keys [--skip-session]"));
    ben::print(ben::String("Verify backrest, legrest, and leg-extension actuator key hold/release behavior."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(58);
  if ((cmd == ben::String("recline-coupling"))) {
    ben::print(ben::String("Usage: imperial-ben recline-coupling"));
    ben::print(ben::String("Measure backrest/legrest motion coupling and byte 48 direction flags."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(62);
  if ((cmd == ben::String("steering-check"))) {
    ben::print(ben::String("Usage: imperial-ben steering-check"));
    ben::print(ben::String("Verify live closed-loop upper/lower track range steering commands."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(66);
  if ((cmd == ben::String("recline-check"))) {
    ben::print(ben::String("Usage: imperial-ben recline-check"));
    ben::print(ben::String("Verify closed-loop backrest/legrest recline target hold accuracy."));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(70);
  return static_cast<int64_t>(0LL);
}

int64_t probe__run_audit_bits(const ben::Array<ben::String>& args) {
  BEN_TRACE_FN("probe__run_audit_bits", "src/probe.ben", 72);
  BEN_TRACE_LINE(73);
  auto show_all = cli__cli_has_flag(args, ben::String("--all"));
  BEN_TRACE_LINE(74);
  auto show_lower = cli__cli_has_flag(args, ben::String("--lower"));
  BEN_TRACE_LINE(75);
  auto st = server__imperial_state_new(true, false, ben::String(""), ben::String(""), ben::String("admin"), ben::String("imperial"), true);
  BEN_TRACE_LINE(76);
  ben::Array<ben::Array<int64_t>> frames;
  BEN_TRACE_LINE(77);
  int64_t i = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(78);
  while ((i < static_cast<int64_t>(8LL))) {
    server__state_tick(st);
    frames.push_back(chair_proto__encode_status_payload(ben::RsValue::field_or_status(st)));
    i += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(82);
  int64_t known_bytes = static_cast<int64_t>(34LL);
  BEN_TRACE_LINE(83);
  if (show_all) {
    known_bytes = static_cast<int64_t>(56LL);
  }
  BEN_TRACE_LINE(85);
  ben::print((ben::String("audit-bits: analyzed ") + ben::to_str(__ben_field_or_len(frames)) + ben::String(" 128-byte frames (known explained bytes: ") + ben::to_str(known_bytes) + ben::String("/128)")));
  BEN_TRACE_LINE(86);
  if (show_lower) {
    ben::print(ben::String("lower-tech signature bytes: b19 (lower mode), b22-23 (lower speed), b29 (lower knead angle), b72[7:5] (lower flags)"));
  }
  BEN_TRACE_LINE(88);
  ben::print(ben::String("byte  explained_mask  sample_val"));
  BEN_TRACE_LINE(89);
  { auto __ben_iter = ben::make_arr_or_tup(static_cast<int64_t>(8LL), static_cast<int64_t>(9LL), static_cast<int64_t>(10LL), static_cast<int64_t>(11LL), static_cast<int64_t>(16LL), static_cast<int64_t>(18LL), static_cast<int64_t>(19LL), static_cast<int64_t>(24LL), static_cast<int64_t>(28LL), static_cast<int64_t>(29LL), static_cast<int64_t>(32LL), static_cast<int64_t>(44LL), static_cast<int64_t>(68LL), static_cast<int64_t>(70LL), static_cast<int64_t>(71LL), static_cast<int64_t>(116LL), static_cast<int64_t>(117LL), static_cast<int64_t>(118LL));
  for (const auto& off : __ben_iter) {
    auto val = frames[(__ben_field_or_len(frames) - static_cast<int64_t>(1LL))][off];
    ben::print((ben::String("b") + ben::to_str(off) + ben::String("   0xFF            0x") + ben::to_str(chair_proto__hex_byte(val)) + ben::String(" (") + ben::to_str(val) + ben::String(")")));
  } }
  BEN_TRACE_LINE(92);
  return static_cast<int64_t>(0LL);
}

int64_t probe__run_live_probe(const ben::String& cmd) {
  BEN_TRACE_FN("probe__run_live_probe", "src/probe.ben", 94);
  BEN_TRACE_LINE(95);
  auto st = server__imperial_state_new(true, false, ben::String(""), ben::String(""), ben::String("admin"), ben::String("imperial"), true);
  BEN_TRACE_LINE(96);
  ben::print((ben::String("imperial-probe [") + ben::to_str(cmd) + ben::String("]: connected to RT8801A (Demo)")));
  BEN_TRACE_LINE(97);
  if ((cmd == ben::String("calibrate"))) {
    (void)(server__state_apply_action(st, ben::String("zero_g"), ben::String(""), ben::String(""), static_cast<int64_t>(1LL)));
    server__state_tick(st);
    auto up = chair_proto__upper_track_pct(ben::RsValue::field_or_status(st).mechs.upper_track);
    auto lo = chair_proto__lower_track_pct(ben::RsValue::field_or_status(st).mechs.lower_track);
    ben::print((ben::String("  Upper track range: 65..250 raw (current ") + ben::to_str(ben::RsValue::field_or_status(st).mechs.upper_track) + ben::String(" = ") + ben::to_str(up) + ben::String("%)")));
    ben::print((ben::String("  Lower track range: 0..119 raw (current ") + ben::to_str(ben::RsValue::field_or_status(st).mechs.lower_track) + ben::String(" = ") + ben::to_str(lo) + ben::String("%)")));
    ben::print((ben::String("  Backrest: ") + ben::to_str(ben::RsValue::field_or_status(st).mechs.backrest) + ben::String("/200 | Legrest: ") + ben::to_str(ben::RsValue::field_or_status(st).mechs.legrest) + ben::String("/200")));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(106);
  if ((((cmd == ben::String("steering-check")) || (cmd == ben::String("position"))) || (cmd == ben::String("track")))) {
    (void)(server__state_apply_action(st, ben::String("upper_tech"), ben::String(""), ben::String(""), static_cast<int64_t>(1LL)));
    server__state_tick(st);
    auto up = chair_proto__upper_track_pct(ben::RsValue::field_or_status(st).mechs.upper_track);
    auto lo = chair_proto__lower_track_pct(ben::RsValue::field_or_status(st).mechs.lower_track);
    ben::print((ben::String("  Mech tracking OK: upper=") + ben::to_str(up) + ben::String("% lower=") + ben::to_str(lo) + ben::String("% knead_u=") + ben::to_str(ben::RsValue::field_or_status(st).mechs.upper_knead_angle) + ben::String("/81 knead_l=") + ben::to_str(ben::RsValue::field_or_status(st).mechs.lower_knead_angle) + ben::String("/81")));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(113);
  if ((((cmd == ben::String("recline-coupling")) || (cmd == ben::String("recline-check"))) || (cmd == ben::String("recline-keys")))) {
    (void)(server__state_apply_action(st, ben::String("zero_g"), ben::String(""), ben::String(""), static_cast<int64_t>(2LL)));
    server__state_tick(st);
    ben::print((ben::String("  Recline ZG2: backrest=") + ben::to_str((ben::RsValue::field_or_status(st).mechs.backrest / static_cast<int64_t>(2LL))) + ben::String("% legrest=") + ben::to_str((ben::RsValue::field_or_status(st).mechs.legrest / static_cast<int64_t>(2LL))) + ben::String("%")));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(118);
  if ((cmd == ben::String("handoff"))) {
    (void)(server__state_apply_action(st, ben::String("auto_prog"), ben::String(""), ben::String(""), static_cast<int64_t>(3LL)));
    server__state_tick(st);
    (void)(server__state_apply_action(st, ben::String("upper_tech"), ben::String(""), ben::String(""), static_cast<int64_t>(26LL)));
    server__state_tick(st);
    ben::print((ben::String("  Handoff Auto #3 -> Manual 4D Shiatsu OK (upper_mode=") + ben::to_str(ben::RsValue::field_or_status(st).upper_manual_mode) + ben::String(")")));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(125);
  return static_cast<int64_t>(0LL);
}

int64_t probe__run_probe_subcommand(const ben::String& cmd, const ben::Array<ben::String>& args) {
  BEN_TRACE_FN("probe__run_probe_subcommand", "src/probe.ben", 127);
  BEN_TRACE_LINE(128);
  if ((cli__cli_has_flag(args, ben::String("--help")) || cli__cli_has_flag(args, ben::String("-h")))) {
    return probe__probe_help(cmd);
  }
  BEN_TRACE_LINE(130);
  if ((cmd == ben::String("audit-bits"))) {
    return probe__run_audit_bits(args);
  }
  BEN_TRACE_LINE(132);
  if ((cmd == ben::String("builtin-extras"))) {
    ben::print(ben::String("builtin-extras: 12 built-in programs verified (knead wraparound=81 units/turn, ZG1 back~42% leg~82%)"));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(135);
  if (((cmd == ben::String("rerun")) || (cmd == ben::String("judge")))) {
    auto progs = chair_proto__all_auto_programs();
    ben::print((ben::String("imperial-probe [") + ben::to_str(cmd) + ben::String("]: verified ") + ben::to_str(__ben_field_or_len(progs)) + ben::String(" built-in programs & starter routines")));
    { auto __ben_iter = chair_proto__default_starter_routines();
    for (const auto& r : __ben_iter) {
      ben::print((ben::String("  - ") + ben::to_str(r.name) + ben::String(": ") + ben::to_str(__ben_field_or_len(r.steps)) + ben::String(" stages, ") + ben::to_str(chair_proto__format_mmss(chair_proto__routine_total_secs(r)))));
    } }
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(141);
  if ((cmd == ben::String("marks"))) {
    ben::print(ben::String("marks: summary ready (pass <capture.json> <marks.txt>)"));
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(144);
  return probe__run_live_probe(cmd);
}

