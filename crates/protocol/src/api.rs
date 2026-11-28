//! Shared REST / WebSocket payloads between `imperial-server` and `imperial-web` (Leptos WASM).

use crate::commands::ChairCommand;
use crate::routine::{Routine, RoutineRunState};
use crate::status::{BoardVersion, ChairHardwareInfo, ChairStatus};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BleDeviceInfo {
    pub id: String,
    pub name: String,
    pub address: String,
    pub rssi: Option<i16>,
    pub is_rtmsg: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
pub struct RawPacketEntry {
    pub timestamp_ms: u64,
    pub direction: String, // "TX" or "RX"
    pub summary: String,
    pub hex: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub connection: BleConnectionState,
    pub demo_mode: bool,
    pub read_only: bool,
    pub connected_device_name: Option<String>,
    pub connected_address: Option<String>,
    pub last_error: Option<String>,
    pub hardware_info: Option<ChairHardwareInfo>,
    pub board_versions: Vec<BoardVersion>,
    pub status: ChairStatus,
    pub discovered_devices: Vec<BleDeviceInfo>,
    pub routines: Vec<Routine>,
    pub routine_run: RoutineRunState,
    pub recent_packets: Vec<RawPacketEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ClientAction {
    Scan,
    Connect { address: String },
    Disconnect,
    SetReadOnly { read_only: bool },
    SendCommand { command: ChairCommand },
    EmergencyStop,
    StartRoutine { routine_id: String },
    PauseRoutine,
    ResumeRoutine,
    StopRoutine,
    NextRoutineStep,
    SaveRoutine { routine: Routine },
    DeleteRoutine { routine_id: String },
}
