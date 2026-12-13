#include "ben_common.hpp"

int64_t print_usage() {
  BEN_TRACE_FN("print_usage", "src/main.ben", 10);
  BEN_TRACE_LINE(11);
  ben::print(ben::String("Infinity Ultra Imperial Massage Chair Controller (pure BenLang)"));
  BEN_TRACE_LINE(12);
  ben::print(ben::String(""));
  BEN_TRACE_LINE(13);
  ben::print(ben::String("Usage: imperial-ben [OPTIONS] [SUBCOMMAND]"));
  BEN_TRACE_LINE(14);
  ben::print(ben::String(""));
  BEN_TRACE_LINE(15);
  ben::print(ben::String("Server & Companion Options:"));
  BEN_TRACE_LINE(16);
  ben::print(ben::String("      --server             Run headless POSIX TCP HTTP + WebSocket API server"));
  BEN_TRACE_LINE(17);
  ben::print(ben::String("      --bind <ADDR>        Bind address [default: 127.0.0.1]"));
  BEN_TRACE_LINE(18);
  ben::print(ben::String("      --port <PORT>        HTTP/WS port (serves /api/snapshot, /api/action, /ws, /api/auth/*, /api/captures/{id})"));
  BEN_TRACE_LINE(19);
  ben::print(ben::String("      --mac <MAC>          Auto-connect BLE chair MAC address"));
  BEN_TRACE_LINE(20);
  ben::print(ben::String("      --demo               Use built-in RT8801A demo simulator"));
  BEN_TRACE_LINE(21);
  ben::print(ben::String("      --read-only          Start in Read-Only Safety Mode (locks chair writes)"));
  BEN_TRACE_LINE(22);
  ben::print(ben::String("      --control            Unlock Control Mode on startup"));
  BEN_TRACE_LINE(23);
  ben::print(ben::String("      --static-dir <DIR>   Static SPA directory"));
  BEN_TRACE_LINE(24);
  ben::print(ben::String("      --data-dir <DIR>     Data directory for routines, sessions, and captures"));
  BEN_TRACE_LINE(25);
  ben::print(ben::String("      --username <USER>    Auth username [default: admin]"));
  BEN_TRACE_LINE(26);
  ben::print(ben::String("      --password <PASS>    Auth password"));
  BEN_TRACE_LINE(27);
  ben::print(ben::String("      --no-auth            Disable cookie authentication"));
  BEN_TRACE_LINE(28);
  ben::print(ben::String("      --tab <TAB>          Initial BenUI tab (home, auto, manual, routines, device)"));
  BEN_TRACE_LINE(29);
  ben::print(ben::String("      --quick-menu         Open Liquid Glass Quick Menu on startup"));
  BEN_TRACE_LINE(30);
  ben::print(ben::String("  -h, --help               Print help"));
  BEN_TRACE_LINE(31);
  ben::print(ben::String(""));
  BEN_TRACE_LINE(32);
  ben::print(ben::String("Probe Analysis Subcommands:"));
  BEN_TRACE_LINE(33);
  ben::print(ben::String("  rerun | judge | audit-bits | builtin-extras | marks"));
  BEN_TRACE_LINE(34);
  ben::print(ben::String(""));
  BEN_TRACE_LINE(35);
  ben::print(ben::String("Probe Live Chair Subcommands:"));
  BEN_TRACE_LINE(36);
  ben::print(ben::String("  track | calibrate | handoff | position | recline-keys | recline-coupling | steering-check | recline-check"));
  BEN_TRACE_LINE(37);
  return static_cast<int64_t>(0LL);
}

int64_t run_main() {
  BEN_TRACE_FN("run_main", "src/main.ben", 39);
  BEN_TRACE_LINE(40);
  auto args = ben::cli_args();
  BEN_TRACE_LINE(41);
  auto sub = cli__cli_subcommand(args);
  BEN_TRACE_LINE(43);
  if ((((sub == ben::String("--help")) || (sub == ben::String("-h"))) || (sub.empty() && (cli__cli_has_flag(args, ben::String("--help")) || cli__cli_has_flag(args, ben::String("-h")))))) {
    return print_usage();
  }
  BEN_TRACE_LINE(46);
  if (((!sub.empty()) && probe__is_probe_subcommand(sub))) {
    return probe__run_probe_subcommand(sub, args);
  }
  BEN_TRACE_LINE(49);
  auto bind_addr = cli__cli_flag_value(args, ben::String("--bind"), ben::String("127.0.0.1"));
  BEN_TRACE_LINE(50);
  auto port_str = cli__cli_flag_value(args, ben::String("--port"), ben::String("0"));
  BEN_TRACE_LINE(51);
  auto port = string__parse_i64(port_str, static_cast<int64_t>(0LL));
  BEN_TRACE_LINE(52);
  auto mac = cli__cli_flag_value(args, ben::String("--mac"), ben::String(""));
  BEN_TRACE_LINE(53);
  auto data_dir = cli__cli_flag_value(args, ben::String("--data-dir"), ben::String(""));
  BEN_TRACE_LINE(54);
  auto username = cli__cli_flag_value(args, ben::String("--username"), ben::String("admin"));
  BEN_TRACE_LINE(55);
  auto password = cli__cli_flag_value(args, ben::String("--password"), ben::String("imperial"));
  BEN_TRACE_LINE(56);
  auto no_auth = cli__cli_has_flag(args, ben::String("--no-auth"));
  BEN_TRACE_LINE(57);
  auto is_server = (cli__cli_has_flag(args, ben::String("--server")) || (port > static_cast<int64_t>(0LL)));
  BEN_TRACE_LINE(58);
  auto demo = true;
  BEN_TRACE_LINE(59);
  if (((!mac.empty()) && (!cli__cli_has_flag(args, ben::String("--demo"))))) {
    demo = false;
  }
  BEN_TRACE_LINE(61);
  auto read_only = cli__cli_has_flag(args, ben::String("--read-only"));
  BEN_TRACE_LINE(62);
  if (cli__cli_has_flag(args, ben::String("--control"))) {
    read_only = false;
  }
  BEN_TRACE_LINE(65);
  auto st = server__imperial_state_new(demo, read_only, mac, data_dir, username, password, no_auth);
  BEN_TRACE_LINE(67);
  if (is_server) {
    auto bind_port = ben::move(port);
    if ((bind_port <= static_cast<int64_t>(0LL))) {
      bind_port = static_cast<int64_t>(3030LL);
    }
    return server__run_http_server(st, bind_addr, bind_port);
  }
  BEN_TRACE_LINE(74);
  auto vs = ui_app__ui_view_state_new();
  BEN_TRACE_LINE(75);
  auto init_tab = cli__cli_flag_value(args, ben::String("--tab"), ben::String("home"));
  BEN_TRACE_LINE(76);
  if ((!init_tab.empty())) {
    vs.active_tab = ben::move(init_tab);
  }
  BEN_TRACE_LINE(78);
  if (cli__cli_has_flag(args, ben::String("--quick-menu"))) {
    vs.quick_menu_open = true;
  }
  BEN_TRACE_LINE(81);
  int64_t win_w = static_cast<int64_t>(960LL);
  BEN_TRACE_LINE(82);
  int64_t win_h = static_cast<int64_t>(640LL);
  BEN_TRACE_LINE(83);
  auto quit = false;
  BEN_TRACE_LINE(85);
  if (ui__ui_window_open_app(ben::String("Ultra Imperial"), ben::String("imperial-ben"), true)) {
    auto init_w = ui__ui_window_width();
    auto init_h = ui__ui_window_height();
    if (((init_w >= static_cast<int64_t>(480LL)) && (init_h >= static_cast<int64_t>(360LL)))) {
      win_w = ben::move(init_w);
      win_h = ben::move(init_h);
    }
    auto canvas = ui__ui_canvas_new(win_w, win_h);
    while ((!quit)) {
      ui_app__render_ui_frame(canvas, st, vs, win_w, win_h);
      (void)(ui__ui_window_present(canvas));
      auto ev = ui__ui_window_wait_event_timeout(static_cast<int64_t>(250LL));
      if ((ev < static_cast<int64_t>(0LL))) {
        quit = true;
      } else {
        if ((ev == static_cast<int64_t>(0LL))) {
          server__state_tick(st);
        } else {
          if ((ev == static_cast<int64_t>(1LL))) {
            auto act = ui_app__hit_test_ui(st, vs, win_w, win_h, ui__ui_mouse_x(), ui__ui_mouse_y());
            if (ui_app__handle_ui_action(st, vs, act)) {
              quit = true;
            }
          } else {
            if ((ev == static_cast<int64_t>(2LL))) {
              auto nw = ui__ui_window_width();
              auto nh = ui__ui_window_height();
              if (((nw >= static_cast<int64_t>(480LL)) && (nh >= static_cast<int64_t>(360LL)))) {
                win_w = nw;
                win_h = nh;
                ui__ui_canvas_resize(canvas, win_w, win_h);
              }
            } else {
              if ((ev == static_cast<int64_t>(3LL))) {
                vs.scroll_y = (vs.scroll_y + ui__ui_scroll_dy());
                if ((vs.scroll_y < static_cast<int64_t>(0LL))) {
                  vs.scroll_y = static_cast<int64_t>(0LL);
                }
              } else {
                if ((ev == static_cast<int64_t>(5LL))) {
                  vs.hovered_action = ui_app__hit_test_ui(st, vs, win_w, win_h, ui__ui_mouse_x(), ui__ui_mouse_y());
                } else {
                  if ((ev == static_cast<int64_t>(6LL))) {
                    vs.quick_menu_open = (!vs.quick_menu_open);
                  }
                }
              }
            }
          }
        }
      }
    }
    return static_cast<int64_t>(0LL);
  }
  BEN_TRACE_LINE(122);
  ben::print(ben::String("imperial-ben: ready"));
  BEN_TRACE_LINE(123);
  return static_cast<int64_t>(0LL);
}

