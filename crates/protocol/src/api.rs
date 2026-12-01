//! Shared REST / WebSocket payloads between `imperial-server` and `imperial-web` (Leptos WASM).

use crate::capture::{CaptureRunState, CaptureSummary};
use crate::commands::ChairCommand;
use crate::routine::{Routine, RoutineRunState};
use crate::status::{BoardFirmwareInfo, BoardVersion, ChairHardwareInfo, ChairStatus};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct BleDeviceInfo {
    pub id: String,
    pub name: String,
    pub address: String,
    pub rssi: Option<i16>,
    pub is_rtmsg: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum BleConnectionState {
    Disconnected,
    Scanning,
    Connecting,
    Connected,
    Demo,
}

impl Default for BleConnectionState {
    fn default() -> Self {
        Self::Disconnected
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct RawPacketEntry {
    pub timestamp_ms: u64,
    pub direction: String, // "TX" or "RX"
    pub summary: String,
    pub hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct BleLinkQuality {
    /// Last measured Bluetooth RSSI in dBm (e.g. -62 dBm).
    pub rssi_dbm: Option<i16>,
    /// Latest round-trip latency (ms) from status poll TX to CRC-verified RX frame.
    pub rtt_ms: Option<u32>,
    /// Percentage (0..=100) of recent status polls answered with a valid CRC frame.
    pub packet_success_pct: u8,
    /// Signal / link strength bars (0 = offline, 1 = weak, 2 = fair, 3 = good, 4 = excellent).
    pub bars: u8,
    /// Human-readable quality label ("Excellent", "Good", "Fair", "Weak", "Offline").
    pub label: String,
    /// Total valid status frames received in current connection.
    pub rx_frames: u64,
}

impl Default for BleLinkQuality {
    fn default() -> Self {
        Self {
            rssi_dbm: None,
            rtt_ms: None,
            packet_success_pct: 0,
            bars: 0,
            label: "Offline".into(),
            rx_frames: 0,
        }
    }
}

impl BleLinkQuality {
    pub fn recompute_bars(&mut self, connected: bool) {
        if !connected {
            self.bars = 0;
            self.label = "Offline".into();
            return;
        }
        let live_bars = if self.rx_frames == 0 {
            3
        } else {
            let rtt = self.rtt_ms.unwrap_or(100);
            if self.packet_success_pct >= 95 && rtt <= 200 {
                4
            } else if self.packet_success_pct >= 85 && rtt <= 400 {
                3
            } else if self.packet_success_pct >= 60 {
                2
            } else {
                1
            }
        };
        let bars = match self.rssi_dbm {
            Some(rssi) => {
                let rssi_bars = if rssi >= -65 {
                    4
                } else if rssi >= -75 {
                    3
                } else if rssi >= -85 {
                    2
                } else {
                    1
                };
                rssi_bars.min(live_bars)
            }
            None => live_bars,
        };
        self.bars = bars;
        self.label = match bars {
            4 => "Excellent",
            3 => "Good",
            2 => "Fair",
            1 => "Weak",
            _ => "Offline",
        }
        .into();
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct AppSnapshot {
    pub connection: BleConnectionState,
    pub demo_mode: bool,
    pub read_only: bool,
    pub connected_device_name: Option<String>,
    pub connected_address: Option<String>,
    pub link_quality: BleLinkQuality,
    pub last_error: Option<String>,
    pub hardware_info: Option<ChairHardwareInfo>,
    pub board_versions: Vec<BoardVersion>,
    /// Each board's own firmware description (version, board type, flash layout), filled in
    /// by [`ClientAction::QueryBoardFirmware`].
    #[serde(default)]
    pub board_firmware: Vec<BoardFirmwareInfo>,
    pub status: ChairStatus,
    pub discovered_devices: Vec<BleDeviceInfo>,
    pub routines: Vec<Routine>,
    pub routine_run: RoutineRunState,
    pub capture_run: CaptureRunState,
    pub captures: Vec<CaptureSummary>,
    pub recent_packets: Vec<RawPacketEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ClientAction {
    Scan,
    Connect { address: String },
    Disconnect,
    SetReadOnly { read_only: bool },
    SendCommand { command: ChairCommand },
    EmergencyStop,
    /// Ask each updatable board for its firmware info (read-only `0x5106`, as the vendor app does).
    QueryBoardFirmware,
    StartRoutine { routine_id: String },
    PauseRoutine,
    ResumeRoutine,
    StopRoutine,
    NextRoutineStep,
    SaveRoutine { routine: Routine },
    DeleteRoutine { routine_id: String },
    /// Toggle passive auto-capture whenever any built-in Auto Program runs on the chair (Read-Only safe).
    SetAutoCapture { enabled: bool },
    /// Start passive recording of whatever program is currently running on the chair (Read-Only safe).
    StartPassiveCapture,
    /// Stop active capture (passive or batch) and transform & save captured telemetry so far.
    StopCapture,
    /// Guided multi-program capture queue (requires Control unlocked; includes motor cool-down breaks).
    StartBatchCapture {
        program_ids: Vec<u8>,
        per_program_mins: u8,
        cooldown_mins: u8,
    },
    /// Labeled airbag-map probe: each airbag zone alone, then all together (~7 min).
    StartTelemetryProbe,
    /// Re-transform a saved capture into an editable Custom Routine.
    TransformCapture { capture_id: String },
    /// Delete a saved telemetry capture file.
    DeleteCapture { capture_id: String },
}
