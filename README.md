# Ultra Imperial Chair Control (Rust + Axum + btleplug + Leptos)

Cross-platform, mobile-friendly web app and custom routine sequencer for the **Infinity Ultra Imperial Syner-D** (`RT8801A` / `US047`, Rongtai `RTMSG` BLE protocol).

The completed batch's [telemetry analysis](docs/telemetry-analysis.md) explains the
decoder corrections and replay limits. Its [12 editable routine copies](docs/telemetry-routines.json)
preserve the recorded timing and leave the original routines intact. These copies
approximate exposed controls; they do not reproduce hidden firmware choreography.

## Warranty-Safety Architecture

* **Zero hardware or firmware modifications:** Speaks the exact same standard BLE GATT control protocol as Rongtai's official mobile app.
* **Hard-blocked OTA service:** Only ever accesses GATT service `0000fff0-0000-1000-8000-00805f9b34fb` (`0000fff1` write / `0734594a-a8e7-4b1a-a6b1-cd5243059a57` notify). The Jieli audio/OTA service `0000ae00` is strictly blocked.
* **Allowlisted opcodes only:** `imperial-protocol` can only construct `0x2001` (runtime controls / status poll), `0x2003` (read-only board versions), and `0x5106` (read-only hardware info). Firmware upgrade (`0x60xx`) and flash-write (`0x0241`–`0x0243`) commands are excluded.
* **Starts in Read-Only Safety Mode by default:** Streams live 128-byte chair telemetry without sending any state-changing commands until you explicitly tap **Unlock** in the UI (or pass `--control`).
* **Pinch-safety watchdog:** Monitors all 16 chair anti-pinch sensors in real time and automatically pauses any running custom routine if triggered.

## Building & Running

### Local Development (Nix devShell)
```bash
nix develop -c bash -c '
  ./scripts/build-web.sh target/web --release
  cargo run -p imperial-server -- --static-dir target/web --mac 5C:F8:38:42:A0:7D
'
```

### Nix Flake Docker Image (`buildLayeredImage`)
```bash
nix build .#docker && docker load < result
```

### Offline Demo Simulator Mode
```bash
cargo run -p imperial-server -- --static-dir target/web --demo --control
```
