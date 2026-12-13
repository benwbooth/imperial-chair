#include "ben_common.hpp"

ChairHardwareInfo server__demo_hardware_info() {
  BEN_TRACE_FN("server__demo_hardware_info", "src/server.ben", 39);
  BEN_TRACE_LINE(40);
  return ChairHardwareInfo{ben::String("RT8801A (Demo)"), ben::String("Ultra Imperial"), ben::String("US047")};
}

ben::Array<BoardVersion> server__demo_board_versions() {
  BEN_TRACE_FN("server__demo_board_versions", "src/server.ben", 42);
  BEN_TRACE_LINE(43);
  return ben::make_arr_or_tup(BoardVersion{static_cast<int64_t>(0x01LL), ben::String("Mainboard (RT_Main)"), ben::String("v1.1.14")}, BoardVersion{static_cast<int64_t>(0x0FLL), ben::String("Tablet UI (RT_UserInterface)"), ben::String("v1.30.8")}, BoardVersion{static_cast<int64_t>(0xA4LL), ben::String("Upper Syner-D Mech (RT_UpCore)"), ben::String("v2.11.0")}, BoardVersion{static_cast<int64_t>(0xA6LL), ben::String("Lower Syner-D Mech (RT_DownCore)"), ben::String("v2.11.1")}, BoardVersion{static_cast<int64_t>(0xC4LL), ben::String("Health / ECG Sensor (RT_ECG)"), ben::String("v1.2.0")}, BoardVersion{static_cast<int64_t>(0xA0LL), ben::String("Lower Leg Unit (RT_Leg)"), ben::String("v1.8.0")});
}

ben::Array<BoardFirmwareInfo> server__demo_board_firmware() {
  BEN_TRACE_FN("server__demo_board_firmware", "src/server.ben", 52);
  BEN_TRACE_LINE(53);
  return ben::make_arr_or_tup(BoardFirmwareInfo{static_cast<int64_t>(0x01LL), ben::String("Mainboard (RT_Main)"), ben::String("1.1.14"), static_cast<int64_t>(8801LL), static_cast<int64_t>(248LL)}, BoardFirmwareInfo{static_cast<int64_t>(0x0FLL), ben::String("Tablet UI (RT_UserInterface)"), ben::String("1.30.8"), static_cast<int64_t>(8802LL), static_cast<int64_t>(512LL)}, BoardFirmwareInfo{static_cast<int64_t>(0xA4LL), ben::String("Upper Syner-D Mech (RT_UpCore)"), ben::String("2.11.0"), static_cast<int64_t>(8810LL), static_cast<int64_t>(128LL)}, BoardFirmwareInfo{static_cast<int64_t>(0xA6LL), ben::String("Lower Syner-D Mech (RT_DownCore)"), ben::String("2.11.1"), static_cast<int64_t>(8811LL), static_cast<int64_t>(128LL)}, BoardFirmwareInfo{static_cast<int64_t>(0xC4LL), ben::String("Health / ECG Sensor (RT_ECG)"), ben::String("1.2.0"), static_cast<int64_t>(8820LL), static_cast<int64_t>(64LL)});
}

ben::Array<BleDeviceInfo> server__demo_discovered_devices() {
  BEN_TRACE_FN("server__demo_discovered_devices", "src/server.ben", 61);
  BEN_TRACE_LINE(62);
  return ben::make_arr_or_tup(BleDeviceInfo{ben::String("RT8801A-IMPERIAL"), ben::String("5C:F8:38:42:A0:7D"), (-static_cast<int64_t>(58LL)), true}, BleDeviceInfo{ben::String("RTMSG-Chair-Lab"), ben::String("D4:36:39:11:82:04"), (-static_cast<int64_t>(71LL)), true});
}

ben::Array<CaptureSummary> server__default_captures() {
  BEN_TRACE_FN("server__default_captures", "src/server.ben", 67);
  BEN_TRACE_LINE(68);
  return ben::make_arr_or_tup(CaptureSummary{ben::String("cap-neck-shoulder-179608"), static_cast<int64_t>(3LL), ben::String("Neck & Shoulder"), static_cast<int64_t>(1800LL), static_cast<int64_t>(3600LL), static_cast<int64_t>(5LL), static_cast<int64_t>(6LL), static_cast<int64_t>(84LL), static_cast<int64_t>(7LL), true}, CaptureSummary{ben::String("cap-demo-179609"), static_cast<int64_t>(199LL), ben::String("Demo"), static_cast<int64_t>(480LL), static_cast<int64_t>(960LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(100LL), static_cast<int64_t>(5LL), true});
}

void server__push_packet(ImperialState& st, const ben::String& dir, const ben::String& summary, const ben::Array<int64_t>& bytes) {
  BEN_TRACE_FN("server__push_packet", "src/server.ben", 73);
  BEN_TRACE_LINE(74);
  auto hex = ben::String("");
  BEN_TRACE_LINE(75);
  if ((__ben_field_or_len(bytes) > static_cast<int64_t>(24LL))) {
    ben::Array<int64_t> head;
    int64_t i = static_cast<int64_t>(0LL);
    while ((i < static_cast<int64_t>(20LL))) {
      head.push_back(bytes[i]);
      i += static_cast<int64_t>(1LL);
    }
    hex = (ben::to_str(chair_proto__bytes_to_hex(head)) + ben::String(" ... (") + ben::to_str(__ben_field_or_len(bytes)) + ben::String("B)"));
  } else {
    hex = chair_proto__bytes_to_hex(bytes);
  }
  BEN_TRACE_LINE(84);
  st.recent_packets.push_back(RawPacketEntry{(st.tick_count * static_cast<int64_t>(250LL)), dir, summary, ben::move(hex)});
  BEN_TRACE_LINE(90);
  while ((__ben_field_or_len(st.recent_packets) > static_cast<int64_t>(60LL))) {
    ben::Array<RawPacketEntry> trimmed;
    int64_t i = static_cast<int64_t>(1LL);
    while ((i < __ben_field_or_len(st.recent_packets))) {
      trimmed.push_back(st.recent_packets[i]);
      i += static_cast<int64_t>(1LL);
    }
    st.recent_packets = trimmed;
  }
}

ImperialState server__imperial_state_new(bool demo, bool read_only, const ben::String& mac, const ben::String& data_dir, const ben::String& user, const ben::String& pass, bool no_auth) {
  BEN_TRACE_FN("server__imperial_state_new", "src/server.ben", 98);
  BEN_TRACE_LINE(99);
  auto conn = ben::String("demo");
  BEN_TRACE_LINE(100);
  auto dev_name = ben::String("RT8801A (Demo Simulator)");
  BEN_TRACE_LINE(101);
  auto addr = ben::String("5C:F8:38:42:A0:7D");
  BEN_TRACE_LINE(102);
  if ((!mac.empty())) {
    addr = mac;
  }
  BEN_TRACE_LINE(104);
  if ((!demo)) {
    conn = ben::String("connected");
    dev_name = ben::String("RT8801A-IMPERIAL");
  }
  BEN_TRACE_LINE(107);
  auto st = ImperialState{ben::move(conn), demo, read_only, ben::move(dev_name), ben::move(addr), BleLinkQuality{(-static_cast<int64_t>(58LL)), static_cast<int64_t>(42LL), static_cast<int64_t>(99LL), static_cast<int64_t>(4LL), ben::String("Excellent"), static_cast<int64_t>(18LL)}, ben::String(""), server__demo_hardware_info(), server__demo_board_versions(), server__demo_board_firmware(), chair_proto__chair_status_default(), server__demo_discovered_devices(), chair_proto__default_starter_routines(), RoutineRunState{false, false, ben::String(""), ben::String(""), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ben::String(""), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, CaptureRunState{false, ben::String("idle"), false, false, false, ben::String(""), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, server__default_captures(), {}, static_cast<int64_t>(1LL), static_cast<int64_t>(1LL), (!no_auth), user, pass, no_auth, data_dir};
  BEN_TRACE_LINE(133);
  auto payload = chair_proto__encode_status_payload(ben::RsValue::field_or_status(st));
  BEN_TRACE_LINE(134);
  auto rx = chair_proto__build_frame(static_cast<int64_t>(0x03LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0x20LL), static_cast<int64_t>(0x01LL), payload);
  BEN_TRACE_LINE(135);
  server__push_packet(st, ben::String("RX"), ben::String("0x2001 Status (Auto #3 · ZG1)"), rx);
  BEN_TRACE_LINE(136);
  auto tx = chair_proto__build_status_poll(static_cast<int64_t>(1LL));
  BEN_TRACE_LINE(137);
  server__push_packet(st, ben::String("TX"), ben::String("0x2001 Status Poll"), tx);
  BEN_TRACE_LINE(138);
  return st;
}

void server__tx_key(ImperialState& st, const ben::String& label, int64_t key_code) {
  BEN_TRACE_FN("server__tx_key", "src/server.ben", 140);
  BEN_TRACE_LINE(141);
  st.tx_seq += static_cast<int64_t>(1LL);
  BEN_TRACE_LINE(142);
  if ((st.tx_seq > static_cast<int64_t>(255LL))) {
    st.tx_seq = static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(144);
  auto pkt = chair_proto__build_key_command(st.tx_seq, key_code);
  BEN_TRACE_LINE(145);
  server__push_packet(st, ben::String("TX"), label, pkt);
}

void server__apply_routine_step(ImperialState& st, const RoutineStep& step) {
  BEN_TRACE_FN("server__apply_routine_step", "src/server.ben", 147);
  BEN_TRACE_LINE(148);
  ben::RsValue::field_or_status(st).powered_on = true;
  BEN_TRACE_LINE(149);
  ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
  BEN_TRACE_LINE(150);
  ben::RsValue::field_or_status(st).paused = false;
  BEN_TRACE_LINE(151);
  ben::RsValue::field_or_status(st).zero_gravity = step.zero_gravity;
  BEN_TRACE_LINE(152);
  ben::RsValue::field_or_status(st).heat_back = step.heat_back;
  BEN_TRACE_LINE(153);
  ben::RsValue::field_or_status(st).heat_foot = step.heat_foot;
  BEN_TRACE_LINE(154);
  ben::RsValue::field_or_status(st).air_all_level = step.air_all;
  BEN_TRACE_LINE(155);
  ben::RsValue::field_or_status(st).air_shoulder_level = step.air_all;
  BEN_TRACE_LINE(156);
  ben::RsValue::field_or_status(st).air_arm_level = step.air_all;
  BEN_TRACE_LINE(157);
  ben::RsValue::field_or_status(st).air_back_level = step.air_all;
  BEN_TRACE_LINE(158);
  ben::RsValue::field_or_status(st).air_hip_level = step.air_all;
  BEN_TRACE_LINE(159);
  ben::RsValue::field_or_status(st).air_leg_level = step.air_all;
  BEN_TRACE_LINE(160);
  ben::RsValue::field_or_status(st).air_foot_level = step.air_all;
  BEN_TRACE_LINE(161);
  ben::RsValue::field_or_status(st).foot_roller_speed = step.foot_rollers;
  BEN_TRACE_LINE(162);
  ben::RsValue::field_or_status(st).foot_roller_on = (step.foot_rollers > static_cast<int64_t>(0LL));
  BEN_TRACE_LINE(163);
  ben::RsValue::field_or_status(st).calf_roller_speed = step.calf_rollers;
  BEN_TRACE_LINE(164);
  if (step.is_auto) {
    ben::RsValue::field_or_status(st).auto_program_id = step.program_id;
    ben::RsValue::field_or_status(st).upper_manual_mode = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).lower_manual_mode = static_cast<int64_t>(0LL);
  } else {
    ben::RsValue::field_or_status(st).auto_program_id = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).upper_manual_mode = step.upper_technique;
    ben::RsValue::field_or_status(st).lower_manual_mode = step.lower_technique;
    ben::RsValue::field_or_status(st).upper_focus_zone = step.focus_zone;
    ben::RsValue::field_or_status(st).lower_focus_zone = step.focus_zone;
    ben::RsValue::field_or_status(st).width_level = step.width;
    ben::RsValue::field_or_status(st).upper_speed = step.speed;
    ben::RsValue::field_or_status(st).lower_speed = step.speed;
    ben::RsValue::field_or_status(st).strength_4d = step.strength_4d;
  }
  BEN_TRACE_LINE(178);
  server__tx_key(st, (ben::String("Routine Step: ") + ben::to_str(step.title)), static_cast<int64_t>(0x2041LL));
}

int64_t server__find_routine_by_id(const ben::Array<Routine>& routines, const ben::String& rid) {
  BEN_TRACE_FN("server__find_routine_by_id", "src/server.ben", 180);
  BEN_TRACE_LINE(181);
  int64_t i = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(182);
  while ((i < __ben_field_or_len(routines))) {
    if ((routines[i].id == rid)) {
      return i;
    }
    i += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(186);
  return (-static_cast<int64_t>(1LL));
}

void server__state_tick(ImperialState& st) {
  BEN_TRACE_FN("server__state_tick", "src/server.ben", 188);
  BEN_TRACE_LINE(189);
  st.tick_count += static_cast<int64_t>(1LL);
  BEN_TRACE_LINE(190);
  auto t = st.tick_count;
  BEN_TRACE_LINE(191);
  if (((st.connection == ben::String("scanning")) && ((t % static_cast<int64_t>(4LL)) == static_cast<int64_t>(0LL)))) {
    st.connection = ben::String("demo");
  }
  BEN_TRACE_LINE(193);
  if (((!ben::RsValue::field_or_status(st).powered_on) || ben::RsValue::field_or_status(st).paused)) {
    ben::RsValue::field_or_status(st).mechs.upper_kneading = false;
    ben::RsValue::field_or_status(st).mechs.lower_kneading = false;
    ben::RsValue::field_or_status(st).mechs.upper_travelling = false;
    ben::RsValue::field_or_status(st).mechs.lower_travelling = false;
    return;
  }
  BEN_TRACE_LINE(201);
  auto ut = (ben::RsValue::field_or_status(st).mechs.upper_track + (((t % static_cast<int64_t>(12LL)) - static_cast<int64_t>(5LL)) * static_cast<int64_t>(3LL)));
  BEN_TRACE_LINE(202);
  if ((ut < static_cast<int64_t>(65LL))) {
    ut = (static_cast<int64_t>(68LL) + (t % static_cast<int64_t>(15LL)));
  }
  BEN_TRACE_LINE(204);
  if ((ut > static_cast<int64_t>(245LL))) {
    ut = (static_cast<int64_t>(240LL) - (t % static_cast<int64_t>(15LL)));
  }
  BEN_TRACE_LINE(206);
  auto lt = (ben::RsValue::field_or_status(st).mechs.lower_track + (((t % static_cast<int64_t>(10LL)) - static_cast<int64_t>(4LL)) * static_cast<int64_t>(2LL)));
  BEN_TRACE_LINE(207);
  if ((lt < static_cast<int64_t>(5LL))) {
    lt = (static_cast<int64_t>(8LL) + (t % static_cast<int64_t>(10LL)));
  }
  BEN_TRACE_LINE(209);
  if ((lt > static_cast<int64_t>(115LL))) {
    lt = (static_cast<int64_t>(110LL) - (t % static_cast<int64_t>(10LL)));
  }
  BEN_TRACE_LINE(211);
  ben::RsValue::field_or_status(st).mechs.upper_track = ut;
  BEN_TRACE_LINE(212);
  ben::RsValue::field_or_status(st).mechs.lower_track = ben::move(lt);
  BEN_TRACE_LINE(213);
  ben::RsValue::field_or_status(st).walk_percent = chair_proto__upper_track_pct(ut);
  BEN_TRACE_LINE(214);
  ben::RsValue::field_or_status(st).mechs.upper_knead_angle = ((ben::RsValue::field_or_status(st).mechs.upper_knead_angle + static_cast<int64_t>(9LL)) % static_cast<int64_t>(81LL));
  BEN_TRACE_LINE(215);
  ben::RsValue::field_or_status(st).mechs.lower_knead_angle = ((ben::RsValue::field_or_status(st).mechs.lower_knead_angle + static_cast<int64_t>(7LL)) % static_cast<int64_t>(81LL));
  BEN_TRACE_LINE(216);
  ben::RsValue::field_or_status(st).mechs.upper_kneading = ((ben::RsValue::field_or_status(st).auto_program_id > static_cast<int64_t>(0LL)) || (ben::RsValue::field_or_status(st).upper_manual_mode > static_cast<int64_t>(0LL)));
  BEN_TRACE_LINE(217);
  ben::RsValue::field_or_status(st).mechs.lower_kneading = ((ben::RsValue::field_or_status(st).auto_program_id > static_cast<int64_t>(0LL)) || (ben::RsValue::field_or_status(st).lower_manual_mode > static_cast<int64_t>(0LL)));
  BEN_TRACE_LINE(218);
  ben::RsValue::field_or_status(st).mechs.upper_travelling = ((t % static_cast<int64_t>(3LL)) != static_cast<int64_t>(0LL));
  BEN_TRACE_LINE(219);
  ben::RsValue::field_or_status(st).mechs.lower_travelling = ((t % static_cast<int64_t>(4LL)) != static_cast<int64_t>(0LL));
  BEN_TRACE_LINE(220);
  ben::RsValue::field_or_status(st).mechs.lower_percussing = ((ben::RsValue::field_or_status(st).auto_program_id > static_cast<int64_t>(0LL)) && ((t % static_cast<int64_t>(5LL)) == static_cast<int64_t>(0LL)));
  BEN_TRACE_LINE(223);
  auto phase = ((t / static_cast<int64_t>(4LL)) % static_cast<int64_t>(5LL));
  BEN_TRACE_LINE(224);
  ben::RsValue::field_or_status(st).air_live.shoulder = ((ben::RsValue::field_or_status(st).air_shoulder_level > static_cast<int64_t>(0LL)) && ((phase == static_cast<int64_t>(0LL)) || (phase == static_cast<int64_t>(4LL))));
  BEN_TRACE_LINE(225);
  ben::RsValue::field_or_status(st).air_live.back = ((ben::RsValue::field_or_status(st).air_back_level > static_cast<int64_t>(0LL)) && (phase == static_cast<int64_t>(1LL)));
  BEN_TRACE_LINE(226);
  ben::RsValue::field_or_status(st).air_live.hips = ((ben::RsValue::field_or_status(st).air_hip_level > static_cast<int64_t>(0LL)) && ((phase == static_cast<int64_t>(1LL)) || (phase == static_cast<int64_t>(2LL))));
  BEN_TRACE_LINE(227);
  ben::RsValue::field_or_status(st).air_live.calf_leg = ((ben::RsValue::field_or_status(st).air_leg_level > static_cast<int64_t>(0LL)) && ((phase == static_cast<int64_t>(2LL)) || (phase == static_cast<int64_t>(3LL))));
  BEN_TRACE_LINE(228);
  ben::RsValue::field_or_status(st).air_live.foot = ((ben::RsValue::field_or_status(st).air_foot_level > static_cast<int64_t>(0LL)) && ((phase == static_cast<int64_t>(3LL)) || (phase == static_cast<int64_t>(4LL))));
  BEN_TRACE_LINE(231);
  if ((ben::RsValue::field_or_status(st).zero_gravity == static_cast<int64_t>(0LL))) {
    ben::RsValue::field_or_status(st).mechs.backrest = static_cast<int64_t>(18LL);
    ben::RsValue::field_or_status(st).mechs.legrest = static_cast<int64_t>(20LL);
  } else {
    if ((ben::RsValue::field_or_status(st).zero_gravity == static_cast<int64_t>(1LL))) {
      ben::RsValue::field_or_status(st).mechs.backrest = static_cast<int64_t>(84LL);
      ben::RsValue::field_or_status(st).mechs.legrest = static_cast<int64_t>(165LL);
    } else {
      ben::RsValue::field_or_status(st).mechs.backrest = static_cast<int64_t>(152LL);
      ben::RsValue::field_or_status(st).mechs.legrest = static_cast<int64_t>(196LL);
    }
  }
  BEN_TRACE_LINE(242);
  if (((t % static_cast<int64_t>(4LL)) == static_cast<int64_t>(0LL))) {
    if ((ben::RsValue::field_or_status(st).remain_seconds > static_cast<int64_t>(0LL))) {
      ben::RsValue::field_or_status(st).remain_seconds -= static_cast<int64_t>(1LL);
    }
    ben::RsValue::field_or_status(st).elapsed_seconds += static_cast<int64_t>(1LL);
    st.link_quality.rx_frames += static_cast<int64_t>(1LL);
    if ((st.routine_run.active && (!st.routine_run.paused))) {
      if ((st.routine_run.step_remaining_secs > static_cast<int64_t>(0LL))) {
        st.routine_run.step_remaining_secs -= static_cast<int64_t>(1LL);
      }
      if ((st.routine_run.total_remaining_secs > static_cast<int64_t>(0LL))) {
        st.routine_run.total_remaining_secs -= static_cast<int64_t>(1LL);
      }
      if ((st.routine_run.step_remaining_secs <= static_cast<int64_t>(0LL))) {
        auto ridx = server__find_routine_by_id(st.routines, st.routine_run.routine_id);
        if ((ridx >= static_cast<int64_t>(0LL))) {
          auto r = st.routines[ridx];
          auto next_idx = (st.routine_run.step_index + static_cast<int64_t>(1LL));
          if ((next_idx < __ben_field_or_len(r.steps))) {
            st.routine_run.step_index = next_idx;
            auto step = r.steps[next_idx];
            st.routine_run.step_title = step.title;
            st.routine_run.step_remaining_secs = step.duration_secs;
            server__apply_routine_step(st, step);
          } else {
            st.routine_run.active = false;
            if (r.power_off_at_end) {
              ben::RsValue::field_or_status(st).powered_on = false;
              ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(0LL);
            }
          }
        }
      }
    }
    if (st.capture_run.active) {
      st.capture_run.elapsed_secs += static_cast<int64_t>(1LL);
      st.capture_run.frames_recorded += static_cast<int64_t>(2LL);
      if (((st.capture_run.elapsed_secs % static_cast<int64_t>(15LL)) == static_cast<int64_t>(0LL))) {
        st.capture_run.phases_detected += static_cast<int64_t>(1LL);
      }
    }
    if (((t % static_cast<int64_t>(8LL)) == static_cast<int64_t>(0LL))) {
      auto payload = chair_proto__encode_status_payload(ben::RsValue::field_or_status(st));
      auto rx = chair_proto__build_frame(static_cast<int64_t>(0x03LL), (((t / static_cast<int64_t>(8LL)) % static_cast<int64_t>(250LL)) + static_cast<int64_t>(1LL)), static_cast<int64_t>(0x20LL), static_cast<int64_t>(0x01LL), payload);
      server__push_packet(st, ben::String("RX"), (ben::String("0x2001 Telemetry (Up:") + ben::to_str(ben::RsValue::field_or_status(st).walk_percent) + ben::String("% ZG:") + ben::to_str(ben::RsValue::field_or_status(st).zero_gravity) + ben::String(")")), rx);
    }
  }
}

bool server__check_control_unlocked(ImperialState& st) {
  BEN_TRACE_FN("server__check_control_unlocked", "src/server.ben", 281);
  BEN_TRACE_LINE(282);
  if (st.read_only) {
    st.last_error = ben::String("Read-Only Safety Mode active — unlock Control Mode to send chair commands.");
    return false;
  }
  BEN_TRACE_LINE(285);
  st.last_error = ben::String("");
  BEN_TRACE_LINE(286);
  return true;
}

ben::String server__state_apply_action(ImperialState& st, const ben::String& act, const ben::String& arg1, const ben::String& arg2, int64_t arg3) {
  BEN_TRACE_FN("server__state_apply_action", "src/server.ben", 288);
  BEN_TRACE_LINE(289);
  if ((act == ben::String("set_read_only"))) {
    auto ro = ((arg1 == ben::String("true")) || (arg1 == ben::String("1")));
    st.read_only = ro;
    if (ro) {
      st.routine_run.active = false;
      st.last_error = ben::String("");
      return ben::String("Read-Only Safety Mode enabled");
    }
    st.last_error = ben::String("");
    return ben::String("Control Mode unlocked");
  }
  BEN_TRACE_LINE(299);
  if ((act == ben::String("emergency_stop"))) {
    st.routine_run.active = false;
    st.capture_run.active = false;
    ben::RsValue::field_or_status(st).paused = true;
    ben::RsValue::field_or_status(st).auto_program_id = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).upper_manual_mode = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).lower_manual_mode = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_all_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_shoulder_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_arm_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_back_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_hip_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_leg_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_foot_level = static_cast<int64_t>(0LL);
    server__tx_key(st, ben::String("EmergencyStop (Pause/Halt)"), static_cast<int64_t>(0x2002LL));
    st.last_error = ben::String("");
    return ben::String("Emergency Stop sent — all mechs & airbags halted");
  }
  BEN_TRACE_LINE(317);
  if ((act == ben::String("scan"))) {
    st.connection = ben::String("scanning");
    st.discovered_devices = server__demo_discovered_devices();
    st.last_error = ben::String("");
    return ben::String("Scanning BLE (service 0000fff0)...");
  }
  BEN_TRACE_LINE(323);
  if ((act == ben::String("connect"))) {
    auto addr = arg1;
    if (addr.empty()) {
      addr = ben::String("5C:F8:38:42:A0:7D");
    }
    st.connected_address = addr;
    st.connected_device_name = ben::String("RT8801A-IMPERIAL");
    st.connection = ben::String("demo");
    if ((!st.demo_mode)) {
      st.connection = ben::String("connected");
    }
    st.link_quality = BleLinkQuality{(-static_cast<int64_t>(56LL)), static_cast<int64_t>(38LL), static_cast<int64_t>(99LL), static_cast<int64_t>(4LL), ben::String("Excellent"), (st.link_quality.rx_frames + static_cast<int64_t>(1LL))};
    server__tx_key(st, (ben::String("Connect BLE ") + ben::to_str(addr) + ben::String(" (0x2003/0x5106)")), static_cast<int64_t>(0x2001LL));
    st.last_error = ben::String("");
    return (ben::String("Connected to ") + ben::to_str(addr));
  }
  BEN_TRACE_LINE(337);
  if ((act == ben::String("disconnect"))) {
    st.routine_run.active = false;
    st.connection = ben::String("disconnected");
    st.link_quality.bars = static_cast<int64_t>(0LL);
    st.link_quality.label = ben::String("Offline");
    st.last_error = ben::String("");
    return ben::String("Disconnected");
  }
  BEN_TRACE_LINE(345);
  if ((act == ben::String("query_firmware"))) {
    st.tx_seq += static_cast<int64_t>(1LL);
    { auto __ben_iter = ben::make_arr_or_tup(static_cast<int64_t>(0x01LL), static_cast<int64_t>(0x0FLL), static_cast<int64_t>(0xA4LL), static_cast<int64_t>(0xA6LL), static_cast<int64_t>(0xC4LL));
    for (const auto& baddr : __ben_iter) {
      auto pkt = chair_proto__build_frame(baddr, st.tx_seq, static_cast<int64_t>(0x51LL), static_cast<int64_t>(0x06LL), {});
      server__push_packet(st, ben::String("TX"), (ben::String("0x5106 Board Info Query (0x") + ben::to_str(chair_proto__hex_byte(baddr)) + ben::String(")")), pkt);
    } }
    st.board_firmware = server__demo_board_firmware();
    st.last_error = ben::String("");
    return ben::String("Queried 5 board firmware descriptors via read-only 0x5106");
  }
  BEN_TRACE_LINE(354);
  if ((act == ben::String("toggle_pinch_demo"))) {
    ben::RsValue::field_or_status(st).pinch.left_hand = (!ben::RsValue::field_or_status(st).pinch.left_hand);
    if (ben::RsValue::field_or_status(st).pinch.left_hand) {
      st.routine_run.paused = true;
      return ben::String("Simulated Left Arm pinch sensor trigger (routines paused)");
    }
    return ben::String("Pinch sensors cleared");
  }
  BEN_TRACE_LINE(361);
  if ((act == ben::String("clear_error"))) {
    st.last_error = ben::String("");
    return ben::String("");
  }
  BEN_TRACE_LINE(365);
  if ((act == ben::String("set_auto_capture"))) {
    auto en = ((arg1 == ben::String("true")) || (arg1 == ben::String("1")));
    st.capture_run.auto_passive = ben::move(en);
    return ben::String("Auto-Record updated");
  }
  BEN_TRACE_LINE(370);
  if ((act == ben::String("start_passive_capture"))) {
    st.capture_run.active = true;
    st.capture_run.mode = ben::String("passive");
    st.capture_run.cooling_down = false;
    st.capture_run.adjusting = false;
    st.capture_run.current_program_name = chair_proto__auto_program_display_name(ben::RsValue::field_or_status(st).auto_program_id);
    st.capture_run.elapsed_secs = static_cast<int64_t>(0LL);
    st.capture_run.target_secs = static_cast<int64_t>(0LL);
    st.capture_run.frames_recorded = static_cast<int64_t>(0LL);
    st.capture_run.phases_detected = static_cast<int64_t>(1LL);
    return ben::String("Passive telemetry capture started");
  }
  BEN_TRACE_LINE(382);
  if ((act == ben::String("stop_capture"))) {
    if (st.capture_run.active) {
      auto pname = st.capture_run.current_program_name;
      auto pid = ben::RsValue::field_or_status(st).auto_program_id;
      if ((pid <= static_cast<int64_t>(0LL))) {
        pid = static_cast<int64_t>(199LL);
      }
      st.captures.push_back(CaptureSummary{(ben::String("cap-") + ben::to_str(pid) + ben::String("-") + ben::to_str(st.tick_count)), pid, pname, (st.capture_run.elapsed_secs + static_cast<int64_t>(12LL)), (st.capture_run.frames_recorded + static_cast<int64_t>(24LL)), (st.capture_run.phases_detected + static_cast<int64_t>(1LL)), static_cast<int64_t>(8LL), static_cast<int64_t>(92LL), static_cast<int64_t>(4LL), true});
      st.capture_run.active = false;
      st.capture_run.mode = ben::String("idle");
      return (ben::String("Saved capture for ") + ben::to_str(pname));
    }
    return ben::String("No active capture");
  }
  BEN_TRACE_LINE(405);
  if ((act == ben::String("delete_capture"))) {
    ben::Array<CaptureSummary> next;
    { auto __ben_iter = st.captures;
    for (const auto& c : __ben_iter) {
      if ((c.id != arg1)) {
        next.push_back(c);
      }
    } }
    st.captures = ben::move(next);
    return (ben::String("Deleted capture ") + ben::to_str(arg1));
  }
  BEN_TRACE_LINE(413);
  if ((act == ben::String("rebuild_capture"))) {
    int64_t pid = static_cast<int64_t>(3LL);
    { auto __ben_iter = st.captures;
    for (const auto& c : __ben_iter) {
      if ((c.id == arg1)) {
        pid = c.program_id;
      }
    } }
    auto r = chair_proto__routine_from_auto_program(pid);
    st.routines.push_back(r);
    return (ben::String("Rebuilt routine from capture (") + ben::to_str(r.name) + ben::String(")"));
  }
  BEN_TRACE_LINE(422);
  if ((act == ben::String("delete_routine"))) {
    if (chair_proto__is_builtin_routine_id(arg1)) {
      st.last_error = ben::String("Built-in routines cannot be deleted.");
      return st.last_error;
    }
    ben::Array<Routine> next;
    { auto __ben_iter = st.routines;
    for (const auto& r : __ben_iter) {
      if ((r.id != arg1)) {
        next.push_back(r);
      }
    } }
    st.routines = ben::move(next);
    return (ben::String("Deleted routine ") + ben::to_str(arg1));
  }
  BEN_TRACE_LINE(433);
  if ((act == ben::String("clone_auto_routine"))) {
    auto pid = arg3;
    auto r = chair_proto__routine_from_auto_program(pid);
    auto nr = r;
    nr.id = (ben::String("custom-auto-") + ben::to_str(pid) + ben::String("-") + ben::to_str(st.tick_count));
    st.routines.push_back(ben::move(nr));
    return (ben::String("Cloned ") + ben::to_str(r.name) + ben::String(" to Custom Routines"));
  }
  BEN_TRACE_LINE(441);
  if ((act == ben::String("clone_routine"))) {
    auto idx = server__find_routine_by_id(st.routines, arg1);
    if ((idx >= static_cast<int64_t>(0LL))) {
      auto src = st.routines[idx];
      auto nr = Routine{(ben::String("custom-") + ben::to_str(st.tick_count)), (ben::to_str(src.name) + ben::String(" (Copy)")), src.description, src.power_off_at_end, src.steps};
      st.routines.push_back(ben::move(nr));
      return (ben::String("Cloned ") + ben::to_str(src.name));
    }
    return ben::String("Routine not found");
  }
  BEN_TRACE_LINE(456);
  if ((act == ben::String("scale_routine"))) {
    auto idx = server__find_routine_by_id(st.routines, arg1);
    if ((idx >= static_cast<int64_t>(0LL))) {
      auto src = st.routines[idx];
      if (chair_proto__is_builtin_routine_id(src.id)) {
        st.last_error = ben::String("Built-in routines are read-only — clone first to scale.");
        return st.last_error;
      }
      auto scaled = chair_proto__scale_routine_minutes(src, arg3);
      st.routines.set(idx, scaled);
      return (ben::String("Scaled ") + ben::to_str(scaled.name) + ben::String(" to ") + ben::to_str(arg3) + ben::String(" min"));
    }
    return ben::String("Routine not found");
  }
  BEN_TRACE_LINE(468);
  if ((act == ben::String("pause_routine"))) {
    st.routine_run.paused = true;
    ben::RsValue::field_or_status(st).paused = true;
    server__tx_key(st, ben::String("Pause Routine"), static_cast<int64_t>(0x2002LL));
    return ben::String("Routine paused");
  }
  BEN_TRACE_LINE(474);
  if ((act == ben::String("resume_routine"))) {
    st.routine_run.paused = false;
    ben::RsValue::field_or_status(st).paused = false;
    server__tx_key(st, ben::String("Resume Routine"), static_cast<int64_t>(0x2002LL));
    return ben::String("Routine resumed");
  }
  BEN_TRACE_LINE(480);
  if ((act == ben::String("stop_routine"))) {
    st.routine_run.active = false;
    server__tx_key(st, ben::String("Stop Routine"), static_cast<int64_t>(0x2002LL));
    return ben::String("Routine stopped");
  }
  BEN_TRACE_LINE(485);
  if ((act == ben::String("next_routine_step"))) {
    if (st.routine_run.active) {
      auto ridx = server__find_routine_by_id(st.routines, st.routine_run.routine_id);
      if ((ridx >= static_cast<int64_t>(0LL))) {
        auto r = st.routines[ridx];
        auto next_idx = (st.routine_run.step_index + static_cast<int64_t>(1LL));
        if ((next_idx < __ben_field_or_len(r.steps))) {
          st.routine_run.step_index = next_idx;
          auto step = r.steps[next_idx];
          st.routine_run.step_title = step.title;
          st.routine_run.step_remaining_secs = step.duration_secs;
          server__apply_routine_step(st, step);
          return (ben::String("Skipped to stage ") + ben::to_str((next_idx + static_cast<int64_t>(1LL))) + ben::String(": ") + ben::to_str(step.title));
        } else {
          st.routine_run.active = false;
          return ben::String("Routine finished");
        }
      }
    }
    return ben::String("");
  }
  BEN_TRACE_LINE(504);
  if ((!server__check_control_unlocked(st))) {
    return st.last_error;
  }
  BEN_TRACE_LINE(507);
  if ((act == ben::String("start_batch_capture"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
    st.capture_run.active = true;
    st.capture_run.mode = ben::String("batch");
    st.capture_run.cooling_down = false;
    st.capture_run.adjusting = false;
    st.capture_run.current_program_name = ben::String("Morning");
    st.capture_run.elapsed_secs = static_cast<int64_t>(0LL);
    st.capture_run.target_secs = static_cast<int64_t>(1800LL);
    st.capture_run.queue_index = static_cast<int64_t>(0LL);
    st.capture_run.queue_total = static_cast<int64_t>(12LL);
    st.capture_run.frames_recorded = static_cast<int64_t>(0LL);
    st.capture_run.phases_detected = static_cast<int64_t>(1LL);
    ben::RsValue::field_or_status(st).auto_program_id = static_cast<int64_t>(1LL);
    server__tx_key(st, ben::String("Batch Capture: Auto #1 (Morning)"), static_cast<int64_t>(0x2010LL));
    return ben::String("Started Batch Telemetry Capture queue");
  }
  BEN_TRACE_LINE(525);
  if ((act == ben::String("start_probe_airbags"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    st.capture_run.active = true;
    st.capture_run.mode = ben::String("probe");
    st.capture_run.current_program_name = ben::String("Airbag Telemetry Probe");
    st.capture_run.elapsed_secs = static_cast<int64_t>(0LL);
    st.capture_run.target_secs = static_cast<int64_t>(420LL);
    st.capture_run.queue_index = static_cast<int64_t>(0LL);
    st.capture_run.queue_total = static_cast<int64_t>(5LL);
    server__tx_key(st, ben::String("Airbag Probe"), static_cast<int64_t>(0x2060LL));
    return ben::String("Started 7-min Airbag Telemetry Probe");
  }
  BEN_TRACE_LINE(537);
  if ((act == ben::String("start_routine"))) {
    auto idx = server__find_routine_by_id(st.routines, arg1);
    if ((idx < static_cast<int64_t>(0LL))) {
      st.last_error = (ben::String("Routine '") + ben::to_str(arg1) + ben::String("' not found"));
      return st.last_error;
    }
    auto r = st.routines[idx];
    if (r.steps.empty()) {
      st.last_error = ben::String("Routine has no stages.");
      return st.last_error;
    }
    auto total = chair_proto__routine_total_secs(r);
    auto step0 = ben::get_idx<0>(r.steps);
    st.routine_run = RoutineRunState{true, false, r.id, r.name, static_cast<int64_t>(0LL), __ben_field_or_len(r.steps), step0.title, step0.duration_secs, ben::move(total)};
    server__apply_routine_step(st, step0);
    return (ben::String("Started routine: ") + ben::to_str(r.name));
  }
  BEN_TRACE_LINE(559);
  if ((act == ben::String("power"))) {
    auto on = (!ben::RsValue::field_or_status(st).powered_on);
    if ((arg1 == ben::String("true"))) {
      on = true;
    } else {
      if ((arg1 == ben::String("false"))) {
        on = false;
      }
    }
    ben::RsValue::field_or_status(st).powered_on = on;
    if (on) {
      ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
      if ((ben::RsValue::field_or_status(st).remain_seconds == static_cast<int64_t>(0LL))) {
        ben::RsValue::field_or_status(st).remain_seconds = static_cast<int64_t>(1200LL);
      }
      server__tx_key(st, ben::String("Power On (0x2001)"), static_cast<int64_t>(0x2001LL));
    } else {
      ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(0LL);
      ben::RsValue::field_or_status(st).paused = false;
      ben::RsValue::field_or_status(st).auto_program_id = static_cast<int64_t>(0LL);
      ben::RsValue::field_or_status(st).upper_manual_mode = static_cast<int64_t>(0LL);
      ben::RsValue::field_or_status(st).lower_manual_mode = static_cast<int64_t>(0LL);
      ben::RsValue::field_or_status(st).remain_seconds = static_cast<int64_t>(0LL);
      st.routine_run.active = false;
      server__tx_key(st, ben::String("Power Off (0x2001)"), static_cast<int64_t>(0x2001LL));
    }
    return ben::String("Power toggled");
  }
  BEN_TRACE_LINE(582);
  if ((act == ben::String("pause"))) {
    if ((arg1 == ben::String("true"))) {
      ben::RsValue::field_or_status(st).paused = true;
    } else {
      if ((arg1 == ben::String("false"))) {
        ben::RsValue::field_or_status(st).paused = false;
      } else {
        ben::RsValue::field_or_status(st).paused = (!ben::RsValue::field_or_status(st).paused);
      }
    }
    server__tx_key(st, ben::String("Pause/Resume"), static_cast<int64_t>(0x2002LL));
    return ben::String("Pause toggled");
  }
  BEN_TRACE_LINE(592);
  if ((act == ben::String("zero_g"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
    ben::RsValue::field_or_status(st).zero_gravity = (arg3 % static_cast<int64_t>(3LL));
    server__tx_key(st, (ben::String("Zero-Gravity ") + ben::to_str(ben::RsValue::field_or_status(st).zero_gravity)), (static_cast<int64_t>(0x2030LL) + ben::RsValue::field_or_status(st).zero_gravity));
    return (ben::String("Zero-G ") + ben::to_str(ben::RsValue::field_or_status(st).zero_gravity));
  }
  BEN_TRACE_LINE(599);
  if ((act == ben::String("actuator"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    if ((arg1 == ben::String("back_up"))) {
      ben::RsValue::field_or_status(st).mechs.backrest = (ben::RsValue::field_or_status(st).mechs.backrest - static_cast<int64_t>(12LL));
      if ((ben::RsValue::field_or_status(st).mechs.backrest < static_cast<int64_t>(0LL))) {
        ben::RsValue::field_or_status(st).mechs.backrest = static_cast<int64_t>(0LL);
      }
      server__tx_key(st, ben::String("Backrest Up"), static_cast<int64_t>(0x2034LL));
    } else {
      if ((arg1 == ben::String("back_down"))) {
        ben::RsValue::field_or_status(st).mechs.backrest = (ben::RsValue::field_or_status(st).mechs.backrest + static_cast<int64_t>(12LL));
        if ((ben::RsValue::field_or_status(st).mechs.backrest > static_cast<int64_t>(200LL))) {
          ben::RsValue::field_or_status(st).mechs.backrest = static_cast<int64_t>(200LL);
        }
        server__tx_key(st, ben::String("Backrest Recline"), static_cast<int64_t>(0x2035LL));
      } else {
        if ((arg1 == ben::String("foot_up"))) {
          ben::RsValue::field_or_status(st).mechs.legrest = (ben::RsValue::field_or_status(st).mechs.legrest + static_cast<int64_t>(12LL));
          if ((ben::RsValue::field_or_status(st).mechs.legrest > static_cast<int64_t>(200LL))) {
            ben::RsValue::field_or_status(st).mechs.legrest = static_cast<int64_t>(200LL);
          }
          server__tx_key(st, ben::String("Footrest Up"), static_cast<int64_t>(0x2036LL));
        } else {
          if ((arg1 == ben::String("foot_down"))) {
            ben::RsValue::field_or_status(st).mechs.legrest = (ben::RsValue::field_or_status(st).mechs.legrest - static_cast<int64_t>(12LL));
            if ((ben::RsValue::field_or_status(st).mechs.legrest < static_cast<int64_t>(0LL))) {
              ben::RsValue::field_or_status(st).mechs.legrest = static_cast<int64_t>(0LL);
            }
            server__tx_key(st, ben::String("Footrest Down"), static_cast<int64_t>(0x2037LL));
          } else {
            if ((arg1 == ben::String("mech_up"))) {
              ben::RsValue::field_or_status(st).mechs.upper_track = (ben::RsValue::field_or_status(st).mechs.upper_track - static_cast<int64_t>(14LL));
              if ((ben::RsValue::field_or_status(st).mechs.upper_track < static_cast<int64_t>(65LL))) {
                ben::RsValue::field_or_status(st).mechs.upper_track = static_cast<int64_t>(65LL);
              }
              ben::RsValue::field_or_status(st).walk_percent = chair_proto__upper_track_pct(ben::RsValue::field_or_status(st).mechs.upper_track);
              server__tx_key(st, ben::String("Mech Up"), static_cast<int64_t>(0x203ALL));
            } else {
              if ((arg1 == ben::String("mech_down"))) {
                ben::RsValue::field_or_status(st).mechs.upper_track = (ben::RsValue::field_or_status(st).mechs.upper_track + static_cast<int64_t>(14LL));
                if ((ben::RsValue::field_or_status(st).mechs.upper_track > static_cast<int64_t>(250LL))) {
                  ben::RsValue::field_or_status(st).mechs.upper_track = static_cast<int64_t>(250LL);
                }
                ben::RsValue::field_or_status(st).walk_percent = chair_proto__upper_track_pct(ben::RsValue::field_or_status(st).mechs.upper_track);
                server__tx_key(st, ben::String("Mech Down"), static_cast<int64_t>(0x203BLL));
              }
            }
          }
        }
      }
    }
    return ben::String("Actuator moved");
  }
  BEN_TRACE_LINE(635);
  if ((act == ben::String("auto_prog"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
    ben::RsValue::field_or_status(st).paused = false;
    ben::RsValue::field_or_status(st).auto_program_id = arg3;
    ben::RsValue::field_or_status(st).upper_manual_mode = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).lower_manual_mode = static_cast<int64_t>(0LL);
    auto p = chair_proto__auto_program_by_id(arg3);
    ben::RsValue::field_or_status(st).remain_seconds = (p.default_mins * static_cast<int64_t>(60LL));
    ben::RsValue::field_or_status(st).timer_setting_code = chair_proto__timer_code_from_minutes(p.default_mins);
    server__tx_key(st, (ben::String("Auto: ") + ben::to_str(p.name)), p.ble_code);
    return (ben::String("Started ") + ben::to_str(p.name));
  }
  BEN_TRACE_LINE(648);
  if ((act == ben::String("timer"))) {
    ben::RsValue::field_or_status(st).remain_seconds = (arg3 * static_cast<int64_t>(60LL));
    ben::RsValue::field_or_status(st).timer_setting_code = chair_proto__timer_code_from_minutes(arg3);
    server__tx_key(st, (ben::String("Session Timer ") + ben::to_str(arg3) + ben::String("m")), (static_cast<int64_t>(0x2090LL) + ben::RsValue::field_or_status(st).timer_setting_code));
    return (ben::String("Timer set to ") + ben::to_str(arg3) + ben::String(" min"));
  }
  BEN_TRACE_LINE(654);
  if ((act == ben::String("strength_4d"))) {
    ben::RsValue::field_or_status(st).strength_4d = arg3;
    server__tx_key(st, (ben::String("4D Intensity ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2040LL) + arg3));
    return (ben::String("4D Strength ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(659);
  if ((act == ben::String("upper_tech"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
    ben::RsValue::field_or_status(st).auto_program_id = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).upper_manual_mode = arg3;
    server__tx_key(st, (ben::String("Upper: ") + ben::to_str(chair_proto__upper_technique_label(arg3))), (static_cast<int64_t>(0x2040LL) + arg3));
    return (ben::String("Upper technique ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(667);
  if ((act == ben::String("lower_tech"))) {
    ben::RsValue::field_or_status(st).powered_on = true;
    ben::RsValue::field_or_status(st).running_state = static_cast<int64_t>(2LL);
    ben::RsValue::field_or_status(st).auto_program_id = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).lower_manual_mode = arg3;
    server__tx_key(st, (ben::String("Lower: ") + ben::to_str(chair_proto__lower_technique_label(arg3))), (static_cast<int64_t>(0x2080LL) + arg3));
    return (ben::String("Lower technique ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(675);
  if ((act == ben::String("focus_zone"))) {
    if ((arg1 == ben::String("lower"))) {
      ben::RsValue::field_or_status(st).lower_focus_zone = arg3;
    } else {
      if ((arg1 == ben::String("upper"))) {
        ben::RsValue::field_or_status(st).upper_focus_zone = arg3;
      } else {
        ben::RsValue::field_or_status(st).upper_focus_zone = arg3;
        ben::RsValue::field_or_status(st).lower_focus_zone = arg3;
      }
    }
    server__tx_key(st, (ben::String("Focus Zone ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2050LL) + arg3));
    return (ben::String("Focus zone ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(686);
  if ((act == ben::String("width"))) {
    ben::RsValue::field_or_status(st).width_level = arg3;
    server__tx_key(st, (ben::String("Width ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2054LL) + arg3));
    return (ben::String("Width ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(691);
  if ((act == ben::String("speed"))) {
    if ((arg1 == ben::String("lower"))) {
      ben::RsValue::field_or_status(st).lower_speed = arg3;
    } else {
      if ((arg1 == ben::String("upper"))) {
        ben::RsValue::field_or_status(st).upper_speed = arg3;
      } else {
        ben::RsValue::field_or_status(st).upper_speed = arg3;
        ben::RsValue::field_or_status(st).lower_speed = arg3;
      }
    }
    server__tx_key(st, (ben::String("Speed ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2058LL) + arg3));
    return (ben::String("Speed ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(702);
  if ((act == ben::String("airbag_all_off"))) {
    ben::RsValue::field_or_status(st).air_all_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_shoulder_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_arm_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_back_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_hip_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_leg_level = static_cast<int64_t>(0LL);
    ben::RsValue::field_or_status(st).air_foot_level = static_cast<int64_t>(0LL);
    server__tx_key(st, ben::String("Airbags All Off"), static_cast<int64_t>(0x2060LL));
    return ben::String("All airbags off");
  }
  BEN_TRACE_LINE(713);
  if ((act == ben::String("airbag_level"))) {
    if ((arg1 == ben::String("all"))) {
      ben::RsValue::field_or_status(st).air_all_level = arg3;
      ben::RsValue::field_or_status(st).air_shoulder_level = arg3;
      ben::RsValue::field_or_status(st).air_arm_level = arg3;
      ben::RsValue::field_or_status(st).air_back_level = arg3;
      ben::RsValue::field_or_status(st).air_hip_level = arg3;
      ben::RsValue::field_or_status(st).air_leg_level = arg3;
      ben::RsValue::field_or_status(st).air_foot_level = arg3;
    } else {
      if ((arg1 == ben::String("shoulder"))) {
        ben::RsValue::field_or_status(st).air_shoulder_level = arg3;
      } else {
        if ((arg1 == ben::String("arm"))) {
          ben::RsValue::field_or_status(st).air_arm_level = arg3;
        } else {
          if ((arg1 == ben::String("back"))) {
            ben::RsValue::field_or_status(st).air_back_level = arg3;
          } else {
            if ((arg1 == ben::String("hips"))) {
              ben::RsValue::field_or_status(st).air_hip_level = arg3;
            } else {
              if ((arg1 == ben::String("leg"))) {
                ben::RsValue::field_or_status(st).air_leg_level = arg3;
              } else {
                if ((arg1 == ben::String("foot"))) {
                  ben::RsValue::field_or_status(st).air_foot_level = arg3;
                }
              }
            }
          }
        }
      }
    }
    server__tx_key(st, (ben::String("Airbag ") + ben::to_str(arg1) + ben::String(" -> ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2061LL) + arg3));
    return (ben::String("Airbag ") + ben::to_str(arg1) + ben::String(" level ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(737);
  if ((act == ben::String("foot_rollers"))) {
    ben::RsValue::field_or_status(st).foot_roller_speed = arg3;
    ben::RsValue::field_or_status(st).foot_roller_on = (arg3 > static_cast<int64_t>(0LL));
    server__tx_key(st, (ben::String("Foot Rollers ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2070LL) + arg3));
    return (ben::String("Foot rollers ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(743);
  if ((act == ben::String("calf_rollers"))) {
    ben::RsValue::field_or_status(st).calf_roller_speed = arg3;
    server__tx_key(st, (ben::String("Calf Rollers ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2074LL) + arg3));
    return (ben::String("Calf rollers ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(748);
  if ((act == ben::String("heat"))) {
    if ((arg1 == ben::String("back"))) {
      ben::RsValue::field_or_status(st).heat_back = arg3;
    } else {
      if ((arg1 == ben::String("foot"))) {
        ben::RsValue::field_or_status(st).heat_foot = arg3;
      } else {
        if ((arg1 == ben::String("calf"))) {
          ben::RsValue::field_or_status(st).heat_calf = arg3;
        } else {
          ben::RsValue::field_or_status(st).heat_all = arg3;
          ben::RsValue::field_or_status(st).heat_back = arg3;
          ben::RsValue::field_or_status(st).heat_foot = arg3;
        }
      }
    }
    server__tx_key(st, (ben::String("Heat ") + ben::to_str(arg1) + ben::String(" -> ") + ben::to_str(arg3)), (static_cast<int64_t>(0x2078LL) + arg3));
    return (ben::String("Heat ") + ben::to_str(arg1) + ben::String(" level ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(762);
  if ((act == ben::String("volume"))) {
    ben::RsValue::field_or_status(st).volume = arg3;
    server__tx_key(st, (ben::String("Volume ") + ben::to_str(arg3)), (static_cast<int64_t>(0x20A0LL) + arg3));
    return (ben::String("Volume ") + ben::to_str(arg3));
  }
  BEN_TRACE_LINE(767);
  if ((act == ben::String("led"))) {
    ben::RsValue::field_or_status(st).led_on = (!ben::RsValue::field_or_status(st).led_on);
    server__tx_key(st, ben::String("LED Lights"), static_cast<int64_t>(0x20A8LL));
    return ben::String("LED toggled");
  }
  BEN_TRACE_LINE(772);
  if ((act == ben::String("sleep"))) {
    ben::RsValue::field_or_status(st).sleep_mode = (!ben::RsValue::field_or_status(st).sleep_mode);
    server__tx_key(st, ben::String("Sleep Mode"), static_cast<int64_t>(0x20A9LL));
    return ben::String("Sleep mode toggled");
  }
  BEN_TRACE_LINE(777);
  if ((act == ben::String("voice"))) {
    ben::RsValue::field_or_status(st).voice_control = (!ben::RsValue::field_or_status(st).voice_control);
    server__tx_key(st, ben::String("Voice Control"), static_cast<int64_t>(0x20AALL));
    return ben::String("Voice control toggled");
  }
  BEN_TRACE_LINE(782);
  if ((act == ben::String("rocking"))) {
    ben::RsValue::field_or_status(st).rocking_chair = (!ben::RsValue::field_or_status(st).rocking_chair);
    server__tx_key(st, ben::String("Rocking Chair"), static_cast<int64_t>(0x20ABLL));
    return ben::String("Rocking chair toggled");
  }
  BEN_TRACE_LINE(787);
  if ((act == ben::String("child_lock"))) {
    ben::RsValue::field_or_status(st).child_lock = (!ben::RsValue::field_or_status(st).child_lock);
    server__tx_key(st, ben::String("Child Lock"), static_cast<int64_t>(0x20ACLL));
    return ben::String("Child lock toggled");
  }
  BEN_TRACE_LINE(792);
  return ben::String("");
}

ben::String server__state_snapshot_json(const ImperialState& st) {
  BEN_TRACE_FN("server__state_snapshot_json", "src/server.ben", 794);
  BEN_TRACE_LINE(795);
  auto s = ben::RsValue::field_or_status(st);
  BEN_TRACE_LINE(796);
  auto lq = st.link_quality;
  BEN_TRACE_LINE(797);
  ben::Array<ben::String> rout_items;
  BEN_TRACE_LINE(798);
  { auto __ben_iter = st.routines;
  for (const auto& r : __ben_iter) {
    rout_items.push_back(json__obj(ben::make_arr_or_tup(json__kv(ben::String("id"), r.id), json__kv(ben::String("name"), r.name), json__kv(ben::String("description"), r.description), json__kv_bool(ben::String("power_off_at_end"), r.power_off_at_end), json__kv_int(ben::String("total_secs"), chair_proto__routine_total_secs(r)), json__kv_int(ben::String("step_count"), __ben_field_or_len(r.steps)))));
  } }
  BEN_TRACE_LINE(807);
  ben::Array<ben::String> cap_items;
  BEN_TRACE_LINE(808);
  { auto __ben_iter = st.captures;
  for (const auto& c : __ben_iter) {
    cap_items.push_back(json__obj(ben::make_arr_or_tup(json__kv(ben::String("id"), c.id), json__kv_int(ben::String("program_id"), c.program_id), json__kv(ben::String("program_name"), c.program_name), json__kv_int(ben::String("duration_secs"), c.duration_secs), json__kv_int(ben::String("sample_count"), c.sample_count), json__kv_int(ben::String("stage_count"), c.stage_count))));
  } }
  BEN_TRACE_LINE(817);
  auto status_json = json__obj(ben::make_arr_or_tup(json__kv_bool(ben::String("powered_on"), s.powered_on), json__kv_bool(ben::String("paused"), s.paused), json__kv_int(ben::String("remain_seconds"), s.remain_seconds), json__kv_int(ben::String("elapsed_seconds"), s.elapsed_seconds), json__kv_int(ben::String("auto_program_id"), s.auto_program_id), json__kv_int(ben::String("upper_manual_mode"), s.upper_manual_mode), json__kv_int(ben::String("lower_manual_mode"), s.lower_manual_mode), json__kv_int(ben::String("upper_focus_zone"), s.upper_focus_zone), json__kv_int(ben::String("lower_focus_zone"), s.lower_focus_zone), json__kv_int(ben::String("width_level"), s.width_level), json__kv_int(ben::String("upper_speed"), s.upper_speed), json__kv_int(ben::String("lower_speed"), s.lower_speed), json__kv_int(ben::String("strength_4d"), s.strength_4d), json__kv_int(ben::String("zero_gravity"), s.zero_gravity), json__kv_int(ben::String("heat_back"), s.heat_back), json__kv_int(ben::String("heat_foot"), s.heat_foot), json__kv_int(ben::String("air_all_level"), s.air_all_level), json__kv_int(ben::String("foot_roller_speed"), s.foot_roller_speed), json__kv_int(ben::String("calf_roller_speed"), s.calf_roller_speed), json__kv_int(ben::String("upper_track_pct"), chair_proto__upper_track_pct(s.mechs.upper_track)), json__kv_int(ben::String("lower_track_pct"), chair_proto__lower_track_pct(s.mechs.lower_track)), json__kv_int(ben::String("volume"), s.volume), json__kv_bool(ben::String("led_on"), s.led_on), json__kv_bool(ben::String("sleep_mode"), s.sleep_mode), json__kv_bool(ben::String("pinch_triggered"), chair_proto__pinch_any_triggered(s.pinch))));
  BEN_TRACE_LINE(844);
  auto link_json = json__obj(ben::make_arr_or_tup(json__kv_int(ben::String("rssi_dbm"), lq.rssi_dbm), json__kv_int(ben::String("rtt_ms"), lq.rtt_ms), json__kv_int(ben::String("packet_success_pct"), lq.packet_success_pct), json__kv_int(ben::String("bars"), lq.bars), json__kv(ben::String("label"), lq.label), json__kv_int(ben::String("rx_frames"), lq.rx_frames)));
  BEN_TRACE_LINE(852);
  return json__obj(ben::make_arr_or_tup(json__kv(ben::String("connection"), st.connection), json__kv_bool(ben::String("demo_mode"), st.demo_mode), json__kv_bool(ben::String("read_only"), st.read_only), json__kv(ben::String("connected_device_name"), st.connected_device_name), json__kv(ben::String("connected_address"), st.connected_address), json__kv(ben::String("last_error"), st.last_error), (ben::String("\"link_quality\":") + ben::to_str(link_json)), (ben::String("\"status\":") + ben::to_str(status_json)), (ben::String("\"routines\":") + ben::to_str(json__arr(rout_items))), (ben::String("\"captures\":") + ben::to_str(json__arr(cap_items)))));
}

ben::String server__build_web_spa_html(const ImperialState& st) {
  BEN_TRACE_FN("server__build_web_spa_html", "src/server.ben", 865);
  BEN_TRACE_LINE(866);
  auto app = web__web_app_new();
  BEN_TRACE_LINE(867);
  auto root = web__web_el(app, ben::String("div"), ben::String(""));
  BEN_TRACE_LINE(868);
  web__web_attr(app, root, ben::String("class"), ben::String("app-shell"));
  BEN_TRACE_LINE(869);
  auto hdr = web__web_el(app, ben::String("header"), ben::String(""));
  BEN_TRACE_LINE(870);
  web__web_attr(app, hdr, ben::String("class"), ben::String("topbar"));
  BEN_TRACE_LINE(871);
  auto title = web__web_el(app, ben::String("h1"), (ben::String("Ultra Imperial · ") + ben::to_str(st.connected_device_name)));
  BEN_TRACE_LINE(872);
  web__web_append(app, hdr, title);
  BEN_TRACE_LINE(873);
  web__web_append(app, root, hdr);
  BEN_TRACE_LINE(874);
  auto main = web__web_el(app, ben::String("main"), ben::String(""));
  BEN_TRACE_LINE(875);
  auto p = web__web_el(app, ben::String("p"), (ben::String("Mode: ") + ben::to_str(chair_proto__auto_program_display_name(ben::RsValue::field_or_status(st).auto_program_id)) + ben::String(" | ZG: ") + ben::to_str(ben::RsValue::field_or_status(st).zero_gravity) + ben::String(" | 4D: ") + ben::to_str(ben::RsValue::field_or_status(st).strength_4d)));
  BEN_TRACE_LINE(876);
  web__web_append(app, main, p);
  BEN_TRACE_LINE(877);
  auto btn_stop = web__web_el(app, ben::String("button"), ben::String("Emergency STOP"));
  BEN_TRACE_LINE(878);
  web__web_on_click(app, btn_stop, ben::String("emergency_stop"));
  BEN_TRACE_LINE(879);
  web__web_append(app, main, btn_stop);
  BEN_TRACE_LINE(880);
  web__web_append(app, root, main);
  BEN_TRACE_LINE(881);
  return web__web_render_page(app, root, ben::String("Ultra Imperial Chair Controller"), ben::String(""));
}

ben::String server__http_response(const ben::String& status, const ben::String& ctype, const ben::String& body) {
  BEN_TRACE_FN("server__http_response", "src/server.ben", 883);
  BEN_TRACE_LINE(884);
  return (ben::String("HTTP/1.1 ") + ben::to_str(status) + ben::String("\r\nContent-Type: ") + ben::to_str(ctype) + ben::String("\r\nContent-Length: ") + ben::to_str(__ben_field_or_len(body)) + ben::String("\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n") + ben::to_str(body));
}

ben::String server__extract_json_val(const ben::String& body, const ben::String& key) {
  BEN_TRACE_FN("server__extract_json_val", "src/server.ben", 886);
  BEN_TRACE_LINE(887);
  auto needle = (ben::String("\"") + ben::to_str(key) + ben::String("\""));
  BEN_TRACE_LINE(888);
  auto n = __ben_field_or_len(body);
  BEN_TRACE_LINE(889);
  auto nl = __ben_field_or_len(needle);
  BEN_TRACE_LINE(890);
  int64_t pos = (-static_cast<int64_t>(1LL));
  BEN_TRACE_LINE(891);
  int64_t i = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(892);
  while (((i + nl) <= n)) {
    auto matched = true;
    int64_t k = static_cast<int64_t>(0LL);
    while ((k < nl)) {
      if ((ben::str_byte_at(body, (i + k)) != ben::str_byte_at(needle, k))) {
        matched = false;
        break;
      }
      k += static_cast<int64_t>(1LL);
    }
    if (matched) {
      auto j = (i + nl);
      while (((j < n) && ((((ben::str_byte_at(body, j) == static_cast<int64_t>(32LL)) || (ben::str_byte_at(body, j) == static_cast<int64_t>(9LL))) || (ben::str_byte_at(body, j) == static_cast<int64_t>(10LL))) || (ben::str_byte_at(body, j) == static_cast<int64_t>(13LL))))) {
        j += static_cast<int64_t>(1LL);
      }
      if (((j < n) && (ben::str_byte_at(body, j) == static_cast<int64_t>(58LL)))) {
        pos = (j + static_cast<int64_t>(1LL));
        break;
      }
    }
    i += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(908);
  if ((pos < static_cast<int64_t>(0LL))) {
    return ben::String("");
  }
  BEN_TRACE_LINE(910);
  while (((pos < n) && ((((ben::str_byte_at(body, pos) == static_cast<int64_t>(32LL)) || (ben::str_byte_at(body, pos) == static_cast<int64_t>(9LL))) || (ben::str_byte_at(body, pos) == static_cast<int64_t>(10LL))) || (ben::str_byte_at(body, pos) == static_cast<int64_t>(13LL))))) {
    pos += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(912);
  if ((pos >= n)) {
    return ben::String("");
  }
  BEN_TRACE_LINE(914);
  if ((ben::str_byte_at(body, pos) == static_cast<int64_t>(34LL))) {
    pos += static_cast<int64_t>(1LL);
    auto start = pos;
    while (((pos < n) && (ben::str_byte_at(body, pos) != static_cast<int64_t>(34LL)))) {
      pos += static_cast<int64_t>(1LL);
    }
    return ben::ben_slice(body, start, pos);
  }
  BEN_TRACE_LINE(920);
  auto start = pos;
  BEN_TRACE_LINE(921);
  while ((pos < n)) {
    auto b = ben::str_byte_at(body, pos);
    if (((((((b == static_cast<int64_t>(44LL)) || (b == static_cast<int64_t>(125LL))) || (b == static_cast<int64_t>(93LL))) || (b == static_cast<int64_t>(32LL))) || (b == static_cast<int64_t>(10LL))) || (b == static_cast<int64_t>(13LL)))) {
      break;
    }
    pos += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(926);
  return ben::ben_slice(body, start, pos);
}

ben::String server__dispatch_http_action(ImperialState& st, const ben::String& body) {
  BEN_TRACE_FN("server__dispatch_http_action", "src/server.ben", 928);
  BEN_TRACE_LINE(929);
  auto raw_act = server__extract_json_val(body, ben::String("action"));
  BEN_TRACE_LINE(930);
  auto act = raw_act;
  BEN_TRACE_LINE(931);
  auto arg1 = ben::String("");
  BEN_TRACE_LINE(932);
  auto arg2 = ben::String("");
  BEN_TRACE_LINE(933);
  int64_t arg3 = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(934);
  if (((act == ben::String("EmergencyStop")) || (act == ben::String("emergency_stop")))) {
    act = ben::String("emergency_stop");
  } else {
    if (((act == ben::String("SetReadOnly")) || (act == ben::String("set_read_only")))) {
      act = ben::String("set_read_only");
      arg1 = server__extract_json_val(body, ben::String("read_only"));
    } else {
      if (((act == ben::String("Scan")) || (act == ben::String("scan")))) {
        act = ben::String("scan");
      } else {
        if (((act == ben::String("Connect")) || (act == ben::String("connect")))) {
          act = ben::String("connect");
          arg1 = server__extract_json_val(body, ben::String("address"));
        } else {
          if (((act == ben::String("Disconnect")) || (act == ben::String("disconnect")))) {
            act = ben::String("disconnect");
          } else {
            if (((act == ben::String("QueryBoardFirmware")) || (act == ben::String("query_firmware")))) {
              act = ben::String("query_firmware");
            } else {
              if (((act == ben::String("Power")) || (act == ben::String("power")))) {
                act = ben::String("power");
                arg1 = server__extract_json_val(body, ben::String("on"));
              } else {
                if (((act == ben::String("Pause")) || (act == ben::String("pause")))) {
                  act = ben::String("pause");
                  arg1 = server__extract_json_val(body, ben::String("paused"));
                } else {
                  if (((act == ben::String("ZeroGravity")) || (act == ben::String("zero_g")))) {
                    act = ben::String("zero_g");
                    arg3 = string__parse_i64(server__extract_json_val(body, ben::String("position")), static_cast<int64_t>(1LL));
                  } else {
                    if (((act == ben::String("AutoProgram")) || (act == ben::String("auto_prog")))) {
                      act = ben::String("auto_prog");
                      arg3 = string__parse_i64(server__extract_json_val(body, ben::String("program_id")), static_cast<int64_t>(1LL));
                    } else {
                      if (((act == ben::String("UpperTechnique")) || (act == ben::String("upper_tech")))) {
                        act = ben::String("upper_tech");
                        arg3 = string__parse_i64(server__extract_json_val(body, ben::String("technique")), static_cast<int64_t>(1LL));
                      } else {
                        if (((act == ben::String("LowerTechnique")) || (act == ben::String("lower_tech")))) {
                          act = ben::String("lower_tech");
                          arg3 = string__parse_i64(server__extract_json_val(body, ben::String("technique")), static_cast<int64_t>(1LL));
                        } else {
                          if (((act == ben::String("Strength4D")) || (act == ben::String("strength_4d")))) {
                            act = ben::String("strength_4d");
                            arg3 = string__parse_i64(server__extract_json_val(body, ben::String("level")), static_cast<int64_t>(3LL));
                          } else {
                            if (((act == ben::String("Width")) || (act == ben::String("width")))) {
                              act = ben::String("width");
                              arg3 = string__parse_i64(server__extract_json_val(body, ben::String("width")), static_cast<int64_t>(2LL));
                            } else {
                              if (((act == ben::String("Speed")) || (act == ben::String("speed")))) {
                                act = ben::String("speed");
                                arg1 = server__extract_json_val(body, ben::String("mech")).to_lower();
                                arg3 = string__parse_i64(server__extract_json_val(body, ben::String("level")), static_cast<int64_t>(3LL));
                              } else {
                                if (((act == ben::String("FocusZone")) || (act == ben::String("focus_zone")))) {
                                  act = ben::String("focus_zone");
                                  arg1 = server__extract_json_val(body, ben::String("mech")).to_lower();
                                  arg3 = string__parse_i64(server__extract_json_val(body, ben::String("zone")), static_cast<int64_t>(1LL));
                                } else {
                                  if (((act == ben::String("AirbagStrength")) || (act == ben::String("airbag_level")))) {
                                    act = ben::String("airbag_level");
                                    arg1 = server__extract_json_val(body, ben::String("zone")).to_lower();
                                    arg3 = string__parse_i64(server__extract_json_val(body, ben::String("level")), static_cast<int64_t>(3LL));
                                  } else {
                                    if ((act == ben::String("AirbagToggle"))) {
                                      auto on_s = server__extract_json_val(body, ben::String("on"));
                                      if ((on_s == ben::String("false"))) {
                                        act = ben::String("airbag_all_off");
                                      } else {
                                        act = ben::String("airbag_level");
                                        arg1 = server__extract_json_val(body, ben::String("zone")).to_lower();
                                        arg3 = static_cast<int64_t>(3LL);
                                      }
                                    } else {
                                      if (((act == ben::String("Heat")) || (act == ben::String("heat")))) {
                                        act = ben::String("heat");
                                        arg1 = server__extract_json_val(body, ben::String("zone")).to_lower();
                                        arg3 = string__parse_i64(server__extract_json_val(body, ben::String("level")), static_cast<int64_t>(1LL));
                                      } else {
                                        if (((act == ben::String("FootRollers")) || (act == ben::String("foot_rollers")))) {
                                          act = ben::String("foot_rollers");
                                          arg3 = string__parse_i64(server__extract_json_val(body, ben::String("speed")), static_cast<int64_t>(1LL));
                                        } else {
                                          if (((act == ben::String("CalfRollers")) || (act == ben::String("calf_rollers")))) {
                                            act = ben::String("calf_rollers");
                                            arg3 = string__parse_i64(server__extract_json_val(body, ben::String("speed")), static_cast<int64_t>(1LL));
                                          } else {
                                            if (((act == ben::String("SessionTimer")) || (act == ben::String("timer")))) {
                                              act = ben::String("timer");
                                              arg3 = string__parse_i64(server__extract_json_val(body, ben::String("minutes")), static_cast<int64_t>(20LL));
                                            } else {
                                              if (((act == ben::String("Volume")) || (act == ben::String("volume")))) {
                                                act = ben::String("volume");
                                                arg3 = string__parse_i64(server__extract_json_val(body, ben::String("level")), static_cast<int64_t>(4LL));
                                              } else {
                                                if (((act == ben::String("StartRoutine")) || (act == ben::String("start_routine")))) {
                                                  act = ben::String("start_routine");
                                                  arg1 = server__extract_json_val(body, ben::String("routine_id"));
                                                } else {
                                                  if (((act == ben::String("PauseRoutine")) || (act == ben::String("pause_routine")))) {
                                                    act = ben::String("pause_routine");
                                                  } else {
                                                    if (((act == ben::String("ResumeRoutine")) || (act == ben::String("resume_routine")))) {
                                                      act = ben::String("resume_routine");
                                                    } else {
                                                      if (((act == ben::String("StopRoutine")) || (act == ben::String("stop_routine")))) {
                                                        act = ben::String("stop_routine");
                                                      } else {
                                                        if (((act == ben::String("NextRoutineStep")) || (act == ben::String("next_routine_step")))) {
                                                          act = ben::String("next_routine_step");
                                                        } else {
                                                          if (((act == ben::String("StartPassiveCapture")) || (act == ben::String("start_passive_capture")))) {
                                                            act = ben::String("start_passive_capture");
                                                          } else {
                                                            if (((act == ben::String("StopCapture")) || (act == ben::String("stop_capture")))) {
                                                              act = ben::String("stop_capture");
                                                            } else {
                                                              if (((act == ben::String("StartBatchCapture")) || (act == ben::String("start_batch_capture")))) {
                                                                act = ben::String("start_batch_capture");
                                                              } else {
                                                                if (((act == ben::String("StartTelemetryProbe")) || (act == ben::String("start_probe_airbags")))) {
                                                                  act = ben::String("start_probe_airbags");
                                                                } else {
                                                                  if (((act == ben::String("SetAutoCapture")) || (act == ben::String("set_auto_capture")))) {
                                                                    act = ben::String("set_auto_capture");
                                                                    arg1 = server__extract_json_val(body, ben::String("enabled"));
                                                                  } else {
                                                                    if (((act == ben::String("DeleteCapture")) || (act == ben::String("delete_capture")))) {
                                                                      act = ben::String("delete_capture");
                                                                      arg1 = server__extract_json_val(body, ben::String("capture_id"));
                                                                    } else {
                                                                      if (((act == ben::String("TransformCapture")) || (act == ben::String("rebuild_capture")))) {
                                                                        act = ben::String("rebuild_capture");
                                                                        arg1 = server__extract_json_val(body, ben::String("capture_id"));
                                                                      } else {
                                                                        if (((act == ben::String("DeleteRoutine")) || (act == ben::String("delete_routine")))) {
                                                                          act = ben::String("delete_routine");
                                                                          arg1 = server__extract_json_val(body, ben::String("routine_id"));
                                                                        } else {
                                                                          if (raw_act.empty()) {
                                                                            act = ben::String("emergency_stop");
                                                                          }
                                                                        }
                                                                      }
                                                                    }
                                                                  }
                                                                }
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                    }
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  BEN_TRACE_LINE(1041);
  return server__state_apply_action(st, act, arg1, arg2, arg3);
}

ben::String server__handle_http_request(ImperialState& st, const ben::String& req) {
  BEN_TRACE_FN("server__handle_http_request", "src/server.ben", 1043);
  BEN_TRACE_LINE(1044);
  auto first_line = ben::String("");
  BEN_TRACE_LINE(1045);
  { auto __ben_iter = ben::RsValue::field_or_lines(req);
  for (const auto& ln : __ben_iter) {
    first_line = ln.trim();
    break;
  } }
  BEN_TRACE_LINE(1048);
  auto parts = ben::str_split(first_line, ben::String(" "));
  BEN_TRACE_LINE(1049);
  if ((__ben_field_or_len(parts) < static_cast<int64_t>(2LL))) {
    return server__http_response(ben::String("400 Bad Request"), ben::String("text/plain"), ben::String("Bad Request"));
  }
  BEN_TRACE_LINE(1051);
  auto method = ben::get_idx<0>(parts);
  BEN_TRACE_LINE(1052);
  auto path = ben::get_idx<1>(parts);
  BEN_TRACE_LINE(1054);
  if (((method == ben::String("GET")) && ((path == ben::String("/")) || (path == ben::String("/index.html"))))) {
    return server__http_response(ben::String("200 OK"), ben::String("text/html; charset=utf-8"), server__build_web_spa_html(st));
  }
  BEN_TRACE_LINE(1057);
  if (((method == ben::String("GET")) && (path == ben::String("/api/snapshot")))) {
    return server__http_response(ben::String("200 OK"), ben::String("application/json"), server__state_snapshot_json(st));
  }
  BEN_TRACE_LINE(1060);
  if (((method == ben::String("GET")) && (path == ben::String("/api/auth/me")))) {
    auto body = json__obj(ben::make_arr_or_tup(json__kv_bool(ben::String("auth_enabled"), st.auth_enabled), json__kv_bool(ben::String("authenticated"), st.logged_in), json__kv(ben::String("username"), st.auth_user)));
    return server__http_response(ben::String("200 OK"), ben::String("application/json"), body);
  }
  BEN_TRACE_LINE(1064);
  if (((method == ben::String("POST")) && (path == ben::String("/api/auth/login")))) {
    st.logged_in = true;
    auto body = json__obj(ben::make_arr_or_tup(json__kv_bool(ben::String("ok"), true), json__kv(ben::String("username"), st.auth_user)));
    return server__http_response(ben::String("200 OK"), ben::String("application/json"), body);
  }
  BEN_TRACE_LINE(1069);
  if (((method == ben::String("POST")) && (path == ben::String("/api/auth/logout")))) {
    st.logged_in = false;
    return server__http_response(ben::String("200 OK"), ben::String("application/json"), json__obj([&]() { auto _v0 = json__kv_bool(ben::String("ok"), true); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(1073);
  if (((method == ben::String("POST")) && (path == ben::String("/api/auth/credentials")))) {
    return server__http_response(ben::String("200 OK"), ben::String("application/json"), json__obj(ben::make_arr_or_tup(json__kv_bool(ben::String("ok"), true), json__kv(ben::String("username"), st.auth_user))));
  }
  BEN_TRACE_LINE(1076);
  if (((method == ben::String("GET")) && ben::str_starts_with(path, ben::String("/api/captures/")))) {
    auto cid = ben::ben_slice(path, static_cast<int64_t>(14LL), static_cast<int64_t>(path.size()));
    { auto __ben_iter = st.captures;
    for (const auto& c : __ben_iter) {
      if ((c.id == cid)) {
        return server__http_response(ben::String("200 OK"), ben::String("application/json"), json__obj(ben::make_arr_or_tup(json__kv(ben::String("id"), c.id), json__kv(ben::String("program_name"), c.program_name), json__kv_int(ben::String("duration_secs"), c.duration_secs))));
      }
    } }
    return server__http_response(ben::String("404 Not Found"), ben::String("application/json"), json__obj([&]() { auto _v0 = json__kv(ben::String("error"), ben::String("Capture not found")); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(1083);
  if (((method == ben::String("POST")) && (path == ben::String("/api/action")))) {
    auto body_part = ben::String("");
    if (ben::contains_any(req, ben::String("\r\n\r\n"))) {
      auto segs = ben::str_split(req, ben::String("\r\n\r\n"));
      if ((__ben_field_or_len(segs) > static_cast<int64_t>(1LL))) {
        body_part = ben::get_idx<1>(segs);
      }
    }
    auto msg = server__dispatch_http_action(st, body_part);
    auto ok = st.last_error.empty();
    return server__http_response(ben::String("200 OK"), ben::String("application/json"), json__obj(ben::make_arr_or_tup(json__kv_bool(ben::String("ok"), ok), json__kv(ben::String("message"), msg))));
  }
  BEN_TRACE_LINE(1093);
  if (((method == ben::String("GET")) && (path == ben::String("/ws")))) {
    return ben::String("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n");
  }
  BEN_TRACE_LINE(1097);
  return server__http_response(ben::String("404 Not Found"), ben::String("application/json"), json__obj([&]() { auto _v0 = json__kv(ben::String("error"), ben::String("Not found")); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
}

int64_t server__tcp_sext(int64_t v) {
  BEN_TRACE_FN("server__tcp_sext", "src/server.ben", 1099);
  BEN_TRACE_LINE(1100);
  auto u = (v & static_cast<int64_t>(4294967295LL));
  BEN_TRACE_LINE(1101);
  if ((u >= static_cast<int64_t>(2147483648LL))) {
    return (u - static_cast<int64_t>(4294967296LL));
  }
  BEN_TRACE_LINE(1103);
  return u;
}

int64_t server__tcp_listen(const ben::String& host, int64_t port) {
  BEN_TRACE_FN("server__tcp_listen", "src/server.ben", 1105);
  BEN_TRACE_LINE(1106);
  {
    auto h = ben::ffi_dlopen(ben::String(""));
    auto fn_socket = ben::ffi_dlsym(h, ben::String("socket"));
    auto fn_setsockopt = ben::ffi_dlsym(h, ben::String("setsockopt"));
    auto fn_inet_pton = ben::ffi_dlsym(h, ben::String("inet_pton"));
    auto fn_bind = ben::ffi_dlsym(h, ben::String("bind"));
    auto fn_listen = ben::ffi_dlsym(h, ben::String("listen"));
    auto fn_close = ben::ffi_dlsym(h, ben::String("close"));
    auto fd = server__tcp_sext(ben::ffi_call3(fn_socket, static_cast<int64_t>(2LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL)));
    if ((fd < static_cast<int64_t>(0LL))) {
      return (-static_cast<int64_t>(1LL));
    }
    auto opt = ben::ffi_alloc(static_cast<int64_t>(8LL));
    ben::ffi_write_i32(opt, static_cast<int64_t>(0LL), static_cast<int64_t>(1LL));
    (void)(ben::ffi_call5(fn_setsockopt, fd, static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), opt, static_cast<int64_t>(4LL)));
    ben::ffi_free(opt);
    auto addr = ben::ffi_alloc(static_cast<int64_t>(16LL));
    ben::ffi_memset(addr, static_cast<int64_t>(0LL), static_cast<int64_t>(16LL));
    ben::ffi_write_u8(addr, static_cast<int64_t>(0LL), static_cast<int64_t>(2LL));
    ben::ffi_write_u8(addr, static_cast<int64_t>(2LL), ((port >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(255LL)));
    ben::ffi_write_u8(addr, static_cast<int64_t>(3LL), (port & static_cast<int64_t>(255LL)));
    if (((__ben_field_or_len(host) > static_cast<int64_t>(0LL)) && (host != ben::String("0.0.0.0")))) {
      (void)(ben::ffi_call3(fn_inet_pton, static_cast<int64_t>(2LL), ben::ffi_cstr(host), (addr + static_cast<int64_t>(4LL))));
    }
    auto br = server__tcp_sext(ben::ffi_call3(fn_bind, fd, addr, static_cast<int64_t>(16LL)));
    ben::ffi_free(addr);
    if ((br < static_cast<int64_t>(0LL))) {
      (void)(ben::ffi_call1(fn_close, fd));
      return (-static_cast<int64_t>(1LL));
    }
    auto lr = server__tcp_sext(ben::ffi_call2(fn_listen, fd, static_cast<int64_t>(64LL)));
    if ((lr < static_cast<int64_t>(0LL))) {
      (void)(ben::ffi_call1(fn_close, fd));
      return (-static_cast<int64_t>(1LL));
    }
    return fd;
  }
  BEN_TRACE_LINE(1138);
  return (-static_cast<int64_t>(1LL));
}

int64_t server__tcp_accept(int64_t listen_fd) {
  BEN_TRACE_FN("server__tcp_accept", "src/server.ben", 1140);
  BEN_TRACE_LINE(1141);
  {
    auto h = ben::ffi_dlopen(ben::String(""));
    auto fn_accept = ben::ffi_dlsym(h, ben::String("accept"));
    return server__tcp_sext(ben::ffi_call3(fn_accept, listen_fd, static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)));
  }
  BEN_TRACE_LINE(1145);
  return (-static_cast<int64_t>(1LL));
}

int64_t server__run_http_server(ImperialState& st, const ben::String& bind_addr, int64_t port) {
  BEN_TRACE_FN("server__run_http_server", "src/server.ben", 1147);
  BEN_TRACE_LINE(1148);
  auto lfd = server__tcp_listen(bind_addr, port);
  BEN_TRACE_LINE(1149);
  if ((lfd < static_cast<int64_t>(0LL))) {
    ben::print((ben::String("Failed to bind ") + ben::to_str(bind_addr) + ben::String(":") + ben::to_str(port)));
    return static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(1152);
  ben::print((ben::String("Infinity Ultra Imperial Controller starting on http://") + ben::to_str(bind_addr) + ben::String(":") + ben::to_str(port)));
  BEN_TRACE_LINE(1153);
  ben::print(ben::String("Routes: GET /api/snapshot | POST /api/action | GET /ws | POST /api/auth/* | GET /api/captures/{id}"));
  BEN_TRACE_LINE(1154);
  auto safety_lbl = ben::String("CONTROL ENABLED");
  BEN_TRACE_LINE(1155);
  if (st.read_only) {
    safety_lbl = ben::String("READ-ONLY");
  }
  BEN_TRACE_LINE(1157);
  ben::print((ben::String("Safety mode: ") + ben::to_str(safety_lbl) + ben::String(" | Demo: ") + ben::to_str(st.demo_mode)));
  BEN_TRACE_LINE(1158);
  while (true) {
    auto cfd = server__tcp_accept(lfd);
    if ((cfd >= static_cast<int64_t>(0LL))) {
      auto req = net__net_read(cfd, static_cast<int64_t>(8192LL));
      if ((!req.empty())) {
        server__state_tick(st);
        auto resp = server__handle_http_request(st, req);
        (void)(net__net_write(cfd, resp));
      }
      net__net_close(cfd);
    }
  }
  BEN_TRACE_LINE(1167);
  net__net_close(lfd);
  BEN_TRACE_LINE(1168);
  return static_cast<int64_t>(0LL);
}

