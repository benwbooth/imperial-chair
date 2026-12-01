use crate::demo;
use btleplug::api::{
    Central, Characteristic, Manager as _, Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Adapter, Manager, Peripheral};
use futures::StreamExt;
use imperial_protocol::{
    build_base_info_query, build_key_command, build_status_poll, build_version_query,
    build_board_info_query, bytes_to_hex, decode_base_info, decode_board_firmware_info,
    decode_board_versions, AppSnapshot, BleConnectionState, INFO_QUERY_BOARDS, TARGET_MAIN,
    BleDeviceInfo, BleLinkQuality, ChairCommand, ChairStatus, FrameReassembler, MechMotionTracker,
    RawPacketEntry,
    CMD_ALL_VERSIONS, CMD_BASE_INFO, CMD_STANDARD, FORBIDDEN_OTA_SERVICE_UUID, LOCAL_BLE,
    MANUFACTURER_COMPANY_ID, MANUFACTURER_MAGIC, NOTIFY_CHAR_UUID, SERVICE_UUID, WRITE_CHAR_UUID,
};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{broadcast, Mutex, RwLock};
use tokio::task::JoinHandle;
use tracing::{error, info, warn};
use uuid::Uuid;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

struct ActiveConnection {
    peripheral: Peripheral,
    write_char: Characteristic,
    notify_task: JoinHandle<()>,
    poll_task: JoinHandle<()>,
}

pub struct ChairController {
    pub snapshot: Arc<RwLock<AppSnapshot>>,
    pub tx: broadcast::Sender<AppSnapshot>,
    pub telemetry_tx: broadcast::Sender<(ChairStatus, Vec<u8>)>,
    seq: Arc<AtomicU8>,
    active: Arc<Mutex<Option<ActiveConnection>>>,
    write_lock: Arc<Mutex<()>>,
    /// Who currently needs fast status polling (bitmask of `POLL_BOOST_*`). Normal UI use
    /// polls gently; captures and position-steered routines raise the rate.
    poll_boost: Arc<AtomicU8>,
    /// The chair we are meant to stay connected to: set by `connect`, cleared when the user
    /// disconnects. The link supervisor reconnects to it whenever the link is lost.
    reconnect_target: Arc<Mutex<Option<String>>>,
    /// Serialises connection attempts (the user's and the supervisor's).
    connect_gate: Arc<Mutex<()>>,
}

/// A link that stays silent this long while we keep polling is treated as lost.
const LINK_SILENCE_LIMIT_MS: u64 = 15_000;
/// How often the supervisor looks at the link, and its longest wait between attempts.
const RECONNECT_CHECK_SECS: u64 = 5;
const RECONNECT_MAX_WAIT_SECS: u64 = 30;

/// Fast polling requested by a telemetry capture.
pub const POLL_BOOST_CAPTURE: u8 = 1;
/// Fast polling requested by a routine that steers the mechs by position.
pub const POLL_BOOST_ROUTINE: u8 = 2;

/// Poll period for everyday UI use.
pub const POLL_INTERVAL_IDLE_MS: u64 = 600;
/// Poll period while recording telemetry. The chair answers in ~40–60 ms, so ~6–7 Hz is safe.
pub const POLL_INTERVAL_CAPTURE_MS: u64 = 150;
/// Telemetry-driven snapshot broadcasts to web clients are capped at this period so fast
/// capture polling doesn't flood phones with full snapshots (routines included).
const TELEMETRY_BROADCAST_MIN_MS: u64 = 450;

impl ChairController {
    pub fn new(
        demo_mode: bool,
        read_only: bool,
        routines: Vec<imperial_protocol::Routine>,
        captures: Vec<imperial_protocol::CaptureSummary>,
    ) -> Arc<Self> {
        let mut initial = AppSnapshot {
            connection: if demo_mode {
                BleConnectionState::Demo
            } else {
                BleConnectionState::Disconnected
            },
            demo_mode,
            read_only,
            routines,
            captures,
            ..Default::default()
        };
        if demo_mode {
            initial.connected_device_name = Some("Ultra Imperial-A00041 (Demo)".into());
            initial.connected_address = Some("5C:F8:38:42:A0:7D".into());
            initial.link_quality = BleLinkQuality {
                rssi_dbm: Some(-58),
                rtt_ms: Some(24),
                packet_success_pct: 100,
                bars: 4,
                label: "Excellent".into(),
                rx_frames: 1,
            };
            initial.hardware_info = Some(demo::demo_hardware_info());
            initial.board_versions = demo::demo_board_versions();
            initial.status.sleep_mode = true;
            initial.status.volume = 4;
            initial.status.timer_setting_code = 2;
        }
        let (tx, _) = broadcast::channel(64);
        let (telemetry_tx, _) = broadcast::channel(256);
        Arc::new(Self {
            snapshot: Arc::new(RwLock::new(initial)),
            tx,
            telemetry_tx,
            seq: Arc::new(AtomicU8::new(1)),
            active: Arc::new(Mutex::new(None)),
            write_lock: Arc::new(Mutex::new(())),
            poll_boost: Arc::new(AtomicU8::new(0)),
            reconnect_target: Arc::new(Mutex::new(None)),
            connect_gate: Arc::new(Mutex::new(())),
        })
    }

    /// Keep the chair connected: whenever the link is found lost while a chair is still
    /// wanted, connect to it again. Runs for the life of the server.
    pub fn spawn_link_supervisor(self: &Arc<Self>) {
        let ctrl = Arc::clone(self);
        tokio::spawn(async move {
            let mut wait_secs = RECONNECT_CHECK_SECS;
            loop {
                tokio::time::sleep(Duration::from_secs(wait_secs)).await;
                let lost = {
                    let snap = ctrl.snapshot.read().await;
                    !snap.demo_mode && snap.connection == BleConnectionState::Disconnected
                };
                let target = ctrl.reconnect_target.lock().await.clone();
                let (true, Some(target)) = (lost, target) else {
                    wait_secs = RECONNECT_CHECK_SECS;
                    continue;
                };
                info!("Chair link is down; reconnecting to {target}");
                match ctrl.connect(&target).await {
                    Ok(()) => wait_secs = RECONNECT_CHECK_SECS,
                    Err(e) => {
                        wait_secs = (wait_secs * 2).min(RECONNECT_MAX_WAIT_SECS);
                        warn!("Reconnect to {target} failed ({e}); next attempt in {wait_secs} s");
                    }
                }
            }
        });
    }

    /// The link stopped working underneath us: say so instead of showing stale data. The
    /// supervisor picks it up from here.
    async fn mark_link_lost(&self, why: &str) {
        {
            let mut snap = self.snapshot.write().await;
            if snap.demo_mode || snap.connection != BleConnectionState::Connected {
                return;
            }
            snap.connection = BleConnectionState::Disconnected;
            snap.link_quality = BleLinkQuality::default();
            snap.last_error = Some(format!("Lost the Bluetooth link to the chair ({why}). Reconnecting."));
        }
        self.broadcast().await;
    }

    /// Ask for (or release) fast status polling on behalf of `source` (a `POLL_BOOST_*` bit).
    /// Polling stays fast while anyone still needs it; takes effect on the next poll.
    pub fn set_poll_boost(&self, source: u8, on: bool) {
        let before = if on {
            self.poll_boost.fetch_or(source, Ordering::Relaxed)
        } else {
            self.poll_boost.fetch_and(!source, Ordering::Relaxed)
        };
        let after = if on { before | source } else { before & !source };
        if (before == 0) != (after == 0) {
            info!("BLE status poll interval set to {} ms", self.poll_interval_ms());
        }
    }

    pub fn poll_interval_ms(&self) -> u64 {
        if self.poll_boost.load(Ordering::Relaxed) != 0 {
            POLL_INTERVAL_CAPTURE_MS
        } else {
            POLL_INTERVAL_IDLE_MS
        }
    }

    pub async fn broadcast(&self) {
        let snap = self.snapshot.read().await.clone();
        let _ = self.tx.send(snap);
    }

    fn next_seq(&self) -> u8 {
        let v = self.seq.fetch_add(1, Ordering::Relaxed);
        if v == 0 {
            self.seq.fetch_add(1, Ordering::Relaxed)
        } else {
            v
        }
    }

    async fn push_packet_log(&self, direction: &str, summary: String, bytes: &[u8]) {
        let mut snap = self.snapshot.write().await;
        snap.recent_packets.push(RawPacketEntry {
            timestamp_ms: now_ms(),
            direction: direction.to_string(),
            summary,
            hex: bytes_to_hex(bytes),
        });
        if snap.recent_packets.len() > 60 {
            let excess = snap.recent_packets.len() - 60;
            snap.recent_packets.drain(..excess);
        }
    }

    pub async fn set_error(&self, msg: impl Into<String>) {
        let m = msg.into();
        warn!("Controller error: {m}");
        {
            let mut snap = self.snapshot.write().await;
            snap.last_error = Some(m);
        }
        self.broadcast().await;
    }

    pub async fn set_read_only(&self, read_only: bool) {
        {
            let mut snap = self.snapshot.write().await;
            snap.read_only = read_only;
            snap.last_error = None;
        }
        self.broadcast().await;
    }

    async fn get_adapter() -> Result<Adapter, String> {
        let manager = Manager::new()
            .await
            .map_err(|e| format!("BLE manager init failed: {e}"))?;
        let adapters = manager
            .adapters()
            .await
            .map_err(|e| format!("BLE adapter list failed: {e}"))?;
        adapters
            .into_iter()
            .next()
            .ok_or_else(|| "No Bluetooth LE adapter found on this host".to_string())
    }

    pub async fn scan(&self) -> Result<Vec<BleDeviceInfo>, String> {
        if self.snapshot.read().await.demo_mode {
            let demo_dev = vec![BleDeviceInfo {
                id: "demo-ultra-imperial".into(),
                name: "Ultra Imperial-A00041 (Demo)".into(),
                address: "5C:F8:38:42:A0:7D".into(),
                rssi: Some(-62),
                is_rtmsg: true,
            }];
            {
                let mut snap = self.snapshot.write().await;
                snap.discovered_devices = demo_dev.clone();
            }
            self.broadcast().await;
            return Ok(demo_dev);
        }

        let prev_state = {
            let mut snap = self.snapshot.write().await;
            let prev = snap.connection.clone();
            if prev == BleConnectionState::Disconnected {
                snap.connection = BleConnectionState::Scanning;
            }
            snap.last_error = None;
            prev
        };
        self.broadcast().await;

        let adapter = match Self::get_adapter().await {
            Ok(a) => a,
            Err(e) => {
                self.snapshot.write().await.connection = prev_state;
                self.set_error(e.clone()).await;
                return Err(e);
            }
        };

        adapter
            .start_scan(ScanFilter::default())
            .await
            .map_err(|e| format!("BLE scan start failed: {e}"))?;

        tokio::time::sleep(Duration::from_secs(4)).await;
        let _ = adapter.stop_scan().await;

        let peripherals = adapter
            .peripherals()
            .await
            .map_err(|e| format!("Failed to list BLE peripherals: {e}"))?;

        let service_uuid = Uuid::parse_str(SERVICE_UUID).unwrap();
        let mut devices = Vec::new();
        for p in peripherals {
            if let Ok(Some(props)) = p.properties().await {
                let name = props.local_name.unwrap_or_default();
                let addr = props.address.to_string();
                let has_rtmsg = props
                    .manufacturer_data
                    .get(&MANUFACTURER_COMPANY_ID)
                    .map(|v| v.as_slice() == MANUFACTURER_MAGIC)
                    .unwrap_or(false);
                let has_fff0 = props.services.contains(&service_uuid);
                let name_matches = name.to_lowercase().contains("imperial")
                    || name.starts_with("RT-")
                    || name.starts_with("S80");
                let is_rtmsg = has_rtmsg || has_fff0 || name_matches;
                if is_rtmsg || !name.is_empty() {
                    devices.push(BleDeviceInfo {
                        id: p.id().to_string(),
                        name: if name.is_empty() { addr.clone() } else { name },
                        address: addr,
                        rssi: props.rssi,
                        is_rtmsg,
                    });
                }
            }
        }
        // Sort RTMSG chairs first, then by signal strength.
        devices.sort_by(|a, b| {
            b.is_rtmsg
                .cmp(&a.is_rtmsg)
                .then_with(|| b.rssi.unwrap_or(-120).cmp(&a.rssi.unwrap_or(-120)))
        });

        {
            let mut snap = self.snapshot.write().await;
            snap.discovered_devices = devices.clone();
            if snap.connection == BleConnectionState::Scanning {
                snap.connection = prev_state;
            }
        }
        self.broadcast().await;
        Ok(devices)
    }

    pub async fn connect(self: &Arc<Self>, target_address: &str) -> Result<(), String> {
        if self.snapshot.read().await.demo_mode {
            return Ok(());
        }
        let _gate = self.connect_gate.lock().await;
        *self.reconnect_target.lock().await = Some(target_address.to_string());
        self.drop_link().await;

        {
            let mut snap = self.snapshot.write().await;
            snap.connection = BleConnectionState::Connecting;
            snap.last_error = None;
        }
        self.broadcast().await;

        let adapter = match Self::get_adapter().await {
            Ok(a) => a,
            Err(e) => {
                self.snapshot.write().await.connection = BleConnectionState::Disconnected;
                self.set_error(e.clone()).await;
                return Err(e);
            }
        };

        // Ensure device is discovered and capture fresh RSSI before connecting
        // (Linux BlueZ clears Device1.RSSI once the peripheral stops advertising after connect).
        let target_upper = target_address.to_uppercase();
        let mut found = Self::find_peripheral(&adapter, &target_upper).await?;
        let has_rssi = match &found {
            Some(p) => p
                .properties()
                .await
                .ok()
                .flatten()
                .and_then(|pr| pr.rssi)
                .is_some(),
            None => false,
        };
        if found.is_none() || !has_rssi {
            info!("Scanning briefly for {target_upper} to capture fresh BLE RSSI...");
            let _ = adapter.start_scan(ScanFilter::default()).await;
            let max_iters = if found.is_none() { 10 } else { 4 };
            for _ in 0..max_iters {
                tokio::time::sleep(Duration::from_millis(450)).await;
                found = Self::find_peripheral(&adapter, &target_upper).await?;
                if let Some(p) = &found {
                    let rssi_now = p
                        .properties()
                        .await
                        .ok()
                        .flatten()
                        .and_then(|pr| pr.rssi);
                    if rssi_now.is_some() {
                        break;
                    }
                }
            }
            let _ = adapter.stop_scan().await;
        }

        let Some(peripheral) = found else {
            let msg = format!("BLE chair {target_upper} not found nearby");
            self.snapshot.write().await.connection = BleConnectionState::Disconnected;
            self.set_error(msg.clone()).await;
            return Err(msg);
        };

        let init_props = peripheral.properties().await.ok().flatten();
        let dev_name = init_props
            .as_ref()
            .and_then(|p| p.local_name.clone())
            .unwrap_or_else(|| target_upper.clone());
        let initial_rssi = init_props.and_then(|p| p.rssi);

        info!(
            "Connecting to BLE chair {dev_name} ({target_upper}, RSSI: {:?})...",
            initial_rssi
        );
        if let Err(e) = peripheral.connect().await {
            let msg = format!("BLE connect failed: {e}");
            self.snapshot.write().await.connection = BleConnectionState::Disconnected;
            self.set_error(msg.clone()).await;
            return Err(msg);
        }

        if let Err(e) = peripheral.discover_services().await {
            let _ = peripheral.disconnect().await;
            let msg = format!("BLE service discovery failed: {e}");
            self.snapshot.write().await.connection = BleConnectionState::Disconnected;
            self.set_error(msg.clone()).await;
            return Err(msg);
        }

        let allowed_service = Uuid::parse_str(SERVICE_UUID).unwrap();
        let forbidden_ota = Uuid::parse_str(FORBIDDEN_OTA_SERVICE_UUID).unwrap();
        let write_uuid = Uuid::parse_str(WRITE_CHAR_UUID).unwrap();
        let notify_uuid = Uuid::parse_str(NOTIFY_CHAR_UUID).unwrap();

        let chars = peripheral.characteristics();
        let write_char = chars
            .iter()
            .find(|c| {
                c.service_uuid == allowed_service
                    && c.service_uuid != forbidden_ota
                    && c.uuid == write_uuid
            })
            .cloned()
            .ok_or_else(|| "Control write characteristic 0000fff1 not found in 0000fff0".to_string())?;

        let notify_char = chars
            .iter()
            .find(|c| {
                c.service_uuid == allowed_service
                    && c.service_uuid != forbidden_ota
                    && c.uuid == notify_uuid
            })
            .cloned()
            .ok_or_else(|| "Control notify characteristic 0734594a not found in 0000fff0".to_string())?;

        if let Err(e) = peripheral.subscribe(&notify_char).await {
            let _ = peripheral.disconnect().await;
            let msg = format!("Failed to enable BLE notifications: {e}");
            self.snapshot.write().await.connection = BleConnectionState::Disconnected;
            self.set_error(msg.clone()).await;
            return Err(msg);
        }

        let mut notif_stream = peripheral
            .notifications()
            .await
            .map_err(|e| format!("Failed to open BLE notification stream: {e}"))?;

        let last_poll_tx_ms = Arc::new(AtomicU64::new(0));
        let last_rx_ms = Arc::new(AtomicU64::new(0));
        let poll_history = Arc::new(Mutex::new(VecDeque::<bool>::with_capacity(24)));

        let ctrl_notify = Arc::clone(self);
        let notify_tx_ms = Arc::clone(&last_poll_tx_ms);
        let notify_rx_ms = Arc::clone(&last_rx_ms);
        let notify_task = tokio::spawn(async move {
            let mut reassembler = FrameReassembler::new();
            let mut last_telemetry_broadcast_ms: u64 = 0;
            // Marks each mech as kneading / travelling while its motor angle or position changes.
            let mut mech_tracker = MechMotionTracker::new(1500);
            // Frames the bridge relays that are addressed to something other than us (e.g. the
            // tablet). Counted and logged on first sight so nothing arrives unseen.
            let mut other_frames: std::collections::HashMap<(u8, u8, [u8; 2]), u64> = std::collections::HashMap::new();
            while let Some(data) = notif_stream.next().await {
                let frames = reassembler.push(&data.value);
                for frame in frames {
                    if frame.target != LOCAL_BLE {
                        let seen = other_frames
                            .entry((frame.target, frame.source, frame.raw_cmd))
                            .or_insert(0);
                        *seen += 1;
                        if *seen == 1 || *seen % 1000 == 0 {
                            info!(
                                "RX frame for another address: target=0x{:02X} source=0x{:02X} cmd={:02X}{:02X} len={} seen={} payload={}",
                                frame.target,
                                frame.source,
                                frame.raw_cmd[0],
                                frame.raw_cmd[1],
                                frame.payload.len(),
                                seen,
                                bytes_to_hex(&frame.payload[..frame.payload.len().min(48)])
                            );
                        }
                        continue;
                    }
                    let rx_now = now_ms();
                    // An answer from a board other than the main one is never the chair's status.
                    if frame.source != TARGET_MAIN && frame.cmd != CMD_BASE_INFO {
                        ctrl_notify
                            .push_packet_log(
                                "RX",
                                format!(
                                    "Board 0x{:02X} answered {:02X}{:02X} ({} B)",
                                    frame.source, frame.raw_cmd[0], frame.raw_cmd[1], frame.payload.len()
                                ),
                                &frame.raw,
                            )
                            .await;
                        continue;
                    }
                    notify_rx_ms.store(rx_now, Ordering::Relaxed);
                    if frame.cmd == CMD_STANDARD
                        && rx_now.saturating_sub(last_telemetry_broadcast_ms) < TELEMETRY_BROADCAST_MIN_MS
                    {
                        // Recorders still get every frame; only the UI snapshot push is throttled.
                        if let Some(mut status) = ChairStatus::decode_standard_payload(&frame.payload) {
                            mech_tracker.update(rx_now, &mut status);
                            let _ = ctrl_notify
                                .telemetry_tx
                                .send((status.clone(), frame.payload.clone()));
                            let mut snap = ctrl_notify.snapshot.write().await;
                            snap.status = status;
                            snap.link_quality.rx_frames += 1;
                        }
                        continue;
                    }
                    if frame.cmd == CMD_STANDARD {
                        last_telemetry_broadcast_ms = rx_now;
                    }
                    match frame.cmd {
                        CMD_STANDARD => {
                            if let Some(mut status) = ChairStatus::decode_standard_payload(&frame.payload) {
                                mech_tracker.update(rx_now, &mut status);
                                let _ = ctrl_notify
                                    .telemetry_tx
                                    .send((status.clone(), frame.payload.clone()));
                                let tx_ts = notify_tx_ms.load(Ordering::Relaxed);
                                let rtt = if tx_ts > 0 && rx_now >= tx_ts && rx_now - tx_ts < 5000 {
                                    Some((rx_now - tx_ts) as u32)
                                } else {
                                    None
                                };
                                let mut snap = ctrl_notify.snapshot.write().await;
                                snap.status = status;
                                snap.link_quality.rx_frames += 1;
                                if let Some(ms) = rtt {
                                    snap.link_quality.rtt_ms = Some(ms);
                                }
                                if snap.link_quality.packet_success_pct == 0 {
                                    snap.link_quality.packet_success_pct = 100;
                                }
                                snap.link_quality.recompute_bars(true);
                            }
                        }
                        CMD_ALL_VERSIONS => {
                            let versions = decode_board_versions(&frame.payload);
                            if !versions.is_empty() {
                                ctrl_notify
                                    .push_packet_log(
                                        "RX",
                                        format!("Board versions ({} subsystems)", versions.len()),
                                        &frame.raw,
                                    )
                                    .await;
                                let mut snap = ctrl_notify.snapshot.write().await;
                                snap.board_versions = versions;
                            }
                        }
                        CMD_BASE_INFO => {
                            // Every board answers this with its own firmware description; only
                            // the main board's names the chair itself.
                            let board = decode_board_firmware_info(&frame.payload);
                            let from_main = board.as_ref().map(|b| b.addr == TARGET_MAIN).unwrap_or(true);
                            if let Some(info) = decode_base_info(&frame.payload) {
                                ctrl_notify
                                    .push_packet_log(
                                        "RX",
                                        match &board {
                                            Some(b) => format!(
                                                "Firmware info: {} v{} (type {}, app {} KB)",
                                                b.name, b.version, b.device_id, b.app_size_kb()
                                            ),
                                            None => format!("Hardware: {} ({})", info.model, info.region),
                                        },
                                        &frame.raw,
                                    )
                                    .await;
                                let mut snap = ctrl_notify.snapshot.write().await;
                                if from_main {
                                    snap.hardware_info = Some(info);
                                }
                                if let Some(b) = board {
                                    info!(
                                        "Board 0x{:02X} {} firmware v{} type {} app 0x{:08X}-0x{:08X}",
                                        b.addr, b.name, b.version, b.device_id, b.app_start, b.app_end
                                    );
                                    snap.board_firmware.retain(|x| x.addr != b.addr);
                                    snap.board_firmware.push(b);
                                    snap.board_firmware.sort_by_key(|x| x.addr);
                                }
                            }
                        }
                        other => {
                            info!(
                                "RX unrecognized frame {:02X}{:02X} ({} B) from 0x{:02X}",
                                other[0], other[1], frame.payload.len(), frame.source
                            );
                            ctrl_notify
                                .push_packet_log(
                                    "RX",
                                    format!("Frame {:02X}{:02X} ({}B)", other[0], other[1], frame.payload.len()),
                                    &frame.raw,
                                )
                                .await;
                        }
                    }
                    ctrl_notify.broadcast().await;
                }
            }
            warn!("BLE notification stream ended — marking chair disconnected");
            {
                let mut snap = ctrl_notify.snapshot.write().await;
                snap.connection = BleConnectionState::Disconnected;
                snap.link_quality = BleLinkQuality::default();
            }
            ctrl_notify.broadcast().await;
        });

        let ctrl_poll = Arc::clone(self);
        let poll_peripheral = peripheral.clone();
        let poll_char = write_char.clone();
        let poll_tx_ms = Arc::clone(&last_poll_tx_ms);
        let poll_rx_ms = Arc::clone(&last_rx_ms);
        let poll_hist = Arc::clone(&poll_history);
        let poll_task = tokio::spawn(async move {
            // Initial read-only metadata queries on connect.
            tokio::time::sleep(Duration::from_millis(300)).await;
            let _ = ctrl_poll
                .write_raw_internal(&poll_peripheral, &poll_char, &build_base_info_query(ctrl_poll.next_seq()), "Query hardware info (0x5106)", true)
                .await;
            tokio::time::sleep(Duration::from_millis(250)).await;
            let _ = ctrl_poll
                .write_raw_internal(&poll_peripheral, &poll_char, &build_version_query(ctrl_poll.next_seq()), "Query board versions (0x2003)", true)
                .await;

            let mut last_rssi_ms: u64 = 0;
            let poll_started_ms = now_ms();
            loop {
                tokio::time::sleep(Duration::from_millis(ctrl_poll.poll_interval_ms())).await;
                let prev_tx = poll_tx_ms.load(Ordering::Relaxed);
                let prev_rx = poll_rx_ms.load(Ordering::Relaxed);
                if prev_tx > 0 && prev_tx.saturating_sub(prev_rx.max(poll_started_ms)) > LINK_SILENCE_LIMIT_MS {
                    error!("No answer from the chair for {} s; treating the BLE link as lost", LINK_SILENCE_LIMIT_MS / 1000);
                    ctrl_poll.mark_link_lost("the chair stopped answering").await;
                    break;
                }
                if prev_tx > 0 {
                    let answered = prev_rx >= prev_tx;
                    let pct = {
                        let mut h = poll_hist.lock().await;
                        h.push_back(answered);
                        if h.len() > 20 {
                            h.pop_front();
                        }
                        let ok = h.iter().filter(|&&b| b).count();
                        ((ok * 100) / h.len().max(1)) as u8
                    };
                    let refreshed_rssi = if now_ms().saturating_sub(last_rssi_ms) >= 9_000 {
                        last_rssi_ms = now_ms();
                        poll_peripheral
                            .properties()
                            .await
                            .ok()
                            .flatten()
                            .and_then(|p| p.rssi)
                    } else {
                        None
                    };
                    {
                        let mut snap = ctrl_poll.snapshot.write().await;
                        snap.link_quality.packet_success_pct = pct;
                        if let Some(rssi) = refreshed_rssi {
                            snap.link_quality.rssi_dbm = Some(rssi);
                        }
                        snap.link_quality.recompute_bars(true);
                    }
                    if !answered {
                        ctrl_poll.broadcast().await;
                    }
                }

                poll_tx_ms.store(now_ms(), Ordering::Relaxed);
                let pkt = build_status_poll(ctrl_poll.next_seq());
                if let Err(e) = ctrl_poll
                    .write_raw_internal(&poll_peripheral, &poll_char, &pkt, "Status poll", false)
                    .await
                {
                    error!("BLE status poll write failed: {e}");
                    ctrl_poll.mark_link_lost("a status request could not be sent").await;
                    break;
                }
            }
        });

        {
            let mut active = self.active.lock().await;
            *active = Some(ActiveConnection {
                peripheral,
                write_char,
                notify_task,
                poll_task,
            });
        }
        {
            let mut snap = self.snapshot.write().await;
            snap.connection = BleConnectionState::Connected;
            snap.connected_device_name = Some(dev_name);
            snap.connected_address = Some(target_upper);
            snap.link_quality = BleLinkQuality {
                rssi_dbm: initial_rssi,
                rtt_ms: None,
                packet_success_pct: 100,
                bars: 0,
                label: String::new(),
                rx_frames: 0,
            };
            snap.link_quality.recompute_bars(true);
            snap.last_error = None;
        }
        self.broadcast().await;
        Ok(())
    }

    async fn find_peripheral(adapter: &Adapter, target_upper: &str) -> Result<Option<Peripheral>, String> {
        let list = adapter
            .peripherals()
            .await
            .map_err(|e| format!("Failed to enumerate peripherals: {e}"))?;
        for p in list {
            if let Ok(Some(props)) = p.properties().await {
                if props.address.to_string().to_uppercase() == target_upper {
                    return Ok(Some(p));
                }
            }
        }
        Ok(None)
    }

    /// The user asked to disconnect: forget the chair so the supervisor leaves it alone.
    pub async fn disconnect(&self) {
        *self.reconnect_target.lock().await = None;
        self.drop_link().await;
    }

    /// Tear down the current link, if any, and show the chair as disconnected.
    async fn drop_link(&self) {
        let taken = self.active.lock().await.take();
        if let Some(conn) = taken {
            conn.poll_task.abort();
            conn.notify_task.abort();
            let _ = conn.peripheral.disconnect().await;
        }
        let mut snap = self.snapshot.write().await;
        if !snap.demo_mode {
            snap.connection = BleConnectionState::Disconnected;
            snap.connected_device_name = None;
            snap.connected_address = None;
            snap.link_quality = BleLinkQuality::default();
        }
        drop(snap);
        self.broadcast().await;
    }

    async fn write_raw_internal(
        &self,
        peripheral: &Peripheral,
        write_char: &Characteristic,
        pkt: &[u8],
        log_summary: &str,
        record_log: bool,
    ) -> Result<(), String> {
        // Double-check warranty safety guard at write boundary: NEVER write to 0xAE00.
        let allowed_service = Uuid::parse_str(SERVICE_UUID).unwrap();
        let write_uuid = Uuid::parse_str(WRITE_CHAR_UUID).unwrap();
        if write_char.service_uuid != allowed_service || write_char.uuid != write_uuid {
            return Err("Blocked BLE write to non-allowlisted characteristic".into());
        }
        let _guard = self.write_lock.lock().await;
        peripheral
            .write(write_char, pkt, WriteType::WithResponse)
            .await
            .map_err(|e| format!("BLE write failed: {e}"))?;
        if record_log {
            self.push_packet_log("TX", log_summary.to_string(), pkt).await;
        }
        Ok(())
    }

    /// Send a verified runtime `ChairCommand` (respects Read-Only Mode!).
    /// Ask each updatable board for its firmware info with the read-only `0x5106` query, the
    /// same one the vendor app sends when it lists board versions. Replies land in
    /// `snapshot.board_firmware`. Nothing is written to any board.
    pub async fn query_board_firmware(&self) -> Result<(), String> {
        let (peripheral, write_char) = {
            let guard = self.active.lock().await;
            let Some(conn) = guard.as_ref() else {
                return Err("Chair is not connected over BLE".into());
            };
            (conn.peripheral.clone(), conn.write_char.clone())
        };
        for addr in INFO_QUERY_BOARDS {
            let Some(pkt) = build_board_info_query(addr, self.next_seq()) else { continue };
            self.write_raw_internal(
                &peripheral,
                &write_char,
                &pkt,
                &format!("Query firmware info of board 0x{addr:02X} (0x5106)"),
                true,
            )
            .await?;
            tokio::time::sleep(Duration::from_millis(400)).await;
        }
        Ok(())
    }

    pub async fn send_command(&self, cmd: ChairCommand) -> Result<(), String> {
        let (demo_mode, read_only) = {
            let snap = self.snapshot.read().await;
            (snap.demo_mode, snap.read_only)
        };
        if read_only {
            let msg = "Read-Only Safety Mode is ON — unlock Control Mode to send commands.".to_string();
            self.set_error(msg.clone()).await;
            return Err(msg);
        }

        let Some(key_code) = cmd.to_key_code() else {
            return Err(format!("Unsupported command: {cmd:?}"));
        };
        let pkt = build_key_command(self.next_seq(), key_code);

        if demo_mode {
            {
                let mut snap = self.snapshot.write().await;
                demo::apply_demo_command(&mut snap.status, cmd);
                snap.last_error = None;
            }
            self.push_packet_log("TX", format!("{} (0x{key_code:04X})", cmd.label()), &pkt)
                .await;
            self.broadcast().await;
            return Ok(());
        }

        let (peripheral, write_char) = {
            let guard = self.active.lock().await;
            let Some(conn) = guard.as_ref() else {
                let msg = "Chair is not connected over BLE".to_string();
                drop(guard);
                self.set_error(msg.clone()).await;
                return Err(msg);
            };
            (conn.peripheral.clone(), conn.write_char.clone())
        };

        self.write_raw_internal(
            &peripheral,
            &write_char,
            &pkt,
            &format!("{} (0x{key_code:04X})", cmd.label()),
            true,
        )
        .await?;
        self.broadcast().await;
        Ok(())
    }
}
