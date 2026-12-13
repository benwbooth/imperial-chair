#include "ben_common.hpp"

ben::String chair_proto__proto_service_uuid() {
  BEN_TRACE_FN("chair_proto__proto_service_uuid", "src/chair_proto.ben", 6);
  BEN_TRACE_LINE(7);
  return ben::String("0000fff0-0000-1000-8000-00805f9b34fb");
}

ben::String chair_proto__proto_write_char_uuid() {
  BEN_TRACE_FN("chair_proto__proto_write_char_uuid", "src/chair_proto.ben", 9);
  BEN_TRACE_LINE(10);
  return ben::String("0000fff1-0000-1000-8000-00805f9b34fb");
}

ben::String chair_proto__proto_notify_char_uuid() {
  BEN_TRACE_FN("chair_proto__proto_notify_char_uuid", "src/chair_proto.ben", 12);
  BEN_TRACE_LINE(13);
  return ben::String("0734594a-a8e7-4b1a-a6b1-cd5243059a57");
}

ben::String chair_proto__proto_forbidden_ota_uuid() {
  BEN_TRACE_FN("chair_proto__proto_forbidden_ota_uuid", "src/chair_proto.ben", 15);
  BEN_TRACE_LINE(16);
  return ben::String("0000ae00-0000-1000-8000-00805f9b34fb");
}

int64_t chair_proto__crc16_ccitt_false(const ben::Array<int64_t>& bytes) {
  BEN_TRACE_FN("chair_proto__crc16_ccitt_false", "src/chair_proto.ben", 18);
  BEN_TRACE_LINE(19);
  int64_t crc = static_cast<int64_t>(0xFFFFLL);
  BEN_TRACE_LINE(20);
  { auto __ben_iter = bytes;
  for (const auto& b : __ben_iter) {
    int64_t i = static_cast<int64_t>(0LL);
    while ((i < static_cast<int64_t>(8LL))) {
      auto bit = (((b >> (static_cast<int64_t>(7LL) - i)) & static_cast<int64_t>(1LL)) == static_cast<int64_t>(1LL));
      auto c15 = (((crc >> static_cast<int64_t>(15LL)) & static_cast<int64_t>(1LL)) == static_cast<int64_t>(1LL));
      crc = ((crc << static_cast<int64_t>(1LL)) & static_cast<int64_t>(0xFFFFLL));
      if (((bit && (!c15)) || ((!bit) && c15))) {
        crc = ((crc ^ static_cast<int64_t>(0x1021LL)) & static_cast<int64_t>(0xFFFFLL));
      }
      i += static_cast<int64_t>(1LL);
    }
  } }
  BEN_TRACE_LINE(29);
  return crc;
}

bool chair_proto__is_warranty_safe_cmd(int64_t cmd_hi, int64_t cmd_lo) {
  BEN_TRACE_FN("chair_proto__is_warranty_safe_cmd", "src/chair_proto.ben", 31);
  BEN_TRACE_LINE(32);
  if (((cmd_hi == static_cast<int64_t>(0x20LL)) && (cmd_lo == static_cast<int64_t>(0x01LL)))) {
    return true;
  }
  BEN_TRACE_LINE(34);
  if (((cmd_hi == static_cast<int64_t>(0x20LL)) && (cmd_lo == static_cast<int64_t>(0x03LL)))) {
    return true;
  }
  BEN_TRACE_LINE(36);
  if (((cmd_hi == static_cast<int64_t>(0x51LL)) && (cmd_lo == static_cast<int64_t>(0x06LL)))) {
    return true;
  }
  BEN_TRACE_LINE(38);
  return false;
}

ben::Array<int64_t> chair_proto__build_frame(int64_t target, int64_t seq_in, int64_t cmd_hi, int64_t cmd_lo, const ben::Array<int64_t>& payload) {
  BEN_TRACE_FN("chair_proto__build_frame", "src/chair_proto.ben", 40);
  BEN_TRACE_LINE(41);
  if ((!chair_proto__is_warranty_safe_cmd(cmd_hi, cmd_lo))) {
    return {};
  }
  BEN_TRACE_LINE(43);
  auto seq = seq_in;
  BEN_TRACE_LINE(44);
  if ((seq <= static_cast<int64_t>(0LL))) {
    seq = static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(46);
  auto plen = __ben_field_or_len(payload);
  BEN_TRACE_LINE(47);
  ben::Array<int64_t> buf = ben::make_arr_or_tup(static_cast<int64_t>(0x55LL), static_cast<int64_t>(0xAALL), (target & static_cast<int64_t>(0xFFLL)), static_cast<int64_t>(0x03LL), (seq & static_cast<int64_t>(0xFFLL)), (cmd_lo & static_cast<int64_t>(0xFFLL)), (cmd_hi & static_cast<int64_t>(0xFFLL)), (plen & static_cast<int64_t>(0xFFLL)), ((plen >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(48);
  { auto __ben_iter = payload;
  for (const auto& b : __ben_iter) {
    buf.push_back((b & static_cast<int64_t>(0xFFLL)));
  } }
  BEN_TRACE_LINE(50);
  auto crc = chair_proto__crc16_ccitt_false(buf);
  BEN_TRACE_LINE(51);
  buf.push_back((crc & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(52);
  buf.push_back(((crc >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(53);
  return buf;
}

ben::Array<int64_t> chair_proto__build_status_poll(int64_t seq) {
  BEN_TRACE_FN("chair_proto__build_status_poll", "src/chair_proto.ben", 55);
  BEN_TRACE_LINE(56);
  return chair_proto__build_frame(static_cast<int64_t>(0x01LL), seq, static_cast<int64_t>(0x20LL), static_cast<int64_t>(0x01LL), {});
}

ben::Array<int64_t> chair_proto__build_version_query(int64_t seq) {
  BEN_TRACE_FN("chair_proto__build_version_query", "src/chair_proto.ben", 58);
  BEN_TRACE_LINE(59);
  return chair_proto__build_frame(static_cast<int64_t>(0x01LL), seq, static_cast<int64_t>(0x20LL), static_cast<int64_t>(0x03LL), {});
}

ben::Array<int64_t> chair_proto__build_base_info_query(int64_t seq) {
  BEN_TRACE_FN("chair_proto__build_base_info_query", "src/chair_proto.ben", 61);
  BEN_TRACE_LINE(62);
  return chair_proto__build_frame(static_cast<int64_t>(0x01LL), seq, static_cast<int64_t>(0x51LL), static_cast<int64_t>(0x06LL), {});
}

ben::Array<int64_t> chair_proto__build_key_command(int64_t seq, int64_t key_code) {
  BEN_TRACE_FN("chair_proto__build_key_command", "src/chair_proto.ben", 64);
  BEN_TRACE_LINE(65);
  return chair_proto__build_frame(static_cast<int64_t>(0x01LL), seq, static_cast<int64_t>(0x20LL), static_cast<int64_t>(0x01LL), ben::make_arr_or_tup((key_code & static_cast<int64_t>(0xFFLL)), ((key_code >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(0xFFLL))));
}

ben::String chair_proto__hex_byte(int64_t b) {
  BEN_TRACE_FN("chair_proto__hex_byte", "src/chair_proto.ben", 67);
  BEN_TRACE_LINE(68);
  auto digits = ben::String("0123456789ABCDEF");
  BEN_TRACE_LINE(69);
  auto hi = ((b >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(15LL));
  BEN_TRACE_LINE(70);
  auto lo = (b & static_cast<int64_t>(15LL));
  BEN_TRACE_LINE(71);
  return (ben::to_str(ben::ben_slice(digits, hi, (hi + static_cast<int64_t>(1LL)))) + ben::to_str(ben::ben_slice(digits, lo, (lo + static_cast<int64_t>(1LL)))));
}

ben::String chair_proto__bytes_to_hex(const ben::Array<int64_t>& bytes) {
  BEN_TRACE_FN("chair_proto__bytes_to_hex", "src/chair_proto.ben", 73);
  BEN_TRACE_LINE(74);
  ben::Array<ben::String> parts;
  BEN_TRACE_LINE(75);
  { auto __ben_iter = bytes;
  for (const auto& b : __ben_iter) {
    parts.push_back(chair_proto__hex_byte(b));
  } }
  BEN_TRACE_LINE(77);
  return string__join(parts, ben::String(" "));
}

ben::String chair_proto__bytes_to_hex_compact(const ben::Array<int64_t>& bytes) {
  BEN_TRACE_FN("chair_proto__bytes_to_hex_compact", "src/chair_proto.ben", 79);
  BEN_TRACE_LINE(80);
  auto out = ben::String("");
  BEN_TRACE_LINE(81);
  { auto __ben_iter = bytes;
  for (const auto& b : __ben_iter) {
    out += chair_proto__hex_byte(b);
  } }
  BEN_TRACE_LINE(83);
  return out;
}

ben::String chair_proto__format_mmss(int64_t secs) {
  BEN_TRACE_FN("chair_proto__format_mmss", "src/chair_proto.ben", 85);
  BEN_TRACE_LINE(86);
  auto s = secs;
  BEN_TRACE_LINE(87);
  if ((s < static_cast<int64_t>(0LL))) {
    s = static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(89);
  auto m = (s / static_cast<int64_t>(60LL));
  BEN_TRACE_LINE(90);
  auto rem = (s % static_cast<int64_t>(60LL));
  BEN_TRACE_LINE(91);
  auto ms = ben::to_str(m);
  BEN_TRACE_LINE(92);
  if ((m < static_cast<int64_t>(10LL))) {
    ms = (ben::String("0") + ben::to_str(m));
  }
  BEN_TRACE_LINE(94);
  auto rs = ben::to_str(rem);
  BEN_TRACE_LINE(95);
  if ((rem < static_cast<int64_t>(10LL))) {
    rs = (ben::String("0") + ben::to_str(rem));
  }
  BEN_TRACE_LINE(97);
  return (ben::to_str(ms) + ben::String(":") + ben::to_str(rs));
}

ben::Array<AutoProgramMeta> chair_proto__all_auto_programs() {
  BEN_TRACE_FN("chair_proto__all_auto_programs", "src/chair_proto.ben", 110);
  BEN_TRACE_LINE(111);
  return ben::make_arr_or_tup(AutoProgramMeta{static_cast<int64_t>(1LL), ben::String("Morning"), ben::String("Thai-inspired grab, hold & stretch to energize stiff muscles"), ben::String("Energize"), ben::String("Full Body · Spine, Shoulders & Hips"), ben::String("Thai Stretch, Kneading & Airbag Hold"), ben::String("Moderate-Firm"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2010LL)}, AutoProgramMeta{static_cast<int64_t>(2LL), ben::String("Breathe"), ben::String("Rhythmic relaxation to clear the mind and improve circulation"), ben::String("Relax"), ben::String("Upper Back, Chest & Full Body"), ben::String("Rhythmic Kneading, Gentle Airbags & Decompression"), ben::String("Gentle-Moderate"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2011LL)}, AutoProgramMeta{static_cast<int64_t>(3LL), ben::String("Neck & Shoulder"), ben::String("Targeted kneading & pressing for upper back and neck tension"), ben::String("Targeted"), ben::String("Cervical Neck, Upper Traps & Shoulder Blades"), ben::String("Deep Kneading, Shiatsu Pressing & Shoulder Airbags"), ben::String("Firm-Deep"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2012LL)}, AutoProgramMeta{static_cast<int64_t>(4LL), ben::String("Extension"), ben::String("Full-body airbag compression stretch with dual-mech activation"), ben::String("Stretch"), ben::String("Full Spine, Shoulders, Hips & Legs"), ben::String("Anchored Airbag Traction, Recline Stretch & Dual-Mech Push"), ben::String("Firm"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2013LL)}, AutoProgramMeta{static_cast<int64_t>(5LL), ben::String("Mid-day"), ben::String("Revitalizing full-body kneading for a midday reset"), ben::String("Energize"), ben::String("Full Back, Shoulders & Legs"), ben::String("Brisk Kneading, Tapping & Circulation Airbags"), ben::String("Moderate"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2014LL)}, AutoProgramMeta{static_cast<int64_t>(6LL), ben::String("Vigor"), ben::String("Deep, penetrating intensity for post-activity recovery"), ben::String("Deep"), ben::String("Full Spine, Upper Back, Lumbar & Glutes"), ben::String("Deep 4D Shiatsu, Heavy Knead+Tap & Strong Airbags"), ben::String("Intense / Deep Tissue"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2015LL)}, AutoProgramMeta{static_cast<int64_t>(7LL), ben::String("Back & Spine"), ben::String("Lumbar & spinal focus to loosen rigid back muscles"), ben::String("Targeted"), ben::String("Thoracic Spine, Lower Back & Lumbar"), ben::String("Paraspinal Shiatsu, Deep Kneading & Spinal Decompression"), ben::String("Firm-Deep"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2016LL)}, AutoProgramMeta{static_cast<int64_t>(8LL), ben::String("Post Workout"), ben::String("Varying intensities to boost circulation and reduce recovery time"), ben::String("Deep"), ben::String("Full Body · Back, Glutes, Calves & Feet"), ben::String("Alternating Deep Knead, Percussion & Calf/Foot Reflexology"), ben::String("Firm-Intense"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2017LL)}, AutoProgramMeta{static_cast<int64_t>(9LL), ben::String("Night"), ben::String("Mild progression of movements to prepare for restful sleep"), ben::String("Relax"), ben::String("Full Back, Shoulders & Calves"), ben::String("Slow Gentle Kneading, Swaying & Soft Compression"), ben::String("Gentle"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2018LL)}, AutoProgramMeta{static_cast<int64_t>(10LL), ben::String("Rest & Restore"), ben::String("Lowest-intensity gentle kneading on back, waist, and hips"), ben::String("Relax"), ben::String("Back, Waist & Hips"), ben::String("Light Continuous Kneading & Soft Airbags"), ben::String("Very Gentle"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2019LL)}, AutoProgramMeta{static_cast<int64_t>(11LL), ben::String("Waist & Glutes"), ben::String("Hip mobility & lower-back relief via targeted airbag & roller work"), ben::String("Targeted"), ben::String("Lower Back, Waist, Hips & Glutes"), ben::String("Lower-Mech Glute Knead/Sync & Hip Airbag Compression"), ben::String("Firm-Deep"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x201ALL)}, AutoProgramMeta{static_cast<int64_t>(199LL), ben::String("Demo"), ben::String("8-minute quick tour of techniques and chair movements"), ben::String("Demo"), ben::String("Full Body Tour"), ben::String("Mixed Techniques, Airbags & Zero-G Recline"), ben::String("Moderate"), static_cast<int64_t>(8LL), static_cast<int64_t>(0x201BLL)});
}

AutoProgramMeta chair_proto__auto_program_by_id(int64_t pid) {
  BEN_TRACE_FN("chair_proto__auto_program_by_id", "src/chair_proto.ben", 126);
  BEN_TRACE_LINE(127);
  { auto __ben_iter = chair_proto__all_auto_programs();
  for (const auto& p : __ben_iter) {
    if ((p.id == pid)) {
      return p;
    }
  } }
  BEN_TRACE_LINE(130);
  return AutoProgramMeta{pid, (ben::String("Auto #") + ben::to_str(pid)), ben::String("Built-in firmware preset"), ben::String("Auto"), ben::String("Full Body"), ben::String("Adaptive"), ben::String("Moderate"), static_cast<int64_t>(30LL), static_cast<int64_t>(0x2010LL)};
}

ben::String chair_proto__auto_program_display_name(int64_t pid) {
  BEN_TRACE_FN("chair_proto__auto_program_display_name", "src/chair_proto.ben", 132);
  BEN_TRACE_LINE(133);
  if ((pid <= static_cast<int64_t>(0LL))) {
    return ben::String("None");
  }
  BEN_TRACE_LINE(135);
  auto p = chair_proto__auto_program_by_id(pid);
  BEN_TRACE_LINE(136);
  return p.name;
}

ben::Array<TechMeta> chair_proto__all_upper_techniques() {
  BEN_TRACE_FN("chair_proto__all_upper_techniques", "src/chair_proto.ben", 144);
  BEN_TRACE_LINE(145);
  return ben::make_arr_or_tup(TechMeta{static_cast<int64_t>(1LL), ben::String("knead"), ben::String("Knead"), static_cast<int64_t>(0x2041LL)}, TechMeta{static_cast<int64_t>(3LL), ben::String("tap"), ben::String("Tap"), static_cast<int64_t>(0x2043LL)}, TechMeta{static_cast<int64_t>(4LL), ben::String("knock"), ben::String("Knock"), static_cast<int64_t>(0x2044LL)}, TechMeta{static_cast<int64_t>(10LL), ben::String("shiatsu"), ben::String("Shiatsu"), static_cast<int64_t>(0x204ALL)}, TechMeta{static_cast<int64_t>(5LL), ben::String("sync"), ben::String("Sync"), static_cast<int64_t>(0x2045LL)}, TechMeta{static_cast<int64_t>(26LL), ben::String("shiatsu_4d"), ben::String("4D Shiatsu"), static_cast<int64_t>(0x205ALL)}, TechMeta{static_cast<int64_t>(2LL), ben::String("knead_reverse"), ben::String("Rev. Knead"), static_cast<int64_t>(0x2042LL)}, TechMeta{static_cast<int64_t>(7LL), ben::String("knead_rub"), ben::String("Rub Knead"), static_cast<int64_t>(0x2047LL)}, TechMeta{static_cast<int64_t>(13LL), ben::String("tapping_rhythm"), ben::String("Rhythm Tap"), static_cast<int64_t>(0x204DLL)}, TechMeta{static_cast<int64_t>(25LL), ben::String("tapping_variable"), ben::String("Var. Tap"), static_cast<int64_t>(0x2059LL)}, TechMeta{static_cast<int64_t>(14LL), ben::String("tuina"), ben::String("Tuina"), static_cast<int64_t>(0x204ELL)}, TechMeta{static_cast<int64_t>(11LL), ben::String("bone_relax"), ben::String("Decompress"), static_cast<int64_t>(0x204BLL)});
}

ben::Array<TechMeta> chair_proto__all_lower_techniques() {
  BEN_TRACE_FN("chair_proto__all_lower_techniques", "src/chair_proto.ben", 160);
  BEN_TRACE_LINE(161);
  return ben::make_arr_or_tup(TechMeta{static_cast<int64_t>(1LL), ben::String("knead"), ben::String("Lower Knead"), static_cast<int64_t>(0x2081LL)}, TechMeta{static_cast<int64_t>(3LL), ben::String("tap"), ben::String("Lower Tap"), static_cast<int64_t>(0x2083LL)}, TechMeta{static_cast<int64_t>(4LL), ben::String("knock"), ben::String("Lower Knock"), static_cast<int64_t>(0x2084LL)}, TechMeta{static_cast<int64_t>(5LL), ben::String("sync"), ben::String("Lower Sync"), static_cast<int64_t>(0x2085LL)});
}

ben::String chair_proto__upper_technique_label(int64_t code) {
  BEN_TRACE_FN("chair_proto__upper_technique_label", "src/chair_proto.ben", 168);
  BEN_TRACE_LINE(169);
  { auto __ben_iter = chair_proto__all_upper_techniques();
  for (const auto& t : __ben_iter) {
    if ((t.code == code)) {
      return t.label;
    }
  } }
  BEN_TRACE_LINE(172);
  return ben::String("Off");
}

ben::String chair_proto__lower_technique_label(int64_t code) {
  BEN_TRACE_FN("chair_proto__lower_technique_label", "src/chair_proto.ben", 174);
  BEN_TRACE_LINE(175);
  { auto __ben_iter = chair_proto__all_lower_techniques();
  for (const auto& t : __ben_iter) {
    if ((t.code == code)) {
      return t.label;
    }
  } }
  BEN_TRACE_LINE(178);
  return ben::String("Off");
}

PinchSensors chair_proto__pinch_default() {
  BEN_TRACE_FN("chair_proto__pinch_default", "src/chair_proto.ben", 198);
  BEN_TRACE_LINE(199);
  return PinchSensors{false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false};
}

bool chair_proto__pinch_any_triggered(const PinchSensors& p) {
  BEN_TRACE_FN("chair_proto__pinch_any_triggered", "src/chair_proto.ben", 206);
  BEN_TRACE_LINE(207);
  return (((((((((((((((p.back || p.cabinet) || p.left_hand) || p.right_hand) || p.left_leg_angle) || p.right_leg_angle) || p.leg_side) || p.crotch) || p.leg_summary) || p.foot_bottom) || p.leg_back) || p.leg_left_down) || p.leg_left_up) || p.leg_right_down) || p.leg_right_up) || p.leg_mid);
}

ben::Array<ben::String> chair_proto__pinch_sensor_names() {
  BEN_TRACE_FN("chair_proto__pinch_sensor_names", "src/chair_proto.ben", 209);
  BEN_TRACE_LINE(210);
  return ben::make_arr_or_tup(ben::String("Back"), ben::String("Cabinet"), ben::String("Left Arm"), ben::String("Right Arm"), ben::String("L Leg Angle"), ben::String("R Leg Angle"), ben::String("Leg Side"), ben::String("Seat/Crotch"), ben::String("Leg Total"), ben::String("Foot Bottom"), ben::String("Leg Rear"), ben::String("Leg L-Down"), ben::String("Leg L-Up"), ben::String("Leg R-Down"), ben::String("Leg R-Up"), ben::String("Leg Mid"));
}

ben::Array<bool> chair_proto__pinch_sensor_flags(const PinchSensors& p) {
  BEN_TRACE_FN("chair_proto__pinch_sensor_flags", "src/chair_proto.ben", 212);
  BEN_TRACE_LINE(213);
  return ben::make_arr_or_tup(p.back, p.cabinet, p.left_hand, p.right_hand, p.left_leg_angle, p.right_leg_angle, p.leg_side, p.crotch, p.leg_summary, p.foot_bottom, p.leg_back, p.leg_left_down, p.leg_left_up, p.leg_right_down, p.leg_right_up, p.leg_mid);
}

LiveAirbags chair_proto__live_airbags_default() {
  BEN_TRACE_FN("chair_proto__live_airbags_default", "src/chair_proto.ben", 222);
  BEN_TRACE_LINE(223);
  return LiveAirbags{false, false, false, false, false};
}

bool chair_proto__live_airbags_any(const LiveAirbags& a) {
  BEN_TRACE_FN("chair_proto__live_airbags_any", "src/chair_proto.ben", 225);
  BEN_TRACE_LINE(226);
  return ((((a.shoulder || a.back) || a.hips) || a.calf_leg) || a.foot);
}

LiveMechs chair_proto__live_mechs_default() {
  BEN_TRACE_FN("chair_proto__live_mechs_default", "src/chair_proto.ben", 241);
  BEN_TRACE_LINE(242);
  return LiveMechs{static_cast<int64_t>(110LL), static_cast<int64_t>(45LL), static_cast<int64_t>(12LL), static_cast<int64_t>(28LL), static_cast<int64_t>(70LL), static_cast<int64_t>(180LL), false, false, false, false, false};
}

int64_t chair_proto__upper_track_pct(int64_t raw) {
  BEN_TRACE_FN("chair_proto__upper_track_pct", "src/chair_proto.ben", 251);
  BEN_TRACE_LINE(252);
  auto v = raw;
  BEN_TRACE_LINE(253);
  if ((v < static_cast<int64_t>(65LL))) {
    v = static_cast<int64_t>(65LL);
  }
  BEN_TRACE_LINE(255);
  if ((v > static_cast<int64_t>(250LL))) {
    v = static_cast<int64_t>(250LL);
  }
  BEN_TRACE_LINE(257);
  auto span = (static_cast<int64_t>(250LL) - static_cast<int64_t>(65LL));
  BEN_TRACE_LINE(258);
  return ((((v - static_cast<int64_t>(65LL)) * static_cast<int64_t>(100LL)) + (span / static_cast<int64_t>(2LL))) / span);
}

int64_t chair_proto__lower_track_pct(int64_t raw) {
  BEN_TRACE_FN("chair_proto__lower_track_pct", "src/chair_proto.ben", 260);
  BEN_TRACE_LINE(261);
  auto v = raw;
  BEN_TRACE_LINE(262);
  if ((v < static_cast<int64_t>(0LL))) {
    v = static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(264);
  if ((v > static_cast<int64_t>(119LL))) {
    v = static_cast<int64_t>(119LL);
  }
  BEN_TRACE_LINE(266);
  return (((v * static_cast<int64_t>(100LL)) + static_cast<int64_t>(59LL)) / static_cast<int64_t>(119LL));
}

ChairStatus chair_proto__chair_status_default() {
  BEN_TRACE_FN("chair_proto__chair_status_default", "src/chair_proto.ben", 313);
  BEN_TRACE_LINE(314);
  return ChairStatus{static_cast<int64_t>(2LL), true, false, static_cast<int64_t>(1580LL), static_cast<int64_t>(220LL), static_cast<int64_t>(0LL), static_cast<int64_t>(38LL), static_cast<int64_t>(3LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(1LL), false, true, static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), true, false, false, true, true, static_cast<int64_t>(4LL), static_cast<int64_t>(3LL), static_cast<int64_t>(0LL), chair_proto__pinch_default(), LiveAirbags{true, false, true, false, false}, chair_proto__live_mechs_default()};
}

int64_t chair_proto__status_timer_minutes(const ChairStatus& st) {
  BEN_TRACE_FN("chair_proto__status_timer_minutes", "src/chair_proto.ben", 334);
  BEN_TRACE_LINE(335);
  if ((st.timer_setting_code == static_cast<int64_t>(1LL))) {
    return static_cast<int64_t>(10LL);
  }
  BEN_TRACE_LINE(337);
  if ((st.timer_setting_code == static_cast<int64_t>(2LL))) {
    return static_cast<int64_t>(20LL);
  }
  BEN_TRACE_LINE(339);
  if ((st.timer_setting_code == static_cast<int64_t>(3LL))) {
    return static_cast<int64_t>(30LL);
  }
  BEN_TRACE_LINE(341);
  if ((st.timer_setting_code == static_cast<int64_t>(5LL))) {
    return static_cast<int64_t>(60LL);
  }
  BEN_TRACE_LINE(343);
  if ((st.timer_setting_code == static_cast<int64_t>(9LL))) {
    return static_cast<int64_t>(15LL);
  }
  BEN_TRACE_LINE(345);
  if ((st.timer_setting_code == static_cast<int64_t>(10LL))) {
    return static_cast<int64_t>(25LL);
  }
  BEN_TRACE_LINE(347);
  return static_cast<int64_t>(20LL);
}

int64_t chair_proto__timer_code_from_minutes(int64_t mins) {
  BEN_TRACE_FN("chair_proto__timer_code_from_minutes", "src/chair_proto.ben", 349);
  BEN_TRACE_LINE(350);
  if ((mins <= static_cast<int64_t>(10LL))) {
    return static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(352);
  if ((mins <= static_cast<int64_t>(15LL))) {
    return static_cast<int64_t>(9LL);
  }
  BEN_TRACE_LINE(354);
  if ((mins <= static_cast<int64_t>(20LL))) {
    return static_cast<int64_t>(2LL);
  }
  BEN_TRACE_LINE(356);
  if ((mins <= static_cast<int64_t>(25LL))) {
    return static_cast<int64_t>(10LL);
  }
  BEN_TRACE_LINE(358);
  if ((mins <= static_cast<int64_t>(30LL))) {
    return static_cast<int64_t>(3LL);
  }
  BEN_TRACE_LINE(360);
  return static_cast<int64_t>(5LL);
}

ben::Array<int64_t> chair_proto__encode_status_payload(const ChairStatus& st) {
  BEN_TRACE_FN("chair_proto__encode_status_payload", "src/chair_proto.ben", 362);
  BEN_TRACE_LINE(363);
  ben::Array<int64_t> d;
  BEN_TRACE_LINE(364);
  int64_t i = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(365);
  while ((i < static_cast<int64_t>(128LL))) {
    d.push_back(static_cast<int64_t>(0LL));
    i += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(368);
  d.set(static_cast<int64_t>(0LL), static_cast<int64_t>(0x3ELL));
  BEN_TRACE_LINE(369);
  d.set(static_cast<int64_t>(2LL), (st.remain_seconds & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(370);
  d.set(static_cast<int64_t>(3LL), ((st.remain_seconds >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(371);
  d.set(static_cast<int64_t>(4LL), (st.elapsed_seconds & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(372);
  d.set(static_cast<int64_t>(5LL), ((st.elapsed_seconds >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(373);
  d.set(static_cast<int64_t>(6LL), (st.shoulder_adjust_countdown & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(374);
  d.set(static_cast<int64_t>(8LL), (st.mechs.upper_track & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(375);
  d.set(static_cast<int64_t>(9LL), (st.mechs.lower_track & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(376);
  d.set(static_cast<int64_t>(10LL), (st.mechs.backrest & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(377);
  d.set(static_cast<int64_t>(11LL), (st.mechs.legrest & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(378);
  d.set(static_cast<int64_t>(16LL), (st.auto_program_id & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(379);
  d.set(static_cast<int64_t>(18LL), (st.upper_manual_mode & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(380);
  d.set(static_cast<int64_t>(19LL), (st.lower_manual_mode & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(381);
  d.set(static_cast<int64_t>(20LL), ((st.upper_focus_zone & static_cast<int64_t>(0x0FLL)) | ((st.lower_focus_zone & static_cast<int64_t>(0x0FLL)) << static_cast<int64_t>(4LL))));
  BEN_TRACE_LINE(382);
  d.set(static_cast<int64_t>(21LL), ((st.width_level & static_cast<int64_t>(0x03LL)) << static_cast<int64_t>(6LL)));
  BEN_TRACE_LINE(383);
  d.set(static_cast<int64_t>(22LL), ((((st.width_level >> static_cast<int64_t>(2LL)) & static_cast<int64_t>(0x01LL)) | ((st.upper_speed & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(1LL))) | ((st.lower_speed & static_cast<int64_t>(0x01LL)) << static_cast<int64_t>(7LL))));
  BEN_TRACE_LINE(384);
  d.set(static_cast<int64_t>(23LL), ((st.lower_speed >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(0x03LL)));
  BEN_TRACE_LINE(385);
  auto b24 = (st.running_state & static_cast<int64_t>(0x0FLL));
  BEN_TRACE_LINE(386);
  if (st.paused) {
    b24 = (b24 | static_cast<int64_t>(0x20LL));
  }
  BEN_TRACE_LINE(388);
  d.set(static_cast<int64_t>(24LL), b24);
  BEN_TRACE_LINE(389);
  d.set(static_cast<int64_t>(27LL), (st.shoulder_scanning & static_cast<int64_t>(0x07LL)));
  BEN_TRACE_LINE(390);
  d.set(static_cast<int64_t>(28LL), (st.mechs.upper_knead_angle & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(391);
  d.set(static_cast<int64_t>(29LL), (st.mechs.lower_knead_angle & static_cast<int64_t>(0xFFLL)));
  BEN_TRACE_LINE(392);
  d.set(static_cast<int64_t>(32LL), (st.zero_gravity & static_cast<int64_t>(0x03LL)));
  BEN_TRACE_LINE(393);
  if (st.rocking_chair) {
    d.set(static_cast<int64_t>(33LL), static_cast<int64_t>(0x40LL));
  }
  BEN_TRACE_LINE(395);
  d.set(static_cast<int64_t>(34LL), ((st.calf_roller_speed & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(5LL)));
  BEN_TRACE_LINE(396);
  auto b35 = ((st.foot_roller_speed & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(1LL));
  BEN_TRACE_LINE(397);
  if (st.foot_roller_on) {
    b35 = (b35 | static_cast<int64_t>(1LL));
  }
  BEN_TRACE_LINE(399);
  d.set(static_cast<int64_t>(35LL), b35);
  BEN_TRACE_LINE(400);
  d.set(static_cast<int64_t>(40LL), ((st.heat_all & static_cast<int64_t>(0x07LL)) | ((st.heat_back & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(3LL))));
  BEN_TRACE_LINE(401);
  d.set(static_cast<int64_t>(41LL), (((st.heat_calf & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(1LL)) | ((st.heat_foot & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(4LL))));
  BEN_TRACE_LINE(402);
  d.set(static_cast<int64_t>(44LL), ((st.air_all_level & static_cast<int64_t>(0x07LL)) | ((st.strength_4d & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(3LL))));
  BEN_TRACE_LINE(403);
  if (st.air_live.calf_leg) {
    d.set(static_cast<int64_t>(68LL), (d[static_cast<int64_t>(68LL)] | static_cast<int64_t>(0x30LL)));
  }
  BEN_TRACE_LINE(405);
  if (st.air_live.foot) {
    d.set(static_cast<int64_t>(68LL), (d[static_cast<int64_t>(68LL)] | static_cast<int64_t>(0x03LL)));
  }
  BEN_TRACE_LINE(407);
  if (st.air_live.hips) {
    d.set(static_cast<int64_t>(69LL), (d[static_cast<int64_t>(69LL)] | static_cast<int64_t>(0x05LL)));
  }
  BEN_TRACE_LINE(409);
  if (st.air_live.back) {
    d.set(static_cast<int64_t>(70LL), (d[static_cast<int64_t>(70LL)] | static_cast<int64_t>(0xF0LL)));
  }
  BEN_TRACE_LINE(411);
  if (st.air_live.shoulder) {
    d.set(static_cast<int64_t>(71LL), (d[static_cast<int64_t>(71LL)] | static_cast<int64_t>(0x03LL)));
  }
  BEN_TRACE_LINE(413);
  int64_t b100 = static_cast<int64_t>(0x02LL);
  BEN_TRACE_LINE(414);
  if (st.voice_control) {
    b100 = (b100 | static_cast<int64_t>(0x08LL));
  }
  BEN_TRACE_LINE(416);
  if (st.voice_speech) {
    b100 = (b100 | static_cast<int64_t>(0x40LL));
  }
  BEN_TRACE_LINE(418);
  d.set(static_cast<int64_t>(100LL), b100);
  BEN_TRACE_LINE(419);
  int64_t b101 = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(420);
  if (st.sleep_mode) {
    b101 = (b101 | static_cast<int64_t>(0x10LL));
  }
  BEN_TRACE_LINE(422);
  if (st.child_lock) {
    b101 = (b101 | static_cast<int64_t>(0x40LL));
  }
  BEN_TRACE_LINE(424);
  d.set(static_cast<int64_t>(101LL), b101);
  BEN_TRACE_LINE(425);
  d.set(static_cast<int64_t>(108LL), (st.volume & static_cast<int64_t>(0x0FLL)));
  BEN_TRACE_LINE(426);
  d.set(static_cast<int64_t>(109LL), (st.timer_setting_code & static_cast<int64_t>(0x0FLL)));
  BEN_TRACE_LINE(427);
  d.set(static_cast<int64_t>(116LL), (((st.air_shoulder_level & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(3LL)) | ((st.air_arm_level & static_cast<int64_t>(0x03LL)) << static_cast<int64_t>(6LL))));
  BEN_TRACE_LINE(428);
  d.set(static_cast<int64_t>(117LL), (((((st.air_arm_level >> static_cast<int64_t>(2LL)) & static_cast<int64_t>(0x01LL)) | ((st.air_back_level & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(1LL))) | ((st.air_hip_level & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(4LL))) | ((st.air_leg_level & static_cast<int64_t>(0x01LL)) << static_cast<int64_t>(7LL))));
  BEN_TRACE_LINE(429);
  d.set(static_cast<int64_t>(118LL), (((st.air_leg_level >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(0x03LL)) | ((st.air_foot_level & static_cast<int64_t>(0x07LL)) << static_cast<int64_t>(2LL))));
  BEN_TRACE_LINE(430);
  if (st.led_on) {
    d.set(static_cast<int64_t>(119LL), static_cast<int64_t>(0x08LL));
  }
  BEN_TRACE_LINE(432);
  return d;
}

ChairStatus chair_proto__decode_standard_payload(const ben::Array<int64_t>& data) {
  BEN_TRACE_FN("chair_proto__decode_standard_payload", "src/chair_proto.ben", 434);
  BEN_TRACE_LINE(435);
  if ((__ben_field_or_len(data) < static_cast<int64_t>(122LL))) {
    return chair_proto__chair_status_default();
  }
  BEN_TRACE_LINE(437);
  auto remain_seconds = (ben::get_idx<2>(data) | (ben::get_idx<3>(data) << static_cast<int64_t>(8LL)));
  BEN_TRACE_LINE(438);
  auto elapsed_seconds = (ben::get_idx<4>(data) | (ben::get_idx<5>(data) << static_cast<int64_t>(8LL)));
  BEN_TRACE_LINE(439);
  auto p14 = data[static_cast<int64_t>(14LL)];
  BEN_TRACE_LINE(440);
  auto p15 = data[static_cast<int64_t>(15LL)];
  BEN_TRACE_LINE(441);
  auto pinch = PinchSensors{((p14 & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(2LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(5LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p14 >> static_cast<int64_t>(7LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), ((p15 & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(2LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(5LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((p15 >> static_cast<int64_t>(7LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL))};
  BEN_TRACE_LINE(451);
  auto air_live = LiveAirbags{(((data[static_cast<int64_t>(71LL)] & static_cast<int64_t>(0x03LL)) != static_cast<int64_t>(0LL)) || ((data[static_cast<int64_t>(70LL)] & static_cast<int64_t>(0x09LL)) != static_cast<int64_t>(0LL))), ((data[static_cast<int64_t>(70LL)] & static_cast<int64_t>(0xF0LL)) != static_cast<int64_t>(0LL)), ((data[static_cast<int64_t>(69LL)] & static_cast<int64_t>(0x05LL)) != static_cast<int64_t>(0LL)), ((data[static_cast<int64_t>(68LL)] & static_cast<int64_t>(0x30LL)) != static_cast<int64_t>(0LL)), ((data[static_cast<int64_t>(68LL)] & static_cast<int64_t>(0x03LL)) != static_cast<int64_t>(0LL))};
  BEN_TRACE_LINE(458);
  auto mechs = LiveMechs{data[static_cast<int64_t>(8LL)], data[static_cast<int64_t>(9LL)], data[static_cast<int64_t>(28LL)], data[static_cast<int64_t>(29LL)], data[static_cast<int64_t>(10LL)], data[static_cast<int64_t>(11LL)], false, false, false, false, false};
  BEN_TRACE_LINE(466);
  auto running_state = (data[static_cast<int64_t>(24LL)] & static_cast<int64_t>(0x0FLL));
  BEN_TRACE_LINE(467);
  return ChairStatus{running_state, (running_state != static_cast<int64_t>(0LL)), (((data[static_cast<int64_t>(24LL)] >> static_cast<int64_t>(5LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), ben::move(remain_seconds), ben::move(elapsed_seconds), data[static_cast<int64_t>(6LL)], data[static_cast<int64_t>(8LL)], data[static_cast<int64_t>(16LL)], data[static_cast<int64_t>(18LL)], data[static_cast<int64_t>(19LL)], (data[static_cast<int64_t>(20LL)] & static_cast<int64_t>(0x0FLL)), ((data[static_cast<int64_t>(20LL)] >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(0x0FLL)), ((((data[static_cast<int64_t>(22LL)] << static_cast<int64_t>(8LL)) | data[static_cast<int64_t>(21LL)]) >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(22LL)] >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(0x07LL)), ((((data[static_cast<int64_t>(22LL)] >> static_cast<int64_t>(7LL)) & static_cast<int64_t>(1LL)) + ((data[static_cast<int64_t>(23LL)] & static_cast<int64_t>(1LL)) * static_cast<int64_t>(2LL))) + (((data[static_cast<int64_t>(23LL)] >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(1LL)) * static_cast<int64_t>(4LL))), ((data[static_cast<int64_t>(44LL)] >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(0x07LL)), (data[static_cast<int64_t>(32LL)] & static_cast<int64_t>(0x03LL)), (((data[static_cast<int64_t>(33LL)] >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), ((data[static_cast<int64_t>(35LL)] & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), ((data[static_cast<int64_t>(35LL)] >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(34LL)] >> static_cast<int64_t>(5LL)) & static_cast<int64_t>(0x07LL)), (data[static_cast<int64_t>(40LL)] & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(40LL)] >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(41LL)] >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(41LL)] >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(0x07LL)), (data[static_cast<int64_t>(44LL)] & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(116LL)] >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(0x07LL)), ((((data[static_cast<int64_t>(117LL)] << static_cast<int64_t>(8LL)) | data[static_cast<int64_t>(116LL)]) >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(117LL)] >> static_cast<int64_t>(1LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(117LL)] >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(0x07LL)), ((((data[static_cast<int64_t>(118LL)] << static_cast<int64_t>(8LL)) | data[static_cast<int64_t>(117LL)]) >> static_cast<int64_t>(7LL)) & static_cast<int64_t>(0x07LL)), ((data[static_cast<int64_t>(118LL)] >> static_cast<int64_t>(2LL)) & static_cast<int64_t>(0x07LL)), (((data[static_cast<int64_t>(119LL)] >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((data[static_cast<int64_t>(101LL)] >> static_cast<int64_t>(4LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), ((((data[static_cast<int64_t>(25LL)] >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)) || (((data[static_cast<int64_t>(101LL)] >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL))), (((data[static_cast<int64_t>(100LL)] >> static_cast<int64_t>(3LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (((data[static_cast<int64_t>(100LL)] >> static_cast<int64_t>(6LL)) & static_cast<int64_t>(1LL)) != static_cast<int64_t>(0LL)), (data[static_cast<int64_t>(108LL)] & static_cast<int64_t>(0x0FLL)), (data[static_cast<int64_t>(109LL)] & static_cast<int64_t>(0x0FLL)), (data[static_cast<int64_t>(27LL)] & static_cast<int64_t>(0x07LL)), ben::move(pinch), ben::move(air_live), ben::move(mechs)};
}

int64_t chair_proto__routine_total_secs(const Routine& r) {
  BEN_TRACE_FN("chair_proto__routine_total_secs", "src/chair_proto.ben", 614);
  BEN_TRACE_LINE(615);
  int64_t total = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(616);
  { auto __ben_iter = r.steps;
  for (const auto& s : __ben_iter) {
    total += s.duration_secs;
  } }
  BEN_TRACE_LINE(618);
  return total;
}

bool chair_proto__is_builtin_routine_id(const ben::String& id) {
  BEN_TRACE_FN("chair_proto__is_builtin_routine_id", "src/chair_proto.ben", 620);
  BEN_TRACE_LINE(621);
  return ben::str_starts_with(id, ben::String("builtin-"));
}

ben::Array<Routine> chair_proto__default_starter_routines() {
  BEN_TRACE_FN("chair_proto__default_starter_routines", "src/chair_proto.ben", 623);
  BEN_TRACE_LINE(624);
  return ben::make_arr_or_tup(Routine{ben::String("builtin-neck-back-recovery"), ben::String("Neck & Back Recovery"), ben::String("Focused cervical kneading, spinal shiatsu decompression, and warm lumbar recovery."), true, ben::make_arr_or_tup(RoutineStep{ben::String("Zero-G Warmup & Shoulder Release"), static_cast<int64_t>(300LL), false, static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL)}, RoutineStep{ben::String("Deep Paraspinal 4D Shiatsu"), static_cast<int64_t>(600LL), false, static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(5LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(4LL), static_cast<int64_t>(4LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(1LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL)}, RoutineStep{ben::String("Spinal Decompress & Cooldown"), static_cast<int64_t>(300LL), false, static_cast<int64_t>(0LL), static_cast<int64_t>(11LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL)})}, Routine{ben::String("builtin-lower-body-glutes"), ben::String("Deep Lower-Body & Glutes"), ben::String("Dual-mech Sync tapping with hip/calf airbag compression and foot reflexology."), true, ben::make_arr_or_tup(RoutineStep{ben::String("Lumbar & Hip Wakeup"), static_cast<int64_t>(360LL), false, static_cast<int64_t>(0LL), static_cast<int64_t>(5LL), static_cast<int64_t>(5LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(4LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL)}, RoutineStep{ben::String("Glute & Calf Deep Compression"), static_cast<int64_t>(540LL), false, static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), static_cast<int64_t>(4LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(4LL), static_cast<int64_t>(5LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(5LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL)})}, Routine{ben::String("builtin-evening-unwind"), ben::String("Evening Unwind & Stretch"), ben::String("Gentle rhythmic kneading with Zero-G 2 recline and soothing heat before sleep."), false, ben::make_arr_or_tup(RoutineStep{ben::String("Breathe & Sway"), static_cast<int64_t>(600LL), true, static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL)}, RoutineStep{ben::String("Night Rest Progression"), static_cast<int64_t>(600LL), true, static_cast<int64_t>(9LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(3LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL)})});
}

Routine chair_proto__routine_from_auto_program(int64_t pid) {
  BEN_TRACE_FN("chair_proto__routine_from_auto_program", "src/chair_proto.ben", 658);
  BEN_TRACE_LINE(659);
  auto p = chair_proto__auto_program_by_id(pid);
  BEN_TRACE_LINE(660);
  auto mins = p.default_mins;
  BEN_TRACE_LINE(661);
  auto half = ((mins * static_cast<int64_t>(60LL)) / static_cast<int64_t>(2LL));
  BEN_TRACE_LINE(662);
  return Routine{(ben::String("custom-from-") + ben::to_str(pid)), (ben::to_str(p.name) + ben::String(" (Custom)")), p.subtitle, true, ben::make_arr_or_tup(RoutineStep{(ben::to_str(p.name) + ben::String(" Entry")), half, true, pid, static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(3LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), static_cast<int64_t>(1LL)}, RoutineStep{(ben::to_str(p.name) + ben::String(" Deep Finish")), half, false, static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(5LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(4LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL), static_cast<int64_t>(3LL), static_cast<int64_t>(2LL), static_cast<int64_t>(2LL)})};
}

Routine chair_proto__scale_routine_minutes(const Routine& r, int64_t target_mins) {
  BEN_TRACE_FN("chair_proto__scale_routine_minutes", "src/chair_proto.ben", 673);
  BEN_TRACE_LINE(674);
  auto mins = target_mins;
  BEN_TRACE_LINE(675);
  if ((mins < static_cast<int64_t>(1LL))) {
    mins = static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(677);
  if ((mins > static_cast<int64_t>(180LL))) {
    mins = static_cast<int64_t>(180LL);
  }
  BEN_TRACE_LINE(679);
  auto target_secs = (mins * static_cast<int64_t>(60LL));
  BEN_TRACE_LINE(680);
  auto cur_secs = chair_proto__routine_total_secs(r);
  BEN_TRACE_LINE(681);
  if (((cur_secs <= static_cast<int64_t>(0LL)) || r.steps.empty())) {
    return r;
  }
  BEN_TRACE_LINE(683);
  ben::Array<RoutineStep> out_steps;
  BEN_TRACE_LINE(684);
  int64_t i = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(685);
  int64_t used = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(686);
  while ((i < __ben_field_or_len(r.steps))) {
    auto s = r.steps[i];
    auto ns = ((s.duration_secs * target_secs) / cur_secs);
    if ((ns < static_cast<int64_t>(60LL))) {
      ns = static_cast<int64_t>(60LL);
    }
    if (((i == (__ben_field_or_len(r.steps) - static_cast<int64_t>(1LL))) && (target_secs > used))) {
      ns = (target_secs - used);
      if ((ns < static_cast<int64_t>(60LL))) {
        ns = static_cast<int64_t>(60LL);
      }
    }
    used += ns;
    s.duration_secs = ns;
    out_steps.push_back(s);
    i += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(699);
  return Routine{r.id, r.name, r.description, r.power_off_at_end, ben::move(out_steps)};
}

