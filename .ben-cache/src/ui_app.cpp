#include "ben_common.hpp"

UiViewState ui_app__ui_view_state_new() {
  BEN_TRACE_FN("ui_app__ui_view_state_new", "src/ui_app.ben", 22);
  BEN_TRACE_LINE(23);
  return UiViewState{ben::String("home"), static_cast<int64_t>(0LL), ben::String("upper"), static_cast<int64_t>(0LL), ben::String(""), false, ben::String(""), ben::String("")};
}

Color ui_app__c_bg() {
  BEN_TRACE_FN("ui_app__c_bg", "src/ui_app.ben", 34);
  BEN_TRACE_LINE(35);
  return Color{static_cast<int64_t>(16LL), static_cast<int64_t>(19LL), static_cast<int64_t>(27LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_topbar() {
  BEN_TRACE_FN("ui_app__c_topbar", "src/ui_app.ben", 37);
  BEN_TRACE_LINE(38);
  return Color{static_cast<int64_t>(22LL), static_cast<int64_t>(26LL), static_cast<int64_t>(36LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_sidebar() {
  BEN_TRACE_FN("ui_app__c_sidebar", "src/ui_app.ben", 40);
  BEN_TRACE_LINE(41);
  return Color{static_cast<int64_t>(19LL), static_cast<int64_t>(22LL), static_cast<int64_t>(31LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_card() {
  BEN_TRACE_FN("ui_app__c_card", "src/ui_app.ben", 43);
  BEN_TRACE_LINE(44);
  return Color{static_cast<int64_t>(27LL), static_cast<int64_t>(32LL), static_cast<int64_t>(45LL), static_cast<int64_t>(245LL)};
}

Color ui_app__c_subcard() {
  BEN_TRACE_FN("ui_app__c_subcard", "src/ui_app.ben", 46);
  BEN_TRACE_LINE(47);
  return Color{static_cast<int64_t>(20LL), static_cast<int64_t>(25LL), static_cast<int64_t>(36LL), static_cast<int64_t>(235LL)};
}

Color ui_app__c_border() {
  BEN_TRACE_FN("ui_app__c_border", "src/ui_app.ben", 49);
  BEN_TRACE_LINE(50);
  return Color{static_cast<int64_t>(52LL), static_cast<int64_t>(62LL), static_cast<int64_t>(84LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_fg() {
  BEN_TRACE_FN("ui_app__c_fg", "src/ui_app.ben", 52);
  BEN_TRACE_LINE(53);
  return Color{static_cast<int64_t>(240LL), static_cast<int64_t>(243LL), static_cast<int64_t>(250LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_muted() {
  BEN_TRACE_FN("ui_app__c_muted", "src/ui_app.ben", 55);
  BEN_TRACE_LINE(56);
  return Color{static_cast<int64_t>(148LL), static_cast<int64_t>(160LL), static_cast<int64_t>(184LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_accent() {
  BEN_TRACE_FN("ui_app__c_accent", "src/ui_app.ben", 58);
  BEN_TRACE_LINE(59);
  return Color{static_cast<int64_t>(14LL), static_cast<int64_t>(165LL), static_cast<int64_t>(233LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_teal() {
  BEN_TRACE_FN("ui_app__c_teal", "src/ui_app.ben", 61);
  BEN_TRACE_LINE(62);
  return Color{static_cast<int64_t>(20LL), static_cast<int64_t>(184LL), static_cast<int64_t>(166LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_danger() {
  BEN_TRACE_FN("ui_app__c_danger", "src/ui_app.ben", 64);
  BEN_TRACE_LINE(65);
  return Color{static_cast<int64_t>(220LL), static_cast<int64_t>(53LL), static_cast<int64_t>(69LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_warn() {
  BEN_TRACE_FN("ui_app__c_warn", "src/ui_app.ben", 67);
  BEN_TRACE_LINE(68);
  return Color{static_cast<int64_t>(217LL), static_cast<int64_t>(119LL), static_cast<int64_t>(6LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_btn() {
  BEN_TRACE_FN("ui_app__c_btn", "src/ui_app.ben", 70);
  BEN_TRACE_LINE(71);
  return Color{static_cast<int64_t>(42LL), static_cast<int64_t>(49LL), static_cast<int64_t>(66LL), static_cast<int64_t>(255LL)};
}

Color ui_app__c_green() {
  BEN_TRACE_FN("ui_app__c_green", "src/ui_app.ben", 73);
  BEN_TRACE_LINE(74);
  return Color{static_cast<int64_t>(34LL), static_cast<int64_t>(197LL), static_cast<int64_t>(94LL), static_cast<int64_t>(255LL)};
}

El ui_app__pill_btn(const ben::String& label, const ben::String& action, bool active, int64_t w, int64_t h) {
  BEN_TRACE_FN("ui_app__pill_btn", "src/ui_app.ben", 76);
  BEN_TRACE_LINE(77);
  auto bg = ui_app__c_btn();
  BEN_TRACE_LINE(78);
  auto prim = false;
  BEN_TRACE_LINE(79);
  if (active) {
    bg = ui_app__c_accent();
    prim = true;
  }
  BEN_TRACE_LINE(82);
  return ui__ui_Button(label, w, h, static_cast<int64_t>(12LL), (h / static_cast<int64_t>(2LL)), static_cast<int64_t>(12LL), true, prim, true, true, bg, true, ui_app__c_fg(), action);
}

El ui_app__seg_btn(const ben::String& label, const ben::String& action, bool active) {
  BEN_TRACE_FN("ui_app__seg_btn", "src/ui_app.ben", 84);
  BEN_TRACE_LINE(85);
  auto bg = Color{static_cast<int64_t>(35LL), static_cast<int64_t>(41LL), static_cast<int64_t>(56LL), static_cast<int64_t>(255LL)};
  BEN_TRACE_LINE(86);
  if (active) {
    bg = ui_app__c_teal();
  }
  BEN_TRACE_LINE(88);
  return ui__ui_Button(label, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(10LL), static_cast<int64_t>(9LL), static_cast<int64_t>(12LL), true, active, true, true, bg, true, ui_app__c_fg(), action);
}

El ui_app__badge_pill(const ben::String& text, const Color& bg, const Color& fg) {
  BEN_TRACE_FN("ui_app__badge_pill", "src/ui_app.ben", 90);
  BEN_TRACE_LINE(91);
  return ui__ui_Button(text, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(9LL), static_cast<int64_t>(11LL), static_cast<int64_t>(11LL), true, false, true, true, bg, true, fg, ben::String(""));
}

El ui_app__sidebar_tab(const ben::String& label, const ben::String& badge, const ben::String& tab_id, const ben::String& active_tab) {
  BEN_TRACE_FN("ui_app__sidebar_tab", "src/ui_app.ben", 93);
  BEN_TRACE_LINE(94);
  auto is_act = (tab_id == active_tab);
  BEN_TRACE_LINE(95);
  auto bg = Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)};
  BEN_TRACE_LINE(96);
  auto fg = ui_app__c_muted();
  BEN_TRACE_LINE(97);
  auto is_bold = false;
  BEN_TRACE_LINE(98);
  if (is_act) {
    bg = Color{static_cast<int64_t>(14LL), static_cast<int64_t>(165LL), static_cast<int64_t>(233LL), static_cast<int64_t>(52LL)};
    fg = ui_app__c_fg();
    is_bold = true;
  }
  BEN_TRACE_LINE(102);
  ben::Array<El> kids = [&]() { auto _v0 = ui__ui_Label(label, static_cast<int64_t>(13LL), is_bold, false, static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), fg, (ben::String("tab:") + ben::to_str(tab_id))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }();
  BEN_TRACE_LINE(105);
  if ((!badge.empty())) {
    auto bbg = Color{static_cast<int64_t>(38LL), static_cast<int64_t>(45LL), static_cast<int64_t>(62LL), static_cast<int64_t>(255LL)};
    auto bfg = ui_app__c_muted();
    if (is_act) {
      bbg = Color{static_cast<int64_t>(14LL), static_cast<int64_t>(165LL), static_cast<int64_t>(233LL), static_cast<int64_t>(90LL)};
      bfg = ui_app__c_fg();
    }
    kids.push_back(ui_app__badge_pill(badge, bbg, bfg));
  }
  BEN_TRACE_LINE(112);
  return ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(8LL), static_cast<int64_t>(34LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(10LL), is_act, bg, (ben::String("tab:") + ben::to_str(tab_id)), kids);
}

El ui_app__build_signal_bars(int64_t bars) {
  BEN_TRACE_FN("ui_app__build_signal_bars", "src/ui_app.ben", 114);
  BEN_TRACE_LINE(115);
  auto c1 = Color{static_cast<int64_t>(64LL), static_cast<int64_t>(72LL), static_cast<int64_t>(90LL), static_cast<int64_t>(255LL)};
  BEN_TRACE_LINE(116);
  auto c2 = c1;
  BEN_TRACE_LINE(117);
  auto c3 = c1;
  BEN_TRACE_LINE(118);
  auto c4 = c1;
  BEN_TRACE_LINE(119);
  if ((bars >= static_cast<int64_t>(1LL))) {
    c1 = ui_app__c_green();
  }
  BEN_TRACE_LINE(121);
  if ((bars >= static_cast<int64_t>(2LL))) {
    c2 = ui_app__c_green();
  }
  BEN_TRACE_LINE(123);
  if ((bars >= static_cast<int64_t>(3LL))) {
    c3 = ui_app__c_green();
  }
  BEN_TRACE_LINE(125);
  if ((bars >= static_cast<int64_t>(4LL))) {
    c4 = ui_app__c_green();
  }
  BEN_TRACE_LINE(127);
  return ui__ui_Row(static_cast<int64_t>(2LL), static_cast<int64_t>(0LL), static_cast<int64_t>(16LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Column(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Row(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(5LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), true, c1, ben::String(""), {}))), ui__ui_Column(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Row(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(8LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), true, c2, ben::String(""), {}))), ui__ui_Column(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Row(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(11LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), true, c3, ben::String(""), {}))), ui__ui_Column(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Row(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), true, c4, ben::String(""), {})))));
}

El ui_app__build_topbar(const ImperialState& st, const UiViewState& vs) {
  BEN_TRACE_FN("ui_app__build_topbar", "src/ui_app.ben", 134);
  BEN_TRACE_LINE(135);
  auto dot_col = ui_app__c_muted();
  BEN_TRACE_LINE(136);
  auto conn_lbl = ben::String("Chair Disconnected");
  BEN_TRACE_LINE(137);
  if ((st.connection == ben::String("demo"))) {
    dot_col = ui_app__c_teal();
    conn_lbl = (ben::String("Demo Simulator · ") + ben::to_str(st.link_quality.rssi_dbm) + ben::String(" dBm · ") + ben::to_str(st.link_quality.rtt_ms) + ben::String("ms"));
  } else {
    if ((st.connection == ben::String("connected"))) {
      dot_col = ui_app__c_green();
      conn_lbl = (ben::to_str(st.hardware_info.model) + ben::String(" · ") + ben::to_str(st.link_quality.rssi_dbm) + ben::String(" dBm · ") + ben::to_str(st.link_quality.rtt_ms) + ben::String("ms"));
    } else {
      if ((st.connection == ben::String("scanning"))) {
        dot_col = ui_app__c_accent();
        conn_lbl = ben::String("Scanning BLE (0000fff0)...");
      }
    }
  }
  BEN_TRACE_LINE(147);
  auto safety_lbl = ben::String("Control Unlocked");
  BEN_TRACE_LINE(148);
  auto safety_bg = ui_app__c_teal();
  BEN_TRACE_LINE(149);
  if (st.read_only) {
    safety_lbl = ben::String("Read-Only Lock");
    safety_bg = ui_app__c_warn();
  }
  BEN_TRACE_LINE(153);
  auto menu_bg = ui_app__c_btn();
  BEN_TRACE_LINE(154);
  if (vs.quick_menu_open) {
    menu_bg = ui_app__c_accent();
  }
  BEN_TRACE_LINE(157);
  return ui__ui_Row(static_cast<int64_t>(10LL), static_cast<int64_t>(10LL), static_cast<int64_t>(54LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), true, ui_app__c_topbar(), ben::String("window:drag"), ben::make_arr_or_tup(ui__ui_Button(ben::String("●"), static_cast<int64_t>(24LL), static_cast<int64_t>(24LL), static_cast<int64_t>(2LL), static_cast<int64_t>(12LL), static_cast<int64_t>(13LL), true, false, true, true, Color{static_cast<int64_t>(30LL), static_cast<int64_t>(36LL), static_cast<int64_t>(50LL), static_cast<int64_t>(255LL)}, true, dot_col, ben::String("tab:device")), ui__ui_Column(static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), static_cast<int64_t>(290LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Ultra Imperial"), static_cast<int64_t>(15LL), true, false, static_cast<int64_t>(112LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__build_signal_bars(st.link_quality.bars))), ui__ui_Label(conn_lbl, static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(15LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")))), ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Button(ben::String("Quick Menu ⌄"), static_cast<int64_t>(122LL), static_cast<int64_t>(30LL), static_cast<int64_t>(10LL), static_cast<int64_t>(15LL), static_cast<int64_t>(12LL), true, vs.quick_menu_open, true, true, menu_bg, true, ui_app__c_fg(), ben::String("btn:toggle_quick_menu")), ui__ui_Button(safety_lbl, static_cast<int64_t>(128LL), static_cast<int64_t>(30LL), static_cast<int64_t>(10LL), static_cast<int64_t>(15LL), static_cast<int64_t>(12LL), true, false, true, true, safety_bg, true, ui_app__c_fg(), ben::String("btn:toggle_read_only")), ui__ui_Button(ben::String("STOP"), static_cast<int64_t>(76LL), static_cast<int64_t>(30LL), static_cast<int64_t>(10LL), static_cast<int64_t>(15LL), static_cast<int64_t>(12LL), true, true, true, true, ui_app__c_danger(), true, ui_app__c_fg(), ben::String("btn:EmergencyStop")), ui__ui_ChromeButtons()));
}

El ui_app__build_sidebar(const ImperialState& st, const UiViewState& vs) {
  BEN_TRACE_FN("ui_app__build_sidebar", "src/ui_app.ben", 173);
  BEN_TRACE_LINE(174);
  auto s = ben::RsValue::field_or_status(st);
  BEN_TRACE_LINE(175);
  auto up_pct = chair_proto__upper_track_pct(s.mechs.upper_track);
  BEN_TRACE_LINE(176);
  auto lo_pct = chair_proto__lower_track_pct(s.mechs.lower_track);
  BEN_TRACE_LINE(177);
  auto pwr_lbl = ben::String("Power On");
  BEN_TRACE_LINE(178);
  auto pwr_bg = ui_app__c_teal();
  BEN_TRACE_LINE(179);
  if (s.powered_on) {
    pwr_lbl = ben::String("Power Off");
    pwr_bg = ui_app__c_accent();
  }
  BEN_TRACE_LINE(183);
  return ui__ui_Column(static_cast<int64_t>(6LL), static_cast<int64_t>(12LL), static_cast<int64_t>(198LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), true, ui_app__c_sidebar(), ben::make_arr_or_tup(ui__ui_Label(ben::String("NAVIGATION"), static_cast<int64_t>(10LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(16LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui_app__sidebar_tab(ben::String("Home"), ben::String(""), ben::String("home"), vs.active_tab), ui_app__sidebar_tab(ben::String("Auto Programs"), ben::String("12"), ben::String("auto"), vs.active_tab), ui_app__sidebar_tab(ben::String("Manual Syner-D"), ben::String(""), ben::String("manual"), vs.active_tab), ui_app__sidebar_tab(ben::String("Routines"), ben::to_str(__ben_field_or_len(st.routines)), ben::String("routines"), vs.active_tab), ui_app__sidebar_tab(ben::String("Chair & BLE"), ben::String(""), ben::String("device"), vs.active_tab), ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), ui_app__c_subcard(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("LIVE TELEMETRY"), static_cast<int64_t>(10LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Remaining"), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Label(chair_proto__format_mmss(s.remain_seconds), static_cast<int64_t>(12LL), true, true, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Upper Track"), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Label((ben::to_str(up_pct) + ben::String("%")), static_cast<int64_t>(11LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_accent(), ben::String("")))), ui__ui_Progress(up_pct, static_cast<int64_t>(5LL)), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Lower Track"), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui__ui_Spacer(static_cast<int64_t>(1LL)), ui__ui_Label((ben::to_str(lo_pct) + ben::String("%")), static_cast<int64_t>(11LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_teal(), ben::String("")))), ui__ui_Progress(lo_pct, static_cast<int64_t>(5LL)))), ui__ui_Button(pwr_lbl, static_cast<int64_t>(0LL), static_cast<int64_t>(32LL), static_cast<int64_t>(10LL), static_cast<int64_t>(16LL), static_cast<int64_t>(12LL), true, true, true, true, pwr_bg, true, ui_app__c_fg(), ben::String("btn:power"))));
}

ben::Array<El> ui_app__build_banners(const ImperialState& st) {
  BEN_TRACE_FN("ui_app__build_banners", "src/ui_app.ben", 214);
  BEN_TRACE_LINE(215);
  ben::Array<El> out;
  BEN_TRACE_LINE(216);
  if (chair_proto__pinch_any_triggered(ben::RsValue::field_or_status(st).pinch)) {
    out.push_back(ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), Color{static_cast<int64_t>(127LL), static_cast<int64_t>(29LL), static_cast<int64_t>(29LL), static_cast<int64_t>(220LL)}, ui_app__c_danger(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("PINCH SAFETY SENSOR TRIGGERED — Clear backrest and legrest!"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("Clear Demo"), ben::String("btn:toggle_pinch_demo"), false, static_cast<int64_t>(90LL), static_cast<int64_t>(24LL)))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(223);
  if (st.read_only) {
    out.push_back(ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), Color{static_cast<int64_t>(92LL), static_cast<int64_t>(56LL), static_cast<int64_t>(14LL), static_cast<int64_t>(210LL)}, ui_app__c_warn(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Read-Only Safety Mode active — live telemetry streaming, chair writes locked."), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("Unlock"), ben::String("btn:unlock_control"), true, static_cast<int64_t>(76LL), static_cast<int64_t>(26LL)))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(230);
  if ((!st.last_error.empty())) {
    out.push_back(ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), Color{static_cast<int64_t>(110LL), static_cast<int64_t>(28LL), static_cast<int64_t>(36LL), static_cast<int64_t>(220LL)}, ui_app__c_danger(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(st.last_error, static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("Dismiss"), ben::String("btn:clear_error"), false, static_cast<int64_t>(76LL), static_cast<int64_t>(24LL)))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(237);
  if (st.routine_run.active) {
    auto rr = st.routine_run;
    auto pr_lbl = ben::String("Pause");
    auto pr_act = ben::String("btn:pause_routine");
    if (rr.paused) {
      pr_lbl = ben::String("Resume");
      pr_act = ben::String("btn:resume_routine");
    }
    out.push_back(ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), Color{static_cast<int64_t>(17LL), static_cast<int64_t>(58LL), static_cast<int64_t>(64LL), static_cast<int64_t>(220LL)}, ui_app__c_teal(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::to_str(rr.routine_name) + ben::String(" · Step ") + ben::to_str((rr.step_index + static_cast<int64_t>(1LL))) + ben::String("/") + ben::to_str(rr.total_steps) + ben::String(": ") + ben::to_str(rr.step_title) + ben::String(" (") + ben::to_str(chair_proto__format_mmss(rr.step_remaining_secs)) + ben::String(")")), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(pr_lbl, pr_act, false, static_cast<int64_t>(72LL), static_cast<int64_t>(26LL)), ui_app__pill_btn(ben::String("Skip"), ben::String("btn:next_routine_step"), false, static_cast<int64_t>(58LL), static_cast<int64_t>(26LL)), ui__ui_Button(ben::String("Stop"), static_cast<int64_t>(58LL), static_cast<int64_t>(26LL), static_cast<int64_t>(8LL), static_cast<int64_t>(13LL), static_cast<int64_t>(12LL), true, true, true, true, ui_app__c_danger(), true, ui_app__c_fg(), ben::String("btn:stop_routine")))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(252);
  if (st.capture_run.active) {
    auto cr = st.capture_run;
    out.push_back(ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), Color{static_cast<int64_t>(46LL), static_cast<int64_t>(30LL), static_cast<int64_t>(56LL), static_cast<int64_t>(220LL)}, ui_app__c_accent(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::String("REC ") + ben::to_str(cr.current_program_name) + ben::String(" · ") + ben::to_str(chair_proto__format_mmss(cr.elapsed_secs)) + ben::String(" · ") + ben::to_str(cr.frames_recorded) + ben::String(" frames · ") + ben::to_str(cr.phases_detected) + ben::String(" phases")), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Button(ben::String("Stop & Save"), static_cast<int64_t>(96LL), static_cast<int64_t>(26LL), static_cast<int64_t>(8LL), static_cast<int64_t>(13LL), static_cast<int64_t>(12LL), true, true, true, true, ui_app__c_danger(), true, ui_app__c_fg(), ben::String("btn:stop_capture")))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  }
  BEN_TRACE_LINE(260);
  return out;
}

El ui_app__build_home_view(const ImperialState& st) {
  BEN_TRACE_FN("ui_app__build_home_view", "src/ui_app.ben", 262);
  BEN_TRACE_LINE(263);
  auto s = ben::RsValue::field_or_status(st);
  BEN_TRACE_LINE(264);
  auto mode_lbl = ben::String("Standby");
  BEN_TRACE_LINE(265);
  if (s.powered_on) {
    if (s.paused) {
      mode_lbl = ben::String("Paused");
    } else {
      if ((s.auto_program_id > static_cast<int64_t>(0LL))) {
        mode_lbl = (ben::String("Auto: ") + ben::to_str(chair_proto__auto_program_display_name(s.auto_program_id)));
      } else {
        if (((s.upper_manual_mode > static_cast<int64_t>(0LL)) || (s.lower_manual_mode > static_cast<int64_t>(0LL)))) {
          mode_lbl = (ben::String("Manual Syner-D (") + ben::to_str(chair_proto__upper_technique_label(s.upper_manual_mode)) + ben::String(")"));
        } else {
          mode_lbl = ben::String("Ready");
        }
      }
    }
  }
  BEN_TRACE_LINE(275);
  auto pwr_lbl = ben::String("Power On");
  BEN_TRACE_LINE(276);
  if (s.powered_on) {
    pwr_lbl = ben::String("Power Off");
  }
  BEN_TRACE_LINE(278);
  auto pause_lbl = ben::String("Pause");
  BEN_TRACE_LINE(279);
  if (s.paused) {
    pause_lbl = ben::String("Resume");
  }
  BEN_TRACE_LINE(282);
  auto hero = ui__ui_Card(static_cast<int64_t>(16LL), static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(48LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Column(static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__badge_pill(mode_lbl, Color{static_cast<int64_t>(14LL), static_cast<int64_t>(165LL), static_cast<int64_t>(233LL), static_cast<int64_t>(55LL)}, ui_app__c_accent()), ui__ui_Spacer(static_cast<int64_t>(1LL)))), ui__ui_Label((ben::String("4D Level ") + ben::to_str(s.strength_4d) + ben::String(" · Zero-G ") + ben::to_str(s.zero_gravity) + ben::String(" · Back Heat ") + ben::to_str(s.heat_back) + ben::String(" · Foot Heat ") + ben::to_str(s.heat_foot)), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")))), ui__ui_Column(static_cast<int64_t>(2LL), static_cast<int64_t>(0LL), static_cast<int64_t>(120LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Label(chair_proto__format_mmss(s.remain_seconds), static_cast<int64_t>(22LL), true, true, static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), ui_app__c_fg(), ben::String("")), ui__ui_Label((ben::String("Timer: ") + ben::to_str(chair_proto__status_timer_minutes(s)) + ben::String(" min")), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(16LL), static_cast<int64_t>(0LL), static_cast<int64_t>(2LL), ui_app__c_muted(), ben::String("")))))), ui__ui_Row(static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(34LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Button(pwr_lbl, static_cast<int64_t>(0LL), static_cast<int64_t>(34LL), static_cast<int64_t>(14LL), static_cast<int64_t>(12LL), static_cast<int64_t>(13LL), true, s.powered_on, true, true, ui_app__c_accent(), true, ui_app__c_fg(), ben::String("btn:power")), ui_app__pill_btn(pause_lbl, ben::String("btn:pause"), s.paused, static_cast<int64_t>(0LL), static_cast<int64_t>(34LL)), ui__ui_Button(ben::String("Emergency Stop"), static_cast<int64_t>(0LL), static_cast<int64_t>(34LL), static_cast<int64_t>(14LL), static_cast<int64_t>(12LL), static_cast<int64_t>(13LL), true, true, true, true, ui_app__c_danger(), true, ui_app__c_fg(), ben::String("btn:EmergencyStop"))))));
  BEN_TRACE_LINE(303);
  auto posture_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Zero Gravity & Posture"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("ZG ") + ben::to_str(s.zero_gravity)), ui_app__c_subcard(), ui_app__c_teal()))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(30LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Upright"), ben::String("btn:zg:0"), (s.zero_gravity == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("Zero-G 1"), ben::String("btn:zg:1"), (s.zero_gravity == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("Zero-G 2"), ben::String("btn:zg:2"), (s.zero_gravity == static_cast<int64_t>(2LL))))), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::String("Backrest ") + ben::to_str((s.mechs.backrest / static_cast<int64_t>(2LL))) + ben::String("%")), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui__ui_Label((ben::String("Legrest ") + ben::to_str((s.mechs.legrest / static_cast<int64_t>(2LL))) + ben::String("%")), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(2LL), ui_app__c_muted(), ben::String("")))), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(ben::String("Backrest Up"), ben::String("btn:act:back_up"), false, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Backrest Recline"), ben::String("btn:act:back_down"), false, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)))), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(ben::String("Footrest Up"), ben::String("btn:act:foot_up"), false, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Footrest Down"), ben::String("btn:act:foot_down"), false, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)))), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(ben::String("Mech Up"), ben::String("btn:act:mech_up"), false, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Mech Down"), ben::String("btn:act:mech_down"), false, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL))))));
  BEN_TRACE_LINE(331);
  auto led_lbl = ben::String("LED Off");
  BEN_TRACE_LINE(332);
  if (s.led_on) {
    led_lbl = ben::String("LED On");
  }
  BEN_TRACE_LINE(334);
  auto sleep_lbl = ben::String("Sleep Off");
  BEN_TRACE_LINE(335);
  if (s.sleep_mode) {
    sleep_lbl = ben::String("Sleep On");
  }
  BEN_TRACE_LINE(337);
  auto voice_lbl = ben::String("Voice Off");
  BEN_TRACE_LINE(338);
  if (s.voice_control) {
    voice_lbl = ben::String("Voice On");
  }
  BEN_TRACE_LINE(340);
  auto rock_lbl = ben::String("Rocking Off");
  BEN_TRACE_LINE(341);
  if (s.rocking_chair) {
    rock_lbl = ben::String("Rocking On");
  }
  BEN_TRACE_LINE(344);
  auto comfort_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Quick Comfort & Environment"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Back Heat"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("Level ") + ben::to_str(s.heat_back)), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), ben::String("btn:heat_back:0"), (s.heat_back == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), ben::String("btn:heat_back:1"), (s.heat_back == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:heat_back:2"), (s.heat_back == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:heat_back:3"), (s.heat_back == static_cast<int64_t>(3LL))))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Foot Heat"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("Level ") + ben::to_str(s.heat_foot)), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), ben::String("btn:heat_foot:0"), (s.heat_foot == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), ben::String("btn:heat_foot:1"), (s.heat_foot == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:heat_foot:2"), (s.heat_foot == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:heat_foot:3"), (s.heat_foot == static_cast<int64_t>(3LL))))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Speaker Volume"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(ben::to_str(s.volume), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Mute"), ben::String("btn:vol:0"), (s.volume == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:vol:2"), (s.volume == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("4"), ben::String("btn:vol:4"), (s.volume == static_cast<int64_t>(4LL))), ui_app__seg_btn(ben::String("6"), ben::String("btn:vol:6"), (s.volume == static_cast<int64_t>(6LL))), ui_app__seg_btn(ben::String("8"), ben::String("btn:vol:8"), (s.volume == static_cast<int64_t>(8LL))), ui_app__seg_btn(ben::String("9"), ben::String("btn:vol:9"), (s.volume == static_cast<int64_t>(9LL))))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(led_lbl, ben::String("btn:led"), s.led_on, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(sleep_lbl, ben::String("btn:sleep"), s.sleep_mode, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(voice_lbl, ben::String("btn:voice"), s.voice_control, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(rock_lbl, ben::String("btn:rocking"), s.rocking_chair, static_cast<int64_t>(0LL), static_cast<int64_t>(28LL))))));
  BEN_TRACE_LINE(388);
  return ui__ui_Column(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ben::move(hero), ui__ui_Row(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ben::move(posture_card), ben::move(comfort_card)))));
}

El ui_app__build_auto_card(const AutoProgramMeta& p, int64_t active_pid) {
  BEN_TRACE_FN("ui_app__build_auto_card", "src/ui_app.ben", 393);
  BEN_TRACE_LINE(394);
  auto is_act = (active_pid == p.id);
  BEN_TRACE_LINE(395);
  auto card_bg = ui_app__c_subcard();
  BEN_TRACE_LINE(396);
  auto card_bd = ui_app__c_border();
  BEN_TRACE_LINE(397);
  auto launch_lbl = ben::String("Launch");
  BEN_TRACE_LINE(398);
  if (is_act) {
    card_bg = Color{static_cast<int64_t>(16LL), static_cast<int64_t>(52LL), static_cast<int64_t>(74LL), static_cast<int64_t>(245LL)};
    card_bd = ui_app__c_accent();
    launch_lbl = ben::String("Running");
  }
  BEN_TRACE_LINE(402);
  return ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(12LL), card_bg, card_bd, (ben::String("btn:inspect_auto:") + ben::to_str(p.id)), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(p.name, static_cast<int64_t>(13LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(p.category, Color{static_cast<int64_t>(38LL), static_cast<int64_t>(46LL), static_cast<int64_t>(64LL), static_cast<int64_t>(255LL)}, ui_app__c_accent()))), ui__ui_WrapLabel(p.subtitle, static_cast<int64_t>(11LL), false, ui_app__c_muted()), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(launch_lbl, (ben::String("btn:auto:") + ben::to_str(p.id)), is_act, static_cast<int64_t>(86LL), static_cast<int64_t>(24LL)), ui_app__pill_btn(ben::String("Inspect"), (ben::String("btn:inspect_auto:") + ben::to_str(p.id)), false, static_cast<int64_t>(74LL), static_cast<int64_t>(24LL))))));
}

El ui_app__build_auto_view(const ImperialState& st, const UiViewState& vs) {
  BEN_TRACE_FN("ui_app__build_auto_view", "src/ui_app.ben", 414);
  BEN_TRACE_LINE(415);
  auto s = ben::RsValue::field_or_status(st);
  BEN_TRACE_LINE(416);
  auto progs = chair_proto__all_auto_programs();
  BEN_TRACE_LINE(417);
  ben::Array<El> prog_rows;
  BEN_TRACE_LINE(418);
  int64_t i = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(419);
  while ((i < __ben_field_or_len(progs))) {
    ben::Array<El> row_cards;
    int64_t j = static_cast<int64_t>(0LL);
    while (((j < static_cast<int64_t>(3LL)) && ((i + j) < __ben_field_or_len(progs)))) {
      row_cards.push_back(ui_app__build_auto_card(progs[(i + j)], s.auto_program_id));
      j += static_cast<int64_t>(1LL);
    }
    prog_rows.push_back(ui__ui_Row(static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), row_cards));
    i += static_cast<int64_t>(3LL);
  }
  BEN_TRACE_LINE(428);
  ben::Array<El> cap_rows;
  BEN_TRACE_LINE(429);
  { auto __ben_iter = st.captures;
  for (const auto& c : __ben_iter) {
    cap_rows.push_back(ui__ui_Card(static_cast<int64_t>(10LL), static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(10LL), ui_app__c_subcard(), ui_app__c_border(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::to_str(c.program_name) + ben::String(" (") + ben::to_str(c.duration_secs) + ben::String("s · ") + ben::to_str(c.sample_count) + ben::String(" frames · ") + ben::to_str(c.stage_count) + ben::String(" stages)")), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("Rebuild Routine"), (ben::String("btn:rebuild_cap:") + ben::to_str(c.id)), false, static_cast<int64_t>(116LL), static_cast<int64_t>(24LL)), ui_app__pill_btn(ben::String("Del"), (ben::String("btn:del_cap:") + ben::to_str(c.id)), false, static_cast<int64_t>(46LL), static_cast<int64_t>(24LL)))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  } }
  BEN_TRACE_LINE(438);
  auto autorec_lbl = ben::String("Auto-Rec: OFF");
  BEN_TRACE_LINE(439);
  if (st.capture_run.auto_passive) {
    autorec_lbl = ben::String("Auto-Rec: ON");
  }
  BEN_TRACE_LINE(441);
  auto tmins = chair_proto__status_timer_minutes(s);
  BEN_TRACE_LINE(442);
  ben::Array<El> cols = ben::make_arr_or_tup(ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("12 Ultra Imperial Auto Programs"), static_cast<int64_t>(15LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(ben::String("Firmware Presets"), ui_app__c_subcard(), ui_app__c_teal()))), ui__ui_Column(static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, prog_rows))), ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Telemetry Capture & Routine Extractor"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(autorec_lbl, ben::String("btn:toggle_auto_cap"), st.capture_run.auto_passive, static_cast<int64_t>(114LL), static_cast<int64_t>(26LL)), ui_app__pill_btn(ben::String("Manual Record"), ben::String("btn:start_passive_cap"), false, static_cast<int64_t>(112LL), static_cast<int64_t>(26LL)), ui_app__pill_btn(ben::String("Batch 12"), ben::String("btn:start_batch_cap"), true, static_cast<int64_t>(86LL), static_cast<int64_t>(26LL)), ui_app__pill_btn(ben::String("Map Airbags"), ben::String("btn:start_probe_airbags"), false, static_cast<int64_t>(104LL), static_cast<int64_t>(26LL)))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  BEN_TRACE_LINE(460);
  { auto __ben_iter = cap_rows;
  for (const auto& cr : __ben_iter) {
    cols.push_back(cr);
  } }
  BEN_TRACE_LINE(462);
  cols.push_back(ui__ui_Row(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Card(static_cast<int64_t>(12LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Session Duration"), static_cast<int64_t>(13LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::to_str(tmins) + ben::String(" min")), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("10 min"), ben::String("btn:timer:10"), (tmins == static_cast<int64_t>(10LL))), ui_app__seg_btn(ben::String("20 min"), ben::String("btn:timer:20"), (tmins == static_cast<int64_t>(20LL))), ui_app__seg_btn(ben::String("30 min"), ben::String("btn:timer:30"), (tmins == static_cast<int64_t>(30LL))))))), ui__ui_Card(static_cast<int64_t>(12LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Maximum 4D Intensity"), static_cast<int64_t>(13LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("Level ") + ben::to_str(s.strength_4d)), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), ben::String("btn:4d:0"), (s.strength_4d == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), ben::String("btn:4d:1"), (s.strength_4d == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:4d:2"), (s.strength_4d == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:4d:3"), (s.strength_4d == static_cast<int64_t>(3LL))), ui_app__seg_btn(ben::String("4"), ben::String("btn:4d:4"), (s.strength_4d == static_cast<int64_t>(4LL))), ui_app__seg_btn(ben::String("5"), ben::String("btn:4d:5"), (s.strength_4d == static_cast<int64_t>(5LL))))))))));
  BEN_TRACE_LINE(489);
  return ui__ui_Column(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, cols);
}

El ui_app__build_manual_view(const ImperialState& st, const UiViewState& vs) {
  BEN_TRACE_FN("ui_app__build_manual_view", "src/ui_app.ben", 491);
  BEN_TRACE_LINE(492);
  auto s = ben::RsValue::field_or_status(st);
  BEN_TRACE_LINE(493);
  auto up_pct = chair_proto__upper_track_pct(s.mechs.upper_track);
  BEN_TRACE_LINE(494);
  auto lo_pct = chair_proto__lower_track_pct(s.mechs.lower_track);
  BEN_TRACE_LINE(496);
  ben::Array<El> tech_rows;
  BEN_TRACE_LINE(497);
  if ((vs.selected_mech == ben::String("lower"))) {
    auto ltechs = chair_proto__all_lower_techniques();
    int64_t li = static_cast<int64_t>(0LL);
    while ((li < __ben_field_or_len(ltechs))) {
      ben::Array<El> rbtns;
      int64_t lj = static_cast<int64_t>(0LL);
      while (((lj < static_cast<int64_t>(2LL)) && ((li + lj) < __ben_field_or_len(ltechs)))) {
        auto lt = ltechs[(li + lj)];
        rbtns.push_back(ui_app__seg_btn(lt.label, (ben::String("btn:lower_tech:") + ben::to_str(lt.code)), (s.lower_manual_mode == lt.code)));
        lj += static_cast<int64_t>(1LL);
      }
      tech_rows.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), rbtns));
      li += static_cast<int64_t>(2LL);
    }
  } else {
    auto utechs = chair_proto__all_upper_techniques();
    int64_t ui_idx = static_cast<int64_t>(0LL);
    while ((ui_idx < __ben_field_or_len(utechs))) {
      ben::Array<El> rbtns;
      int64_t uj = static_cast<int64_t>(0LL);
      while (((uj < static_cast<int64_t>(3LL)) && ((ui_idx + uj) < __ben_field_or_len(utechs)))) {
        auto ut = utechs[(ui_idx + uj)];
        rbtns.push_back(ui_app__seg_btn(ut.label, (ben::String("btn:upper_tech:") + ben::to_str(ut.code)), (s.upper_manual_mode == ut.code)));
        uj += static_cast<int64_t>(1LL);
      }
      tech_rows.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), rbtns));
      ui_idx += static_cast<int64_t>(3LL);
    }
  }
  BEN_TRACE_LINE(522);
  auto cur_focus = s.upper_focus_zone;
  BEN_TRACE_LINE(523);
  auto cur_speed = s.upper_speed;
  BEN_TRACE_LINE(524);
  if ((vs.selected_mech == ben::String("lower"))) {
    cur_focus = s.lower_focus_zone;
    cur_speed = s.lower_speed;
  }
  BEN_TRACE_LINE(528);
  auto up_knd_lbl = ben::String("idle");
  BEN_TRACE_LINE(529);
  auto up_knd_col = ui_app__c_muted();
  BEN_TRACE_LINE(530);
  if (s.mechs.upper_kneading) {
    up_knd_lbl = ben::String("● kneading");
    up_knd_col = ui_app__c_teal();
  }
  BEN_TRACE_LINE(533);
  auto lo_knd_lbl = ben::String("idle");
  BEN_TRACE_LINE(534);
  auto lo_knd_col = ui_app__c_muted();
  BEN_TRACE_LINE(535);
  if (s.mechs.lower_kneading) {
    lo_knd_lbl = ben::String("● kneading");
    lo_knd_col = ui_app__c_teal();
  }
  BEN_TRACE_LINE(539);
  ben::Array<El> left_kids = ben::make_arr_or_tup(ui__ui_Label(ben::String("Infinity Control · Syner-D Dual Mech"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::String("Upper Mech (") + ben::to_str(up_pct) + ben::String("%)")), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(up_knd_lbl, ui_app__c_subcard(), up_knd_col))), ui__ui_Progress(up_pct, static_cast<int64_t>(6LL)), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::String("Lower Mech (") + ben::to_str(lo_pct) + ben::String("%)")), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(lo_knd_lbl, ui_app__c_subcard(), lo_knd_col))), ui__ui_Progress(lo_pct, static_cast<int64_t>(6LL)), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Upper Mech"), ben::String("btn:mech:upper"), (vs.selected_mech == ben::String("upper"))), ui_app__seg_btn(ben::String("Lower Mech"), ben::String("btn:mech:lower"), (vs.selected_mech == ben::String("lower"))), ui_app__seg_btn(ben::String("Both Sync"), ben::String("btn:mech:both"), (vs.selected_mech == ben::String("both"))))));
  BEN_TRACE_LINE(557);
  { auto __ben_iter = tech_rows;
  for (const auto& tr : __ben_iter) {
    left_kids.push_back(tr);
  } }
  BEN_TRACE_LINE(559);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Focus Zone"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("Up:") + ben::to_str(s.upper_focus_zone) + ben::String(" · Low:") + ben::to_str(s.lower_focus_zone)), ui_app__c_subcard(), ui_app__c_muted()))));
  BEN_TRACE_LINE(563);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Whole"), ben::String("btn:focus:1"), (cur_focus == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("Partial"), ben::String("btn:focus:2"), (cur_focus == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("Point"), ben::String("btn:focus:3"), (cur_focus == static_cast<int64_t>(3LL))), ui_app__pill_btn(ben::String("Up"), ben::String("btn:act:mech_up"), false, static_cast<int64_t>(46LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Down"), ben::String("btn:act:mech_down"), false, static_cast<int64_t>(62LL), static_cast<int64_t>(28LL)))));
  BEN_TRACE_LINE(570);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), [&]() { auto _v0 = ui__ui_Label(ben::String("Roller Width"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }()));
  BEN_TRACE_LINE(573);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Narrow"), ben::String("btn:width:1"), (s.width_level == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("Medium"), ben::String("btn:width:2"), (s.width_level == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("Wide"), ben::String("btn:width:3"), (s.width_level == static_cast<int64_t>(3LL))))));
  BEN_TRACE_LINE(578);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Mech Speed"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("Up:") + ben::to_str(s.upper_speed) + ben::String(" · Low:") + ben::to_str(s.lower_speed)), ui_app__c_subcard(), ui_app__c_muted()))));
  BEN_TRACE_LINE(582);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("1"), ben::String("btn:speed:1"), (cur_speed == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:speed:2"), (cur_speed == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:speed:3"), (cur_speed == static_cast<int64_t>(3LL))), ui_app__seg_btn(ben::String("4"), ben::String("btn:speed:4"), (cur_speed == static_cast<int64_t>(4LL))), ui_app__seg_btn(ben::String("5"), ben::String("btn:speed:5"), (cur_speed == static_cast<int64_t>(5LL))))));
  BEN_TRACE_LINE(589);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("4D Depth Intensity"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::String("Level ") + ben::to_str(s.strength_4d)), ui_app__c_subcard(), ui_app__c_muted()))));
  BEN_TRACE_LINE(593);
  left_kids.push_back(ui__ui_Row(static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), ben::String("btn:4d:0"), (s.strength_4d == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), ben::String("btn:4d:1"), (s.strength_4d == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:4d:2"), (s.strength_4d == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:4d:3"), (s.strength_4d == static_cast<int64_t>(3LL))), ui_app__seg_btn(ben::String("4"), ben::String("btn:4d:4"), (s.strength_4d == static_cast<int64_t>(4LL))), ui_app__seg_btn(ben::String("5"), ben::String("btn:4d:5"), (s.strength_4d == static_cast<int64_t>(5LL))))));
  BEN_TRACE_LINE(602);
  auto left_col = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), left_kids);
  BEN_TRACE_LINE(604);
  ben::Array<El> air_rows = [&]() { auto _v0 = ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Airbag Compression Zones"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Button(ben::String("All Off"), static_cast<int64_t>(68LL), static_cast<int64_t>(26LL), static_cast<int64_t>(8LL), static_cast<int64_t>(13LL), static_cast<int64_t>(11LL), true, true, true, true, ui_app__c_danger(), true, ui_app__c_fg(), ben::String("btn:air_all_off")))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }();
  BEN_TRACE_LINE(610);
  auto zone_keys = ben::make_arr_or_tup(ben::String("all"), ben::String("shoulder"), ben::String("arm"), ben::String("back"), ben::String("hips"), ben::String("leg"), ben::String("foot"));
  BEN_TRACE_LINE(611);
  auto zone_names = ben::make_arr_or_tup(ben::String("All Airbags"), ben::String("Shoulder"), ben::String("Arms"), ben::String("Back"), ben::String("Hips / Seat"), ben::String("Calves / Legs"), ben::String("Feet"));
  BEN_TRACE_LINE(612);
  auto zone_vals = ben::make_arr_or_tup(s.air_all_level, s.air_shoulder_level, s.air_arm_level, s.air_back_level, s.air_hip_level, s.air_leg_level, s.air_foot_level);
  BEN_TRACE_LINE(613);
  auto zone_live = ben::make_arr_or_tup(chair_proto__live_airbags_any(s.air_live), s.air_live.shoulder, s.air_live.shoulder, s.air_live.back, s.air_live.hips, s.air_live.calf_leg, s.air_live.foot);
  BEN_TRACE_LINE(617);
  int64_t zi = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(618);
  while ((zi < __ben_field_or_len(zone_keys))) {
    auto zk = zone_keys[zi];
    auto zn = zone_names[zi];
    auto zv = zone_vals[zi];
    auto zl = zone_live[zi];
    ben::Array<El> hdr_kids = [&]() { auto _v0 = ui__ui_Label(zn, static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }();
    if (zl) {
      hdr_kids.push_back(ui_app__badge_pill(ben::String("● inflating"), Color{static_cast<int64_t>(17LL), static_cast<int64_t>(68LL), static_cast<int64_t>(68LL), static_cast<int64_t>(255LL)}, ui_app__c_teal()));
    }
    hdr_kids.push_back(ui_app__badge_pill(ben::to_str(zv), ui_app__c_subcard(), ui_app__c_muted()));
    air_rows.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), hdr_kids));
    air_rows.push_back(ui__ui_Row(static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), (ben::String("btn:air:") + ben::to_str(zk) + ben::String(":0")), (zv == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), (ben::String("btn:air:") + ben::to_str(zk) + ben::String(":1")), (zv == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), (ben::String("btn:air:") + ben::to_str(zk) + ben::String(":2")), (zv == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), (ben::String("btn:air:") + ben::to_str(zk) + ben::String(":3")), (zv == static_cast<int64_t>(3LL))), ui_app__seg_btn(ben::String("4"), (ben::String("btn:air:") + ben::to_str(zk) + ben::String(":4")), (zv == static_cast<int64_t>(4LL))), ui_app__seg_btn(ben::String("5"), (ben::String("btn:air:") + ben::to_str(zk) + ben::String(":5")), (zv == static_cast<int64_t>(5LL))))));
    zi += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(638);
  auto right_col = ui__ui_Column(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), air_rows), ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Rollers & Heat"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Foot Rollers (Reflexology)"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(ben::to_str(s.foot_roller_speed), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), ben::String("btn:foot_roll:0"), (s.foot_roller_speed == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), ben::String("btn:foot_roll:1"), (s.foot_roller_speed == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:foot_roll:2"), (s.foot_roller_speed == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:foot_roll:3"), (s.foot_roller_speed == static_cast<int64_t>(3LL))))), ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Calf Rollers & Oscillation"), static_cast<int64_t>(12LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(ben::to_str(s.calf_roller_speed), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Row(static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(26LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__seg_btn(ben::String("Off"), ben::String("btn:calf_roll:0"), (s.calf_roller_speed == static_cast<int64_t>(0LL))), ui_app__seg_btn(ben::String("1"), ben::String("btn:calf_roll:1"), (s.calf_roller_speed == static_cast<int64_t>(1LL))), ui_app__seg_btn(ben::String("2"), ben::String("btn:calf_roll:2"), (s.calf_roller_speed == static_cast<int64_t>(2LL))), ui_app__seg_btn(ben::String("3"), ben::String("btn:calf_roll:3"), (s.calf_roller_speed == static_cast<int64_t>(3LL)))))))));
  BEN_TRACE_LINE(665);
  return ui__ui_Row(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ben::move(left_col), ben::move(right_col)));
}

El ui_app__build_routines_view(const ImperialState& st, const UiViewState& vs) {
  BEN_TRACE_FN("ui_app__build_routines_view", "src/ui_app.ben", 667);
  BEN_TRACE_LINE(668);
  if ((!vs.view_routine_id.empty())) {
    auto idx = server__find_routine_by_id(st.routines, vs.view_routine_id);
    if ((idx >= static_cast<int64_t>(0LL))) {
      auto r = st.routines[idx];
      auto is_bi = chair_proto__is_builtin_routine_id(r.id);
      ben::Array<El> step_cards;
      int64_t si = static_cast<int64_t>(0LL);
      while ((si < __ben_field_or_len(r.steps))) {
        auto st_step = r.steps[si];
        auto mins = ((st_step.duration_secs + static_cast<int64_t>(59LL)) / static_cast<int64_t>(60LL));
        auto mode_txt = (ben::String("Manual Syner-D: ") + ben::to_str(chair_proto__upper_technique_label(st_step.upper_technique)));
        if (st_step.is_auto) {
          mode_txt = (ben::String("Auto Program: ") + ben::to_str(chair_proto__auto_program_display_name(st_step.program_id)));
        }
        step_cards.push_back(ui__ui_Card(static_cast<int64_t>(12LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), ui_app__c_subcard(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::String("Stage ") + ben::to_str((si + static_cast<int64_t>(1LL))) + ben::String(": ") + ben::to_str(st_step.title)), static_cast<int64_t>(13LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::to_str(mins) + ben::String(" min")), ui_app__c_card(), ui_app__c_teal()))), ui__ui_Label((ben::to_str(mode_txt) + ben::String(" · Speed ") + ben::to_str(st_step.speed) + ben::String("/5 · 4D ") + ben::to_str(st_step.strength_4d) + ben::String("/5")), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")), ui__ui_Label((ben::String("Zero-G ") + ben::to_str(st_step.zero_gravity) + ben::String(" · Back Heat ") + ben::to_str(st_step.heat_back) + ben::String("/3 · Airbags ") + ben::to_str(st_step.air_all) + ben::String("/5 · Foot Rollers ") + ben::to_str(st_step.foot_rollers) + ben::String("/3")), static_cast<int64_t>(11LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(16LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_muted(), ben::String("")))));
        si += static_cast<int64_t>(1LL);
      }
      ben::Array<El> act_kids = ben::make_arr_or_tup(ui_app__pill_btn(ben::String("← Back"), ben::String("btn:view_routine_back"), false, static_cast<int64_t>(80LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Run Routine"), (ben::String("btn:run_routine:") + ben::to_str(r.id)), true, static_cast<int64_t>(110LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Clone Copy"), (ben::String("btn:clone_routine:") + ben::to_str(r.id)), false, static_cast<int64_t>(100LL), static_cast<int64_t>(28LL)));
      if ((!is_bi)) {
        act_kids.push_back(ui_app__pill_btn(ben::String("Fit 15m"), (ben::String("btn:scale_routine:") + ben::to_str(r.id) + ben::String(":15")), false, static_cast<int64_t>(72LL), static_cast<int64_t>(28LL)));
        act_kids.push_back(ui_app__pill_btn(ben::String("Fit 30m"), (ben::String("btn:scale_routine:") + ben::to_str(r.id) + ben::String(":30")), false, static_cast<int64_t>(72LL), static_cast<int64_t>(28LL)));
      }
      auto rbadge = ben::String("Custom");
      if (is_bi) {
        rbadge = ben::String("Built-in · Read-Only");
      }
      return ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(r.name, static_cast<int64_t>(16LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(rbadge, ui_app__c_subcard(), ui_app__c_accent()), ui_app__badge_pill(chair_proto__format_mmss(chair_proto__routine_total_secs(r)), ui_app__c_subcard(), ui_app__c_teal()))), ui__ui_WrapLabel(r.description, static_cast<int64_t>(12LL), false, ui_app__c_muted()), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(30LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), act_kids), ui__ui_Column(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, step_cards)));
    }
  }
  BEN_TRACE_LINE(712);
  ben::Array<El> cards;
  BEN_TRACE_LINE(713);
  { auto __ben_iter = st.routines;
  for (const auto& r : __ben_iter) {
    auto is_bi = chair_proto__is_builtin_routine_id(r.id);
    auto total = chair_proto__format_mmss(chair_proto__routine_total_secs(r));
    ben::Array<El> chip_rows;
    int64_t si = static_cast<int64_t>(0LL);
    while ((si < __ben_field_or_len(r.steps))) {
      ben::Array<El> rchips;
      int64_t sj = static_cast<int64_t>(0LL);
      while (((sj < static_cast<int64_t>(2LL)) && ((si + sj) < __ben_field_or_len(r.steps)))) {
        auto st_step = r.steps[(si + sj)];
        auto mins = ((st_step.duration_secs + static_cast<int64_t>(59LL)) / static_cast<int64_t>(60LL));
        rchips.push_back(ui_app__badge_pill((ben::to_str(((si + sj) + static_cast<int64_t>(1LL))) + ben::String(". ") + ben::to_str(st_step.title) + ben::String(" (") + ben::to_str(mins) + ben::String("m)")), ui_app__c_card(), ui_app__c_muted()));
        sj += static_cast<int64_t>(1LL);
      }
      chip_rows.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), rchips));
      si += static_cast<int64_t>(2LL);
    }
    ben::Array<El> btns = ben::make_arr_or_tup(ui_app__pill_btn(ben::String("Run Routine"), (ben::String("btn:run_routine:") + ben::to_str(r.id)), (st.routine_run.routine_id == r.id), static_cast<int64_t>(104LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("View Program"), (ben::String("btn:view_routine:") + ben::to_str(r.id)), false, static_cast<int64_t>(108LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Clone"), (ben::String("btn:clone_routine:") + ben::to_str(r.id)), false, static_cast<int64_t>(74LL), static_cast<int64_t>(28LL)));
    if ((!is_bi)) {
      btns.push_back(ui_app__pill_btn(ben::String("Fit 20m"), (ben::String("btn:scale_routine:") + ben::to_str(r.id) + ben::String(":20")), false, static_cast<int64_t>(74LL), static_cast<int64_t>(28LL)));
      btns.push_back(ui__ui_Button(ben::String("Delete"), static_cast<int64_t>(70LL), static_cast<int64_t>(28LL), static_cast<int64_t>(8LL), static_cast<int64_t>(14LL), static_cast<int64_t>(12LL), true, false, true, true, ui_app__c_danger(), true, ui_app__c_fg(), (ben::String("btn:del_routine:") + ben::to_str(r.id))));
    }
    auto rkind = ben::String("Custom");
    if (is_bi) {
      rkind = ben::String("Built-in");
    }
    ben::Array<El> rcard_kids = ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(r.name, static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(rkind, ui_app__c_card(), ui_app__c_accent()), ui_app__badge_pill(total, ui_app__c_card(), ui_app__c_teal()))), ui__ui_WrapLabel(r.description, static_cast<int64_t>(12LL), false, ui_app__c_muted()));
    { auto __ben_iter = chip_rows;
    for (const auto& cr : __ben_iter) {
      rcard_kids.push_back(cr);
    } }
    rcard_kids.push_back(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), btns));
    cards.push_back(ui__ui_Card(static_cast<int64_t>(12LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), ui_app__c_subcard(), ui_app__c_border(), ben::String(""), rcard_kids));
  } }
  BEN_TRACE_LINE(753);
  return ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Custom Choreographed Routines"), static_cast<int64_t>(15LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("+ Clone Morning"), ben::String("btn:clone_auto_routine:1"), true, static_cast<int64_t>(132LL), static_cast<int64_t>(28LL)))), ui__ui_WrapLabel(ben::String("Multi-stage timed sequences executed safely in pure BenLang — inspect built-ins or clone and scale to any session window."), static_cast<int64_t>(12LL), false, ui_app__c_muted()), ui__ui_Column(static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, cards)));
}

El ui_app__build_device_view(const ImperialState& st) {
  BEN_TRACE_FN("ui_app__build_device_view", "src/ui_app.ben", 762);
  BEN_TRACE_LINE(763);
  ben::Array<El> dev_rows;
  BEN_TRACE_LINE(764);
  { auto __ben_iter = st.discovered_devices;
  for (const auto& d : __ben_iter) {
    dev_rows.push_back(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(6LL), static_cast<int64_t>(34LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(10LL), true, ui_app__c_subcard(), ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::to_str(d.name) + ben::String(" (") + ben::to_str(d.address) + ben::String(") · ") + ben::to_str(d.rssi) + ben::String(" dBm")), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("Connect"), (ben::String("btn:connect:") + ben::to_str(d.address)), (st.connected_address == d.address), static_cast<int64_t>(80LL), static_cast<int64_t>(26LL)))));
  } }
  BEN_TRACE_LINE(770);
  auto scan_lbl = ben::String("Scan BLE");
  BEN_TRACE_LINE(771);
  if ((st.connection == ben::String("scanning"))) {
    scan_lbl = ben::String("Scanning...");
  }
  BEN_TRACE_LINE(773);
  auto ble_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Bluetooth LE Connection"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(scan_lbl, ben::String("btn:scan"), true, static_cast<int64_t>(94LL), static_cast<int64_t>(28LL)))), ui__ui_WrapLabel((ben::String("Target: ") + ben::to_str(st.connected_device_name) + ben::String(" (") + ben::to_str(st.connected_address) + ben::String(") · ") + ben::to_str(st.link_quality.label) + ben::String(" (") + ben::to_str(st.link_quality.rx_frames) + ben::String(" rx frames)")), static_cast<int64_t>(12LL), false, ui_app__c_muted()), ui__ui_Column(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, dev_rows), ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(ben::String("Query Firmware (0x5106)"), ben::String("btn:query_fw"), false, static_cast<int64_t>(176LL), static_cast<int64_t>(28LL)), ui_app__pill_btn(ben::String("Disconnect"), ben::String("btn:disconnect"), false, static_cast<int64_t>(96LL), static_cast<int64_t>(28LL))))));
  BEN_TRACE_LINE(786);
  auto guard_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(5LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Warranty-Safe Guardrails"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(ben::String("Active"), Color{static_cast<int64_t>(20LL), static_cast<int64_t>(83LL), static_cast<int64_t>(45LL), static_cast<int64_t>(255LL)}, ui_app__c_green()))), ui__ui_WrapLabel(ben::String("• GATT service 0000fff0 (fff1 write / 0734594a notify) only"), static_cast<int64_t>(11LL), false, ui_app__c_muted()), ui__ui_WrapLabel(ben::String("• Jieli OTA/audio service 0000ae00 hard-blocked in protocol"), static_cast<int64_t>(11LL), false, ui_app__c_muted()), ui__ui_WrapLabel(ben::String("• Firmware upgrade (0x60xx) & flash write (0x0241-43) blocked"), static_cast<int64_t>(11LL), false, ui_app__c_muted()), ui__ui_WrapLabel(ben::String("• Only verified 0x2001 runtime & 0x2003/0x5106 read queries"), static_cast<int64_t>(11LL), false, ui_app__c_muted()), ui__ui_WrapLabel(ben::String("• 16 pinch-safety sensors monitored continuously"), static_cast<int64_t>(11LL), false, ui_app__c_muted())));
  BEN_TRACE_LINE(798);
  ben::Array<El> fw_rows;
  BEN_TRACE_LINE(799);
  { auto __ben_iter = st.board_firmware;
  for (const auto& b : __ben_iter) {
    fw_rows.push_back(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(2LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(b.name, static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::to_str(b.app_size_kb) + ben::String(" KB")), ui_app__c_subcard(), ui_app__c_muted()), ui_app__badge_pill((ben::String("v") + ben::to_str(b.version)), ui_app__c_subcard(), ui_app__c_accent()))));
  } }
  BEN_TRACE_LINE(806);
  auto hw_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Hardware & Subsystems"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(ben::to_str(st.hardware_info.model), ui_app__c_subcard(), ui_app__c_accent()))), ui__ui_Column(static_cast<int64_t>(4LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, fw_rows)));
  BEN_TRACE_LINE(814);
  auto p_names = chair_proto__pinch_sensor_names();
  BEN_TRACE_LINE(815);
  auto p_flags = chair_proto__pinch_sensor_flags(ben::RsValue::field_or_status(st).pinch);
  BEN_TRACE_LINE(816);
  ben::Array<El> p_rows;
  BEN_TRACE_LINE(817);
  int64_t pi = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(818);
  while ((pi < __ben_field_or_len(p_names))) {
    ben::Array<El> row_chips;
    int64_t pj = static_cast<int64_t>(0LL);
    while (((pj < static_cast<int64_t>(4LL)) && ((pi + pj) < __ben_field_or_len(p_names)))) {
      auto pbg = ui_app__c_subcard();
      auto pfg = ui_app__c_muted();
      if (p_flags[(pi + pj)]) {
        pbg = ui_app__c_danger();
        pfg = ui_app__c_fg();
      }
      row_chips.push_back(ui__ui_Button(p_names[(pi + pj)], static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(6LL), static_cast<int64_t>(8LL), static_cast<int64_t>(11LL), true, false, true, true, pbg, true, pfg, ben::String("btn:toggle_pinch_demo")));
      pj += static_cast<int64_t>(1LL);
    }
    p_rows.push_back(ui__ui_Row(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), row_chips));
    pi += static_cast<int64_t>(4LL);
  }
  BEN_TRACE_LINE(832);
  auto pinch_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Pinch Safety Sensors (16)"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__pill_btn(ben::String("Test Trigger"), ben::String("btn:toggle_pinch_demo"), chair_proto__pinch_any_triggered(ben::RsValue::field_or_status(st).pinch), static_cast<int64_t>(96LL), static_cast<int64_t>(24LL)))), ui__ui_Column(static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, p_rows)));
  BEN_TRACE_LINE(840);
  ben::Array<El> pkt_lines;
  BEN_TRACE_LINE(841);
  int64_t idx = (__ben_field_or_len(st.recent_packets) - static_cast<int64_t>(1LL));
  BEN_TRACE_LINE(842);
  int64_t shown = static_cast<int64_t>(0LL);
  BEN_TRACE_LINE(843);
  while (((idx >= static_cast<int64_t>(0LL)) && (shown < static_cast<int64_t>(10LL)))) {
    auto p = st.recent_packets[idx];
    auto pcol = ui_app__c_accent();
    if ((p.direction == ben::String("TX"))) {
      pcol = ui_app__c_teal();
    }
    pkt_lines.push_back(ui__ui_Label((ben::String("[") + ben::to_str(p.direction) + ben::String("] ") + ben::to_str(p.summary) + ben::String(" | ") + ben::to_str(p.hex)), static_cast<int64_t>(11LL), false, true, static_cast<int64_t>(0LL), static_cast<int64_t>(16LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), pcol, ben::String("")));
    idx -= static_cast<int64_t>(1LL);
    shown += static_cast<int64_t>(1LL);
  }
  BEN_TRACE_LINE(852);
  auto pkt_card = ui__ui_Card(static_cast<int64_t>(14LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(14LL), ui_app__c_card(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(22LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(ben::String("Live Protocol Packet Log (0x55 0xAA CRC-16)"), static_cast<int64_t>(14LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(20LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill((ben::to_str(__ben_field_or_len(st.recent_packets)) + ben::String(" frames")), ui_app__c_subcard(), ui_app__c_muted()))), ui__ui_Column(static_cast<int64_t>(3LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, pkt_lines)));
  BEN_TRACE_LINE(860);
  return ui__ui_Column(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ben::move(ble_card), ben::move(guard_card))), ui__ui_Row(static_cast<int64_t>(12LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ben::move(hw_card), ben::move(pinch_card))), ben::move(pkt_card)));
}

El ui_app__build_auto_inspector_sheet(const ImperialState& st, int64_t pid) {
  BEN_TRACE_FN("ui_app__build_auto_inspector_sheet", "src/ui_app.ben", 866);
  BEN_TRACE_LINE(867);
  auto p = chair_proto__auto_program_by_id(pid);
  BEN_TRACE_LINE(868);
  auto is_run = (ben::RsValue::field_or_status(st).auto_program_id == pid);
  BEN_TRACE_LINE(869);
  auto run_lbl = ben::String("Launch on Chair");
  BEN_TRACE_LINE(870);
  if (is_run) {
    run_lbl = ben::String("Running on Chair");
  }
  BEN_TRACE_LINE(872);
  return ui__ui_Sheet([&]() { auto _v0 = ui__ui_Card(static_cast<int64_t>(18LL), static_cast<int64_t>(12LL), static_cast<int64_t>(520LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(16LL), Color{static_cast<int64_t>(22LL), static_cast<int64_t>(26LL), static_cast<int64_t>(38LL), static_cast<int64_t>(248LL)}, Color{static_cast<int64_t>(255LL), static_cast<int64_t>(255LL), static_cast<int64_t>(255LL), static_cast<int64_t>(60LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Row(static_cast<int64_t>(8LL), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui__ui_Label(p.name, static_cast<int64_t>(18LL), true, false, static_cast<int64_t>(0LL), static_cast<int64_t>(24LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui_app__badge_pill(p.category, ui_app__c_subcard(), ui_app__c_accent()), ui_app__pill_btn(ben::String("Close"), ben::String("btn:inspect_close"), false, static_cast<int64_t>(70LL), static_cast<int64_t>(26LL)))), ui__ui_WrapLabel(p.subtitle, static_cast<int64_t>(12LL), false, ui_app__c_muted()), ui__ui_Card(static_cast<int64_t>(12LL), static_cast<int64_t>(6LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), ui_app__c_subcard(), ui_app__c_border(), ben::String(""), ben::make_arr_or_tup(ui__ui_Label((ben::String("Target Zones: ") + ben::to_str(p.target_zones)), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Label((ben::String("Techniques: ") + ben::to_str(p.techniques)), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_fg(), ben::String("")), ui__ui_Label((ben::String("Intensity: ") + ben::to_str(p.intensity) + ben::String(" · Default ") + ben::to_str(p.default_mins) + ben::String(" min · BLE 0x") + ben::to_str(chair_proto__hex_byte(((p.ble_code >> static_cast<int64_t>(8LL)) & static_cast<int64_t>(255LL)))) + ben::to_str(chair_proto__hex_byte((p.ble_code & static_cast<int64_t>(255LL))))), static_cast<int64_t>(12LL), false, false, static_cast<int64_t>(0LL), static_cast<int64_t>(18LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), ui_app__c_teal(), ben::String("")))), ui__ui_Row(static_cast<int64_t>(10LL), static_cast<int64_t>(0LL), static_cast<int64_t>(32LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__pill_btn(run_lbl, (ben::String("btn:auto:") + ben::to_str(p.id)), true, static_cast<int64_t>(144LL), static_cast<int64_t>(32LL)), ui_app__pill_btn(ben::String("Clone to Custom Routine"), (ben::String("btn:clone_auto_routine:") + ben::to_str(p.id)), false, static_cast<int64_t>(178LL), static_cast<int64_t>(32LL)))))); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }());
}

El ui_app__glass_menu_item(const ben::String& label, const ben::String& action) {
  BEN_TRACE_FN("ui_app__glass_menu_item", "src/ui_app.ben", 892);
  BEN_TRACE_LINE(893);
  return ui__ui_Button((ben::String("  ") + ben::to_str(label)), static_cast<int64_t>(0LL), static_cast<int64_t>(28LL), static_cast<int64_t>(10LL), static_cast<int64_t>(8LL), static_cast<int64_t>(12LL), true, false, true, true, Color{static_cast<int64_t>(255LL), static_cast<int64_t>(255LL), static_cast<int64_t>(255LL), static_cast<int64_t>(16LL)}, true, ui_app__c_fg(), action);
}

El ui_app__build_quick_menu(int64_t win_w) {
  BEN_TRACE_FN("ui_app__build_quick_menu", "src/ui_app.ben", 895);
  BEN_TRACE_LINE(896);
  auto mx = (win_w - static_cast<int64_t>(438LL));
  BEN_TRACE_LINE(897);
  auto glass_bg = Color{static_cast<int64_t>(20LL), static_cast<int64_t>(24LL), static_cast<int64_t>(34LL), static_cast<int64_t>(248LL)};
  BEN_TRACE_LINE(898);
  auto glass_rim = Color{static_cast<int64_t>(255LL), static_cast<int64_t>(255LL), static_cast<int64_t>(255LL), static_cast<int64_t>(62LL)};
  BEN_TRACE_LINE(899);
  auto panel = ui__ui_Card(static_cast<int64_t>(8LL), static_cast<int64_t>(4LL), static_cast<int64_t>(236LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(12LL), glass_bg, glass_rim, ben::String(""), ben::make_arr_or_tup(ui_app__glass_menu_item(ben::String("Launch Morning (Auto #1)"), ben::String("menu:auto_morning")), ui_app__glass_menu_item(ben::String("Zero-G 1 Recline"), ben::String("menu:zg1")), ui_app__glass_menu_item(ben::String("Zero-G 2 Deep Recline"), ben::String("menu:zg2")), ui__ui_Divider(), ui_app__glass_menu_item(ben::String("Start Telemetry Capture"), ben::String("menu:start_cap")), ui_app__glass_menu_item(ben::String("Query Firmware (0x5106)"), ben::String("menu:query_fw")), ui_app__glass_menu_item(ben::String("Simulate Pinch Trigger"), ben::String("menu:pinch"))));
  BEN_TRACE_LINE(908);
  return ui__ui_Popup(mx, static_cast<int64_t>(52LL), static_cast<int64_t>(236LL), ben::String("menu:close"), [&]() { auto _v0 = ben::move(panel); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }());
}

UiTree ui_app__build_base_tree(const ImperialState& st, const UiViewState& vs, int64_t win_w, int64_t win_h) {
  BEN_TRACE_FN("ui_app__build_base_tree", "src/ui_app.ben", 910);
  BEN_TRACE_LINE(911);
  auto content_kids = ui_app__build_banners(st);
  BEN_TRACE_LINE(912);
  if ((vs.active_tab == ben::String("home"))) {
    content_kids.push_back(ui_app__build_home_view(st));
  } else {
    if ((vs.active_tab == ben::String("auto"))) {
      content_kids.push_back(ui_app__build_auto_view(st, vs));
    } else {
      if ((vs.active_tab == ben::String("manual"))) {
        content_kids.push_back(ui_app__build_manual_view(st, vs));
      } else {
        if ((vs.active_tab == ben::String("routines"))) {
          content_kids.push_back(ui_app__build_routines_view(st, vs));
        } else {
          content_kids.push_back(ui_app__build_device_view(st));
        }
      }
    }
  }
  BEN_TRACE_LINE(923);
  auto body = ui__ui_Row(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), static_cast<int64_t>(0LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, ben::String(""), ben::make_arr_or_tup(ui_app__build_sidebar(st, vs), ui__ui_Scroll(vs.scroll_y, static_cast<int64_t>(16LL), static_cast<int64_t>(12LL), static_cast<int64_t>(1LL), content_kids)));
  BEN_TRACE_LINE(928);
  auto root = ui__ui_Column(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), true, ui_app__c_bg(), ben::make_arr_or_tup(ui_app__build_topbar(st, vs), ben::move(body)));
  BEN_TRACE_LINE(932);
  return ui__ui_build_themed(root, ui__hearth_dark(), win_w, win_h);
}

UiTree ui_app__build_overlay_tree(const ImperialState& st, const UiViewState& vs, int64_t win_w, int64_t win_h) {
  BEN_TRACE_FN("ui_app__build_overlay_tree", "src/ui_app.ben", 934);
  BEN_TRACE_LINE(935);
  ben::Array<El> kids = [&]() { auto _v0 = ui__ui_Spacer(static_cast<int64_t>(1LL)); ben::Array<ben::decay_t<decltype(_v0)>> _a; _a.push_back(_v0); return _a; }();
  BEN_TRACE_LINE(936);
  if ((vs.inspect_prog_id > static_cast<int64_t>(0LL))) {
    kids.push_back(ui_app__build_auto_inspector_sheet(st, vs.inspect_prog_id));
  }
  BEN_TRACE_LINE(938);
  if (vs.quick_menu_open) {
    kids.push_back(ui_app__build_quick_menu(win_w));
  }
  BEN_TRACE_LINE(940);
  auto root = ui__ui_Column(static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(1LL), false, Color{static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL), static_cast<int64_t>(0LL)}, kids);
  BEN_TRACE_LINE(941);
  return ui__ui_build_themed(root, ui__hearth_dark(), win_w, win_h);
}

bool ui_app__has_overlay(const UiViewState& vs) {
  BEN_TRACE_FN("ui_app__has_overlay", "src/ui_app.ben", 943);
  BEN_TRACE_LINE(944);
  return ((vs.inspect_prog_id > static_cast<int64_t>(0LL)) || vs.quick_menu_open);
}

void ui_app__render_ui_frame(int64_t canvas, const ImperialState& st, const UiViewState& vs, int64_t win_w, int64_t win_h) {
  BEN_TRACE_FN("ui_app__render_ui_frame", "src/ui_app.ben", 946);
  BEN_TRACE_LINE(947);
  auto base_tree = ui_app__build_base_tree(st, vs, win_w, win_h);
  BEN_TRACE_LINE(948);
  ui__ui_render_tree_hovered(canvas, base_tree, vs.hovered_action);
  BEN_TRACE_LINE(949);
  if (ui_app__has_overlay(vs)) {
    vulkan__batch_flush(canvas);
    auto ov_tree = ui_app__build_overlay_tree(st, vs, win_w, win_h);
    ui__ui_render_tree_hovered(canvas, ov_tree, vs.hovered_action);
  }
}

ben::String ui_app__hit_test_ui(const ImperialState& st, const UiViewState& vs, int64_t win_w, int64_t win_h, int64_t mx, int64_t my) {
  BEN_TRACE_FN("ui_app__hit_test_ui", "src/ui_app.ben", 955);
  BEN_TRACE_LINE(956);
  if (ui_app__has_overlay(vs)) {
    auto ov_tree = ui_app__build_overlay_tree(st, vs, win_w, win_h);
    auto ov_act = ui__ui_hit_test(ov_tree, mx, my);
    if ((!ov_act.empty())) {
      return ov_act;
    }
  }
  BEN_TRACE_LINE(961);
  auto base_tree = ui_app__build_base_tree(st, vs, win_w, win_h);
  BEN_TRACE_LINE(962);
  return ui__ui_hit_test(base_tree, mx, my);
}

bool ui_app__handle_ui_action(ImperialState& st, UiViewState& vs, const ben::String& act) {
  BEN_TRACE_FN("ui_app__handle_ui_action", "src/ui_app.ben", 964);
  BEN_TRACE_LINE(965);
  if (act.empty()) {
    return false;
  }
  BEN_TRACE_LINE(967);
  if ((act == ben::String("window:close"))) {
    return true;
  }
  BEN_TRACE_LINE(969);
  if ((act == ben::String("window:minimize"))) {
    ui__ui_window_minimize();
    return false;
  }
  BEN_TRACE_LINE(972);
  if ((act == ben::String("window:maximize"))) {
    ui__ui_window_toggle_maximize();
    return false;
  }
  BEN_TRACE_LINE(975);
  if ((act == ben::String("window:drag"))) {
    ui__ui_window_start_move();
    return false;
  }
  BEN_TRACE_LINE(978);
  if (((act == ben::String("menu:close")) || (act == ben::String("popup:close")))) {
    vs.quick_menu_open = false;
    return false;
  }
  BEN_TRACE_LINE(981);
  if ((act == ben::String("btn:toggle_quick_menu"))) {
    vs.quick_menu_open = (!vs.quick_menu_open);
    return false;
  }
  BEN_TRACE_LINE(985);
  if (ben::str_starts_with(act, ben::String("menu:"))) {
    vs.quick_menu_open = false;
    if ((act == ben::String("menu:auto_morning"))) {
      (void)(server__state_apply_action(st, ben::String("auto_prog"), ben::String(""), ben::String(""), static_cast<int64_t>(1LL)));
    } else {
      if ((act == ben::String("menu:zg1"))) {
        (void)(server__state_apply_action(st, ben::String("zero_g"), ben::String(""), ben::String(""), static_cast<int64_t>(1LL)));
      } else {
        if ((act == ben::String("menu:zg2"))) {
          (void)(server__state_apply_action(st, ben::String("zero_g"), ben::String(""), ben::String(""), static_cast<int64_t>(2LL)));
        } else {
          if ((act == ben::String("menu:start_cap"))) {
            (void)(server__state_apply_action(st, ben::String("start_passive_capture"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
          } else {
            if ((act == ben::String("menu:query_fw"))) {
              (void)(server__state_apply_action(st, ben::String("query_firmware"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
            } else {
              if ((act == ben::String("menu:pinch"))) {
                (void)(server__state_apply_action(st, ben::String("toggle_pinch_demo"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
              }
            }
          }
        }
      }
    }
    return false;
  }
  BEN_TRACE_LINE(1001);
  if (ben::str_starts_with(act, ben::String("tab:"))) {
    vs.active_tab = ben::ben_slice(act, static_cast<int64_t>(4LL), static_cast<int64_t>(act.size()));
    vs.scroll_y = static_cast<int64_t>(0LL);
    vs.inspect_prog_id = static_cast<int64_t>(0LL);
    vs.view_routine_id = ben::String("");
    return false;
  }
  BEN_TRACE_LINE(1008);
  if ((act == ben::String("btn:toggle_read_only"))) {
    auto ro = ben::String("true");
    if (st.read_only) {
      ro = ben::String("false");
    }
    (void)(server__state_apply_action(st, ben::String("set_read_only"), ro, ben::String(""), static_cast<int64_t>(0LL)));
  } else {
    if ((act == ben::String("btn:unlock_control"))) {
      (void)(server__state_apply_action(st, ben::String("set_read_only"), ben::String("false"), ben::String(""), static_cast<int64_t>(0LL)));
    } else {
      if (((act == ben::String("btn:EmergencyStop")) || (act == ben::String("btn:estop")))) {
        (void)(server__state_apply_action(st, ben::String("emergency_stop"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
      } else {
        if ((act == ben::String("btn:clear_error"))) {
          (void)(server__state_apply_action(st, ben::String("clear_error"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
        } else {
          if ((act == ben::String("btn:power"))) {
            (void)(server__state_apply_action(st, ben::String("power"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
          } else {
            if ((act == ben::String("btn:pause"))) {
              (void)(server__state_apply_action(st, ben::String("pause"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
            } else {
              if ((act == ben::String("btn:led"))) {
                (void)(server__state_apply_action(st, ben::String("led"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
              } else {
                if ((act == ben::String("btn:sleep"))) {
                  (void)(server__state_apply_action(st, ben::String("sleep"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                } else {
                  if ((act == ben::String("btn:voice"))) {
                    (void)(server__state_apply_action(st, ben::String("voice"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                  } else {
                    if ((act == ben::String("btn:rocking"))) {
                      (void)(server__state_apply_action(st, ben::String("rocking"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                    } else {
                      if ((act == ben::String("btn:scan"))) {
                        (void)(server__state_apply_action(st, ben::String("scan"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                      } else {
                        if ((act == ben::String("btn:disconnect"))) {
                          (void)(server__state_apply_action(st, ben::String("disconnect"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                        } else {
                          if ((act == ben::String("btn:query_fw"))) {
                            (void)(server__state_apply_action(st, ben::String("query_firmware"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                          } else {
                            if ((act == ben::String("btn:toggle_pinch_demo"))) {
                              (void)(server__state_apply_action(st, ben::String("toggle_pinch_demo"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                            } else {
                              if ((act == ben::String("btn:toggle_auto_cap"))) {
                                auto en = ben::String("true");
                                if (st.capture_run.auto_passive) {
                                  en = ben::String("false");
                                }
                                (void)(server__state_apply_action(st, ben::String("set_auto_capture"), en, ben::String(""), static_cast<int64_t>(0LL)));
                              } else {
                                if ((act == ben::String("btn:start_passive_cap"))) {
                                  (void)(server__state_apply_action(st, ben::String("start_passive_capture"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                } else {
                                  if ((act == ben::String("btn:stop_capture"))) {
                                    (void)(server__state_apply_action(st, ben::String("stop_capture"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                  } else {
                                    if ((act == ben::String("btn:start_batch_cap"))) {
                                      (void)(server__state_apply_action(st, ben::String("start_batch_capture"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                    } else {
                                      if ((act == ben::String("btn:start_probe_airbags"))) {
                                        (void)(server__state_apply_action(st, ben::String("start_probe_airbags"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                      } else {
                                        if ((act == ben::String("btn:pause_routine"))) {
                                          (void)(server__state_apply_action(st, ben::String("pause_routine"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                        } else {
                                          if ((act == ben::String("btn:resume_routine"))) {
                                            (void)(server__state_apply_action(st, ben::String("resume_routine"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                          } else {
                                            if ((act == ben::String("btn:stop_routine"))) {
                                              (void)(server__state_apply_action(st, ben::String("stop_routine"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                            } else {
                                              if ((act == ben::String("btn:next_routine_step"))) {
                                                (void)(server__state_apply_action(st, ben::String("next_routine_step"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                              } else {
                                                if ((act == ben::String("btn:air_all_off"))) {
                                                  (void)(server__state_apply_action(st, ben::String("airbag_all_off"), ben::String(""), ben::String(""), static_cast<int64_t>(0LL)));
                                                } else {
                                                  if ((act == ben::String("btn:inspect_close"))) {
                                                    vs.inspect_prog_id = static_cast<int64_t>(0LL);
                                                  } else {
                                                    if ((act == ben::String("btn:view_routine_back"))) {
                                                      vs.view_routine_id = ben::String("");
                                                    } else {
                                                      if (ben::str_starts_with(act, ben::String("btn:zg:"))) {
                                                        auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(7LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(0LL));
                                                        (void)(server__state_apply_action(st, ben::String("zero_g"), ben::String(""), ben::String(""), v));
                                                      } else {
                                                        if (ben::str_starts_with(act, ben::String("btn:act:"))) {
                                                          (void)(server__state_apply_action(st, ben::String("actuator"), ben::ben_slice(act, static_cast<int64_t>(8LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                        } else {
                                                          if (ben::str_starts_with(act, ben::String("btn:heat_back:"))) {
                                                            auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(14LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(0LL));
                                                            (void)(server__state_apply_action(st, ben::String("heat"), ben::String("back"), ben::String(""), v));
                                                          } else {
                                                            if (ben::str_starts_with(act, ben::String("btn:heat_foot:"))) {
                                                              auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(14LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(0LL));
                                                              (void)(server__state_apply_action(st, ben::String("heat"), ben::String("foot"), ben::String(""), v));
                                                            } else {
                                                              if (ben::str_starts_with(act, ben::String("btn:vol:"))) {
                                                                auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(8LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(0LL));
                                                                (void)(server__state_apply_action(st, ben::String("volume"), ben::String(""), ben::String(""), v));
                                                              } else {
                                                                if (ben::str_starts_with(act, ben::String("btn:inspect_auto:"))) {
                                                                  vs.inspect_prog_id = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(15LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(1LL));
                                                                } else {
                                                                  if (ben::str_starts_with(act, ben::String("btn:auto:"))) {
                                                                    auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(9LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(1LL));
                                                                    (void)(server__state_apply_action(st, ben::String("auto_prog"), ben::String(""), ben::String(""), v));
                                                                  } else {
                                                                    if (ben::str_starts_with(act, ben::String("btn:timer:"))) {
                                                                      auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(10LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(20LL));
                                                                      (void)(server__state_apply_action(st, ben::String("timer"), ben::String(""), ben::String(""), v));
                                                                    } else {
                                                                      if (ben::str_starts_with(act, ben::String("btn:4d:"))) {
                                                                        auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(7LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(3LL));
                                                                        (void)(server__state_apply_action(st, ben::String("strength_4d"), ben::String(""), ben::String(""), v));
                                                                      } else {
                                                                        if (ben::str_starts_with(act, ben::String("btn:mech:"))) {
                                                                          vs.selected_mech = ben::ben_slice(act, static_cast<int64_t>(9LL), static_cast<int64_t>(act.size()));
                                                                        } else {
                                                                          if (ben::str_starts_with(act, ben::String("btn:upper_tech:"))) {
                                                                            auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(15LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(1LL));
                                                                            (void)(server__state_apply_action(st, ben::String("upper_tech"), ben::String(""), ben::String(""), v));
                                                                          } else {
                                                                            if (ben::str_starts_with(act, ben::String("btn:lower_tech:"))) {
                                                                              auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(15LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(1LL));
                                                                              (void)(server__state_apply_action(st, ben::String("lower_tech"), ben::String(""), ben::String(""), v));
                                                                            } else {
                                                                              if (ben::str_starts_with(act, ben::String("btn:focus:"))) {
                                                                                auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(10LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(1LL));
                                                                                (void)(server__state_apply_action(st, ben::String("focus_zone"), vs.selected_mech, ben::String(""), v));
                                                                              } else {
                                                                                if (ben::str_starts_with(act, ben::String("btn:width:"))) {
                                                                                  auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(10LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(2LL));
                                                                                  (void)(server__state_apply_action(st, ben::String("width"), ben::String(""), ben::String(""), v));
                                                                                } else {
                                                                                  if (ben::str_starts_with(act, ben::String("btn:speed:"))) {
                                                                                    auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(10LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(3LL));
                                                                                    (void)(server__state_apply_action(st, ben::String("speed"), vs.selected_mech, ben::String(""), v));
                                                                                  } else {
                                                                                    if (ben::str_starts_with(act, ben::String("btn:air:"))) {
                                                                                      auto parts = ben::str_split(act, ben::String(":"));
                                                                                      if ((__ben_field_or_len(parts) >= static_cast<int64_t>(4LL))) {
                                                                                        auto v = string__parse_i64(ben::get_idx<3>(parts), static_cast<int64_t>(0LL));
                                                                                        (void)(server__state_apply_action(st, ben::String("airbag_level"), ben::get_idx<2>(parts), ben::String(""), v));
                                                                                      }
                                                                                    } else {
                                                                                      if (ben::str_starts_with(act, ben::String("btn:foot_roll:"))) {
                                                                                        auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(14LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(0LL));
                                                                                        (void)(server__state_apply_action(st, ben::String("foot_rollers"), ben::String(""), ben::String(""), v));
                                                                                      } else {
                                                                                        if (ben::str_starts_with(act, ben::String("btn:calf_roll:"))) {
                                                                                          auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(14LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(0LL));
                                                                                          (void)(server__state_apply_action(st, ben::String("calf_rollers"), ben::String(""), ben::String(""), v));
                                                                                        } else {
                                                                                          if (ben::str_starts_with(act, ben::String("btn:connect:"))) {
                                                                                            (void)(server__state_apply_action(st, ben::String("connect"), ben::ben_slice(act, static_cast<int64_t>(12LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                                                          } else {
                                                                                            if (ben::str_starts_with(act, ben::String("btn:run_routine:"))) {
                                                                                              (void)(server__state_apply_action(st, ben::String("start_routine"), ben::ben_slice(act, static_cast<int64_t>(16LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                                                            } else {
                                                                                              if (ben::str_starts_with(act, ben::String("btn:view_routine:"))) {
                                                                                                vs.view_routine_id = ben::ben_slice(act, static_cast<int64_t>(17LL), static_cast<int64_t>(act.size()));
                                                                                              } else {
                                                                                                if (ben::str_starts_with(act, ben::String("btn:clone_routine:"))) {
                                                                                                  (void)(server__state_apply_action(st, ben::String("clone_routine"), ben::ben_slice(act, static_cast<int64_t>(18LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                                                                } else {
                                                                                                  if (ben::str_starts_with(act, ben::String("btn:del_routine:"))) {
                                                                                                    (void)(server__state_apply_action(st, ben::String("delete_routine"), ben::ben_slice(act, static_cast<int64_t>(16LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                                                                  } else {
                                                                                                    if (ben::str_starts_with(act, ben::String("btn:clone_auto_routine:"))) {
                                                                                                      auto v = string__parse_i64(ben::ben_slice(act, static_cast<int64_t>(23LL), static_cast<int64_t>(act.size())), static_cast<int64_t>(1LL));
                                                                                                      (void)(server__state_apply_action(st, ben::String("clone_auto_routine"), ben::String(""), ben::String(""), v));
                                                                                                      vs.inspect_prog_id = static_cast<int64_t>(0LL);
                                                                                                      vs.active_tab = ben::String("routines");
                                                                                                    } else {
                                                                                                      if (ben::str_starts_with(act, ben::String("btn:scale_routine:"))) {
                                                                                                        auto parts = ben::str_split(act, ben::String(":"));
                                                                                                        if ((__ben_field_or_len(parts) >= static_cast<int64_t>(4LL))) {
                                                                                                          auto mins = string__parse_i64(ben::get_idx<3>(parts), static_cast<int64_t>(20LL));
                                                                                                          (void)(server__state_apply_action(st, ben::String("scale_routine"), ben::get_idx<2>(parts), ben::String(""), mins));
                                                                                                        }
                                                                                                      } else {
                                                                                                        if (ben::str_starts_with(act, ben::String("btn:del_cap:"))) {
                                                                                                          (void)(server__state_apply_action(st, ben::String("delete_capture"), ben::ben_slice(act, static_cast<int64_t>(12LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                                                                        } else {
                                                                                                          if (ben::str_starts_with(act, ben::String("btn:rebuild_cap:"))) {
                                                                                                            (void)(server__state_apply_action(st, ben::String("rebuild_capture"), ben::ben_slice(act, static_cast<int64_t>(16LL), static_cast<int64_t>(act.size())), ben::String(""), static_cast<int64_t>(0LL)));
                                                                                                            vs.active_tab = ben::String("routines");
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
  BEN_TRACE_LINE(1144);
  return false;
}

