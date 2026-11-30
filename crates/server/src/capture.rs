use crate::ble::ChairController;
use crate::sequencer::RoutineSequencer;
use crate::storage;
use imperial_protocol::{
    auto_program_display_name, bytes_to_hex, capture_to_routine, count_detected_phases,
    finalize_unmapped_map, is_builtin_routine_id, record_unmapped_bytes, CaptureRecord,
    AirbagZone, CaptureRunState, CaptureSegment, CapturedFrame, ChairCommand, ChairStatus,
    HeatZone, LowerMechTechnique, MassageTechnique, PhaseSignature, RawFrame,
};
use crate::ble::{POLL_INTERVAL_CAPTURE_MS, POLL_INTERVAL_IDLE_MS};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{info, warn};

/// On RT8801A, `running_state` is `2` or `3` during active massage (`0`=standby, `1`=resetting/upright).
/// Auto-adjust / shoulder scan is indicated specifically by `shoulder_scanning > 0` or `shoulder_adjust_countdown > 0`.
fn is_chair_running(st: &ChairStatus) -> bool {
    st.powered_on && st.running_state >= 2
}

fn is_chair_adjusting(st: &ChairStatus) -> bool {
    st.shoulder_scanning > 0 || st.shoulder_adjust_countdown > 0
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

struct LiveAccumulator {
    program_id: u8,
    program_name: String,
    started_at_ms: u64,
    sample_count: u32,
    exposed_manual_telemetry: bool,
    min_walk: u8,
    max_walk: u8,
    seen_walk: bool,
    unmapped: BTreeMap<usize, Vec<u8>>,
    frames: Vec<CapturedFrame>,
    last_sig: Option<PhaseSignature>,
    last_walk: u8,
    last_saved_t_ms: u64,
    last_unmapped_count: usize,
    raw_frames: Vec<RawFrame>,
    segments: Vec<CaptureSegment>,
    id_prefix: &'static str,
    poll_interval_ms: u32,
}

impl LiveAccumulator {
    fn new(program_id: u8) -> Self {
        Self {
            program_id,
            program_name: auto_program_display_name(program_id),
            started_at_ms: now_ms(),
            sample_count: 0,
            exposed_manual_telemetry: false,
            min_walk: 100,
            max_walk: 0,
            seen_walk: false,
            unmapped: BTreeMap::new(),
            frames: Vec::new(),
            last_sig: None,
            last_walk: 0,
            last_saved_t_ms: 0,
            last_unmapped_count: 0,
            raw_frames: Vec::new(),
            segments: Vec::new(),
            id_prefix: "auto",
            poll_interval_ms: POLL_INTERVAL_CAPTURE_MS as u32,
        }
    }

    fn t_ms(&self) -> u64 {
        now_ms().saturating_sub(self.started_at_ms)
    }

    /// Close the open segment (if any) and start a new labeled one.
    fn begin_segment(&mut self, label: impl Into<String>) {
        let t = self.t_ms();
        self.end_segment();
        self.segments.push(CaptureSegment {
            start_ms: t,
            end_ms: t,
            label: label.into(),
        });
    }

    fn end_segment(&mut self) {
        let t = self.t_ms();
        if let Some(last) = self.segments.last_mut() {
            if last.end_ms == last.start_ms {
                last.end_ms = t;
            }
        }
    }

    fn push(&mut self, status: ChairStatus, payload: &[u8]) {
        let now = now_ms();
        let t_ms = now.saturating_sub(self.started_at_ms);
        self.sample_count += 1;
        self.raw_frames.push(RawFrame::new(t_ms, payload));

        if status.upper_manual_mode > 0 || status.lower_manual_mode > 0 {
            self.exposed_manual_telemetry = true;
        }
        if status.walk_percent > 0 {
            if !self.seen_walk {
                self.min_walk = status.walk_percent;
                self.max_walk = status.walk_percent;
                self.seen_walk = true;
            } else {
                self.min_walk = self.min_walk.min(status.walk_percent);
                self.max_walk = self.max_walk.max(status.walk_percent);
            }
        }
        record_unmapped_bytes(&mut self.unmapped, payload);
        let unmapped_events: usize = self.unmapped.values().map(|v| v.len()).sum();

        let sig = PhaseSignature::from_status(&status);
        let sig_changed = self.last_sig.map(|prev| prev != sig).unwrap_or(true);
        let walk_moved = status.walk_percent.abs_diff(self.last_walk) >= 5;
        let unmapped_changed = unmapped_events != self.last_unmapped_count;
        let heartbeat_due = t_ms.saturating_sub(self.last_saved_t_ms) >= 5_000;

        if sig_changed || walk_moved || unmapped_changed || heartbeat_due {
            self.frames.push(CapturedFrame {
                t_ms,
                status: status.clone(),
                raw_hex: bytes_to_hex(payload),
            });
            self.last_sig = Some(sig);
            self.last_walk = status.walk_percent;
            self.last_saved_t_ms = t_ms;
            self.last_unmapped_count = unmapped_events;
        }
    }

    fn elapsed_secs(&self) -> u32 {
        (now_ms().saturating_sub(self.started_at_ms) / 1000) as u32
    }

    fn into_record(mut self) -> CaptureRecord {
        self.end_segment();
        let duration_secs = self.elapsed_secs().max(1);
        let id = format!("{}-{}-{}", self.id_prefix, self.program_id, self.started_at_ms / 1000);
        let unmapped_byte_changes = finalize_unmapped_map(self.unmapped);
        CaptureRecord {
            id,
            program_id: self.program_id,
            program_name: self.program_name,
            started_at_ms: self.started_at_ms,
            duration_secs,
            sample_count: self.sample_count,
            exposed_manual_telemetry: self.exposed_manual_telemetry,
            min_walk_pct: if self.seen_walk { self.min_walk } else { 0 },
            max_walk_pct: if self.seen_walk { self.max_walk } else { 0 },
            unmapped_byte_changes,
            frames: self.frames,
            generated_routine_id: None,
            poll_interval_ms: self.poll_interval_ms,
            raw_frames: self.raw_frames,
            segments: self.segments,
        }
    }
}

pub struct CaptureEngine {
    ctrl: Arc<ChairController>,
    seq: Arc<RoutineSequencer>,
    task: Mutex<Option<JoinHandle<()>>>,
    stop_flag: Arc<AtomicBool>,
    auto_passive: Arc<AtomicBool>,
}

impl CaptureEngine {
    pub fn new(ctrl: Arc<ChairController>, seq: Arc<RoutineSequencer>) -> Arc<Self> {
        let engine = Arc::new(Self {
            ctrl,
            seq,
            task: Mutex::new(None),
            stop_flag: Arc::new(AtomicBool::new(false)),
            auto_passive: Arc::new(AtomicBool::new(true)),
        });

        // Default Auto-Record to ON so any built-in Auto Program records automatically.
        let init_ctrl = Arc::clone(&engine.ctrl);
        tokio::spawn(async move {
            {
                let mut snap = init_ctrl.snapshot.write().await;
                snap.capture_run.auto_passive = true;
            }
            init_ctrl.broadcast().await;
        });

        // Background passive listener: when `auto_passive` is enabled, automatically
        // records any built-in Auto Program whenever the chair starts running one.
        let bg = Arc::clone(&engine);
        tokio::spawn(async move {
            bg.auto_passive_loop().await;
        });

        engine
    }

    async fn auto_passive_loop(self: Arc<Self>) {
        let mut rx = self.ctrl.telemetry_tx.subscribe();
        let mut active_acc: Option<LiveAccumulator> = None;

        loop {
            match rx.recv().await {
                Ok((status, payload)) => {
                    if !self.auto_passive.load(Ordering::SeqCst) {
                        if let Some(acc) = active_acc.take() {
                            if acc.sample_count >= 5 {
                                let _ = Self::finalize_and_save(&self.ctrl, acc).await;
                            }
                            self.update_idle_state().await;
                        }
                        continue;
                    }

                    // Do not interfere if an explicit passive or batch capture task is running.
                    if self.task.lock().await.is_some() {
                        active_acc = None;
                        continue;
                    }

                    let running_auto = is_chair_running(&status)
                        && !is_chair_adjusting(&status)
                        && !status.paused
                        && status.auto_program_id > 0;

                    match (active_acc.as_mut(), running_auto) {
                        (None, true) => {
                            let pid = status.auto_program_id;
                            info!("Auto-capture started for built-in Auto Program #{pid}");
                            let mut acc = LiveAccumulator::new(pid);
                            acc.push(status, &payload);
                            self.publish_live_state("passive", &acc, &[pid], 0, 1, 0, false, false, 0, 0, None)
                                .await;
                            active_acc = Some(acc);
                        }
                        (Some(acc), true) => {
                            if status.auto_program_id != acc.program_id {
                                let finished = active_acc.take().unwrap();
                                if finished.sample_count >= 5 {
                                    let _ = Self::finalize_and_save(&self.ctrl, finished).await;
                                }
                                let pid = status.auto_program_id;
                                let mut next = LiveAccumulator::new(pid);
                                next.push(status, &payload);
                                self.publish_live_state("passive", &next, &[pid], 0, 1, 0, false, false, 0, 0, None)
                                    .await;
                                active_acc = Some(next);
                            } else {
                                acc.push(status, &payload);
                                if acc.sample_count % 3 == 0 {
                                    self.publish_live_state("passive", acc, &[acc.program_id], 0, 1, 0, false, false, 0, 0, None)
                                        .await;
                                }
                            }
                        }
                        (Some(_), false) => {
                            let finished = active_acc.take().unwrap();
                            if finished.sample_count >= 5 {
                                let _ = Self::finalize_and_save(&self.ctrl, finished).await;
                            }
                            self.update_idle_state().await;
                        }
                        (None, false) => {}
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    }

    pub async fn set_auto_passive(&self, enabled: bool) {
        self.auto_passive.store(enabled, Ordering::SeqCst);
        {
            let mut snap = self.ctrl.snapshot.write().await;
            snap.capture_run.auto_passive = enabled;
        }
        self.ctrl.broadcast().await;
    }

    /// Starts passive recording of whatever program is currently running on the chair (Read-Only safe).
    pub async fn start_passive(self: &Arc<Self>) -> Result<(), String> {
        {
            let snap = self.ctrl.snapshot.read().await;
            if snap.capture_run.active && snap.capture_run.mode == "batch" {
                return Err(
                    "Batch capture is already recording automatically — no need to press Record."
                        .into(),
                );
            }
        }
        self.stop().await;
        self.stop_flag.store(false, Ordering::SeqCst);

        let initial_pid = self.ctrl.snapshot.read().await.status.auto_program_id;
        let engine = Arc::clone(self);
        let stop = Arc::clone(&self.stop_flag);

        let handle = tokio::spawn(async move {
            let mut rx = engine.ctrl.telemetry_tx.subscribe();
            let mut acc = LiveAccumulator::new(initial_pid);
            engine
                .publish_live_state("passive", &acc, &[initial_pid], 0, 1, 0, false, false, 0, 0, None)
                .await;

            let mut ticker = tokio::time::interval(Duration::from_secs(1));
            loop {
                tokio::select! {
                    _ = ticker.tick() => {
                        if stop.load(Ordering::SeqCst) {
                            break;
                        }
                        let st = engine.ctrl.snapshot.read().await.status.clone();
                        engine.publish_live_state("passive", &acc, &[acc.program_id], 0, 1, 0, is_chair_adjusting(&st), false, 0, 0, None).await;
                    }
                    msg = rx.recv() => {
                        if stop.load(Ordering::SeqCst) {
                            break;
                        }
                        if let Ok((status, payload)) = msg {
                            if acc.program_id == 0 && status.auto_program_id > 0 {
                                acc.program_id = status.auto_program_id;
                                acc.program_name = auto_program_display_name(status.auto_program_id);
                            }
                            acc.push(status, &payload);
                        }
                    }
                }
            }

            if acc.sample_count > 0 {
                let _ = Self::finalize_and_save(&engine.ctrl, acc).await;
            }
            engine.update_idle_state().await;
            *engine.task.lock().await = None;
        });

        *self.task.lock().await = Some(handle);
        Ok(())
    }

    /// Runs a guided batch capture across the selected built-in Auto Programs with motor cool-down breaks.
    pub async fn start_batch(
        self: &Arc<Self>,
        program_ids: Vec<u8>,
        per_program_mins: u8,
        cooldown_mins: u8,
    ) -> Result<(), String> {
        {
            let snap = self.ctrl.snapshot.read().await;
            if snap.read_only {
                return Err(
                    "Unlock Control Mode before starting an automated batch capture (click Unlock in the top bar)."
                        .into(),
                );
            }
            if !snap.demo_mode && snap.connection != imperial_protocol::BleConnectionState::Connected {
                return Err(
                    "Chair BLE is not connected yet — wait for the green dot in the top bar and try again."
                        .into(),
                );
            }
        }
        if program_ids.is_empty() {
            return Err("Select at least one Auto Program to capture.".into());
        }

        self.seq.stop().await;
        self.stop().await;
        self.stop_flag.store(false, Ordering::SeqCst);

        let per_mins = per_program_mins.clamp(2, 30);
        let cool_mins = cooldown_mins.min(30);
        let engine = Arc::clone(self);
        let stop = Arc::clone(&self.stop_flag);

        // Publish active batch state immediately so the UI shows feedback & progress bar right away.
        {
            let first_pid = program_ids[0];
            let first_mins = if first_pid == 199 { per_mins.min(8) } else { per_mins };
            let mut snap = self.ctrl.snapshot.write().await;
            snap.last_error = None;
            snap.capture_run = CaptureRunState {
                active: true,
                mode: "batch".into(),
                auto_passive: self.auto_passive.load(Ordering::SeqCst),
                current_program_id: Some(first_pid),
                current_program_name: Some(auto_program_display_name(first_pid)),
                queue_program_ids: program_ids.clone(),
                queue_index: 0,
                queue_total: program_ids.len(),
                adjusting: true,
                cooling_down: false,
                cooldown_remaining_secs: 0,
                cooldown_total_secs: 0,
                elapsed_secs: 0,
                target_secs: (first_mins as u32) * 60,
                frames_recorded: 0,
                phases_detected: 0,
            };
        }
        self.ctrl.broadcast().await;

        let handle = tokio::spawn(async move {
            let total = program_ids.len();
            let demo_mode = engine.ctrl.snapshot.read().await.demo_mode;
            info!(
                "Starting batch telemetry capture for {} programs ({}m each, {}m paused cool-down)",
                total, per_mins, cool_mins
            );

            for (idx, &pid) in program_ids.iter().enumerate() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }

                // Target duration: Demo (#199) is 8 min on the chair, otherwise per_mins.
                let prog_mins = if pid == 199 { per_mins.min(8) } else { per_mins };
                let target_secs = (prog_mins as u32) * 60;
                let hw_timer = match prog_mins {
                    0..=10 => 10,
                    11..=15 => 15,
                    16..=20 => 20,
                    21..=25 => 25,
                    _ => 30,
                };

                // Update UI immediately as we start preparing this program.
                let prep_acc = LiveAccumulator::new(pid);
                engine
                    .publish_live_state("batch", &prep_acc, &program_ids, idx, total, target_secs, true, false, 0, 0, Some(0))
                    .await;

                // Resume from paused cool-down, or power on chair if currently in standby.
                let (powered_now, paused_now) = {
                    let s = &engine.ctrl.snapshot.read().await.status;
                    (s.powered_on, s.paused)
                };
                if !powered_now {
                    if let Err(e) = engine
                        .ctrl
                        .send_command(ChairCommand::Power { on: true })
                        .await
                    {
                        warn!("Batch capture power-on failed: {e}");
                        engine.ctrl.set_error(format!("Batch capture stopped — power-on failed: {e}")).await;
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(2500)).await;
                } else if paused_now {
                    let _ = engine
                        .ctrl
                        .send_command(ChairCommand::Pause { paused: false })
                        .await;
                    tokio::time::sleep(Duration::from_millis(450)).await;
                }

                if stop.load(Ordering::SeqCst) {
                    break;
                }

                // Launch the built-in Auto Program.
                if let Err(e) = engine
                    .ctrl
                    .send_command(ChairCommand::AutoProgram { program_id: pid })
                    .await
                {
                    warn!("Batch capture AutoProgram #{pid} failed: {e}");
                    engine.ctrl.set_error(format!("Batch capture stopped — AutoProgram #{pid} failed: {e}")).await;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(600)).await;

                // Align hardware session timer ceiling (10 / 15 / 20 / 25 / 30).
                if pid != 199 {
                    let _ = engine
                        .ctrl
                        .send_command(ChairCommand::SessionTimer { minutes: hw_timer })
                        .await;
                }

                let mut rx = engine.ctrl.telemetry_tx.subscribe();
                let mut acc = LiveAccumulator::new(pid);
                let wall_started = Instant::now();
                let mut massage_started_at: Option<Instant> = if demo_mode { Some(Instant::now()) } else { None };
                let mut last_skip_sent: Option<Instant> = None;
                let mut timer_aligned_after_scan = false;

                engine
                    .publish_live_state("batch", &acc, &program_ids, idx, total, target_secs, massage_started_at.is_none(), false, 0, 0, Some(0))
                    .await;

                let mut ticker = tokio::time::interval(Duration::from_secs(1));
                let mut pinch_aborted = false;
                let mut seen_running = demo_mode;
                let mut idle_after_run_secs: u32 = 0;

                loop {
                    tokio::select! {
                        _ = ticker.tick() => {
                            if stop.load(Ordering::SeqCst) {
                                break;
                            }
                            let st = engine.ctrl.snapshot.read().await.status.clone();
                            if st.pinch.any_triggered() {
                                warn!("Pinch sensor triggered during batch capture — pausing & aborting!");
                                let _ = engine.ctrl.send_command(ChairCommand::Pause { paused: true }).await;
                                pinch_aborted = true;
                                break;
                            }

                            let wall_secs = wall_started.elapsed().as_secs() as u32;
                            let adjusting_now = is_chair_adjusting(&st);
                            let running_now = is_chair_running(&st) && !st.paused;

                            // Actively skip the chair's shoulder-adjust countdown when detected.
                            if massage_started_at.is_none() {
                                let cooled_skip = last_skip_sent
                                    .map(|t| t.elapsed() >= Duration::from_secs(8))
                                    .unwrap_or(true);
                                if st.shoulder_adjust_countdown > 0 && cooled_skip && wall_secs >= 6 {
                                    info!(
                                        "Auto-adjust active (running_state={}, scan={}, countdown={}) — sending SkipShoulderAdjust (0x21FE)",
                                        st.running_state, st.shoulder_scanning, st.shoulder_adjust_countdown
                                    );
                                    let _ = engine
                                        .ctrl
                                        .send_command(ChairCommand::SkipShoulderAdjust)
                                        .await;
                                    last_skip_sent = Some(Instant::now());
                                }

                                // Transition to active massage timing once auto-adjust finishes
                                // (wait >= 4s so the chair has time to raise shoulder_scanning=1 if scanning).
                                let active_massage = running_now && !adjusting_now && wall_secs >= 4;
                                if active_massage || wall_secs >= 240 {
                                    info!(
                                        "Auto Program #{pid} entered active massage after {wall_secs}s (running_state={}, rem={}s)",
                                        st.running_state, st.remain_seconds
                                    );
                                    massage_started_at = Some(Instant::now());
                                    seen_running = true;
                                    if pid != 199 && !timer_aligned_after_scan && st.timer_minutes() != hw_timer {
                                        timer_aligned_after_scan = true;
                                        let _ = engine
                                            .ctrl
                                            .send_command(ChairCommand::SessionTimer { minutes: hw_timer })
                                            .await;
                                    }
                                }
                            }

                            let is_adjusting_phase = massage_started_at.is_none();
                            let massage_elapsed = massage_started_at
                                .map(|t| t.elapsed().as_secs() as u32)
                                .unwrap_or(0);

                            engine
                                .publish_live_state(
                                    "batch",
                                    &acc,
                                    &program_ids,
                                    idx,
                                    total,
                                    target_secs,
                                    is_adjusting_phase,
                                    false,
                                    0,
                                    0,
                                    Some(if is_adjusting_phase { wall_secs } else { massage_elapsed }),
                                )
                                .await;

                            if massage_elapsed >= target_secs {
                                break;
                            }
                            if wall_secs >= target_secs + 360 {
                                warn!("Auto Program #{pid} hit hard wall-time cap ({wall_secs}s)");
                                break;
                            }

                            // When another program follows in the queue, catch the chair ~5s before
                            // its hardware timer hits 0:00 so we can Pause for cool-down while
                            // staying reclined — avoiding a fresh 3-minute shoulder scan on the next program!
                            if idx + 1 < total
                                && seen_running
                                && massage_elapsed >= 60
                                && running_now
                                && st.remain_seconds > 0
                                && st.remain_seconds <= 5
                            {
                                info!(
                                    "Auto Program #{pid} reached final {}s (captured {}s massage) — pausing before auto-power-off to skip re-scan on next program",
                                    st.remain_seconds, massage_elapsed
                                );
                                break;
                            }

                            if running_now && !adjusting_now {
                                seen_running = true;
                                idle_after_run_secs = 0;
                            } else if seen_running && massage_elapsed >= 60 {
                                idle_after_run_secs += 1;
                                if idle_after_run_secs >= 6 {
                                    info!("Auto Program #{pid} completed early at {massage_elapsed}s");
                                    break;
                                }
                            }
                        }
                        msg = rx.recv() => {
                            if stop.load(Ordering::SeqCst) {
                                break;
                            }
                            if let Ok((status, payload)) = msg {
                                if status.pinch.any_triggered() {
                                    warn!("Pinch sensor triggered during batch capture — pausing & aborting!");
                                    let _ = engine.ctrl.send_command(ChairCommand::Pause { paused: true }).await;
                                    pinch_aborted = true;
                                    break;
                                }
                                acc.push(status, &payload);
                            }
                        }
                    }
                }

                if acc.sample_count > 0 {
                    let _ = Self::finalize_and_save(&engine.ctrl, acc).await;
                }

                if pinch_aborted || stop.load(Ordering::SeqCst) {
                    break;
                }

                // Rest motors & heaters between programs using Pause (keeps chair reclined &
                // powered on so the next Auto Program skips the 3-minute shoulder auto-adjust!).
                if idx + 1 < total {
                    let _ = engine
                        .ctrl
                        .send_command(ChairCommand::Pause { paused: true })
                        .await;
                    let _ = engine
                        .ctrl
                        .send_command(ChairCommand::Heat { zone: HeatZone::All, level: 0 })
                        .await;
                    let cool_total = (cool_mins as u32) * 60;
                    let mut cool_left = cool_total;
                    if cool_left > 0 {
                        let next_pid = program_ids[idx + 1];
                        let dummy = LiveAccumulator::new(next_pid);
                        let mut cool_tick = tokio::time::interval(Duration::from_secs(1));
                        while cool_left > 0 && !stop.load(Ordering::SeqCst) {
                            engine
                                .publish_live_state(
                                    "batch",
                                    &dummy,
                                    &program_ids,
                                    idx + 1,
                                    total,
                                    0,
                                    false,
                                    true,
                                    cool_left,
                                    cool_total,
                                    Some(0),
                                )
                                .await;
                            cool_tick.tick().await;
                            cool_left = cool_left.saturating_sub(1);
                        }
                    } else {
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    }
                }
            }

            // Return chair upright and power off cleanly at end of batch.
            if !engine.ctrl.snapshot.read().await.read_only {
                let _ = engine
                    .ctrl
                    .send_command(ChairCommand::Power { on: false })
                    .await;
            }
            info!("Batch telemetry capture finished");
            engine.update_idle_state().await;
            *engine.task.lock().await = None;
        });

        *self.task.lock().await = Some(handle);
        Ok(())
    }

    /// Telemetry-map probe: fires one airbag zone / lower-mech technique at a time and records
    /// every status frame with a label per step, so the undocumented live bytes (9–11, 48–51,
    /// 68–79) can be matched to the hardware that moved. Takes ~11 minutes.
    pub async fn start_probe(self: &Arc<Self>) -> Result<(), String> {
        self.start_probe_plan(probe_plan(), "Telemetry map probe").await
    }

    /// Lower-mech probe: each lower technique alone at two speeds, then a power cycle so the
    /// lower mech is really stopped, then upper techniques alone. Looks for bytes that only
    /// respond to the lower mech. Takes ~12 minutes.
    pub async fn start_lower_probe(self: &Arc<Self>) -> Result<(), String> {
        self.start_probe_plan(lower_mech_probe_plan(), "Lower-mech probe").await
    }

    async fn start_probe_plan(self: &Arc<Self>, plan: Vec<ProbeStep>, name: &'static str) -> Result<(), String> {
        {
            let snap = self.ctrl.snapshot.read().await;
            if snap.read_only {
                return Err("Unlock Control Mode before running the telemetry-map probe.".into());
            }
            if snap.routine_run.active {
                return Err("Stop the running routine before starting the telemetry-map probe.".into());
            }
        }
        self.stop().await;
        self.stop_flag.store(false, Ordering::SeqCst);

        let engine = Arc::clone(self);
        let stop = Arc::clone(&self.stop_flag);
        let handle = tokio::spawn(async move {
            let total = plan.len();
            let mut acc = LiveAccumulator::new(0);
            acc.id_prefix = "probe";
            let mut rx = engine.ctrl.telemetry_tx.subscribe();
            let mut pinch_aborted = false;
            let mut last_skip_sent: Option<Instant> = None;
            info!("Starting {name} ({total} steps)");

            'steps: for (idx, step) in plan.iter().enumerate() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                acc.program_name = format!("{name} · {}", step.label);
                engine
                    .publish_live_state("probe", &acc, &[], idx, total, step.hold_secs, false, false, 0, 0, Some(0))
                    .await;
                for cmd in &step.start {
                    if let Err(e) = engine.ctrl.send_command(cmd.clone()).await {
                        warn!("Probe step '{}' command failed: {e}", step.label);
                        engine.ctrl.set_error(format!("Telemetry probe stopped — command failed: {e}")).await;
                        break 'steps;
                    }
                    tokio::time::sleep(Duration::from_millis(350)).await;
                }
                acc.begin_segment(step.label.clone());
                let started = Instant::now();
                let mut ticker = tokio::time::interval(Duration::from_secs(1));
                loop {
                    tokio::select! {
                        _ = ticker.tick() => {
                            if stop.load(Ordering::SeqCst) {
                                break 'steps;
                            }
                            let st = engine.ctrl.snapshot.read().await.status.clone();
                            if st.pinch.any_triggered() {
                                pinch_aborted = true;
                                break 'steps;
                            }
                            // Manual starts can trigger the 3-minute shoulder scan; skip it.
                            if st.shoulder_adjust_countdown > 0
                                && last_skip_sent.map(|t| t.elapsed() >= Duration::from_secs(8)).unwrap_or(true)
                            {
                                let _ = engine.ctrl.send_command(ChairCommand::SkipShoulderAdjust).await;
                                last_skip_sent = Some(Instant::now());
                            }
                            let held = started.elapsed().as_secs() as u32;
                            engine
                                .publish_live_state("probe", &acc, &[], idx, total, step.hold_secs, is_chair_adjusting(&st), false, 0, 0, Some(held))
                                .await;
                            if held >= step.hold_secs {
                                break;
                            }
                        }
                        msg = rx.recv() => {
                            if let Ok((status, payload)) = msg {
                                if status.pinch.any_triggered() {
                                    pinch_aborted = true;
                                    break 'steps;
                                }
                                acc.push(status, &payload);
                            }
                        }
                    }
                }
                for cmd in &step.end {
                    let _ = engine.ctrl.send_command(cmd.clone()).await;
                    tokio::time::sleep(Duration::from_millis(350)).await;
                }
            }

            if pinch_aborted {
                warn!("Pinch sensor triggered during telemetry probe — pausing & aborting!");
                let _ = engine.ctrl.send_command(ChairCommand::Pause { paused: true }).await;
            } else if !engine.ctrl.snapshot.read().await.read_only {
                let _ = engine.ctrl.send_command(ChairCommand::Power { on: false }).await;
            }
            acc.program_name = name.into();
            if acc.sample_count > 0 {
                let rec = acc.into_record();
                match storage::save_capture(&rec) {
                    Ok(()) => engine.refresh_summaries().await,
                    Err(e) => warn!("Saving telemetry probe failed: {e}"),
                }
            }
            info!("Telemetry-map probe finished");
            engine.update_idle_state().await;
            *engine.task.lock().await = None;
        });
        *self.task.lock().await = Some(handle);
        Ok(())
    }

    pub async fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        let handle = self.task.lock().await.take();
        if let Some(h) = handle {
            // Give the capture loop up to 2s to flush and save what it captured so far.
            let _ = tokio::time::timeout(Duration::from_secs(2), h).await;
        }
        self.update_idle_state().await;
    }

    pub async fn retransform_capture(&self, capture_id: &str) -> Result<(), String> {
        let mut rec = storage::load_capture(capture_id)?;
        let routine = capture_to_routine(&rec);
        if routine.steps.is_empty() {
            return Err("Capture has no convertible active massage frames".into());
        }
        rec.generated_routine_id = Some(routine.id.clone());
        storage::save_capture(&rec)?;
        Self::upsert_generated_routine(&self.ctrl, routine).await?;
        self.refresh_summaries().await;
        Ok(())
    }

    pub async fn delete_capture(&self, capture_id: &str) -> Result<(), String> {
        storage::delete_capture(capture_id)?;
        self.refresh_summaries().await;
        Ok(())
    }

    async fn refresh_summaries(&self) {
        let summaries = storage::load_capture_summaries();
        {
            let mut snap = self.ctrl.snapshot.write().await;
            snap.captures = summaries;
        }
        self.ctrl.broadcast().await;
    }

    #[allow(clippy::too_many_arguments)]
    async fn publish_live_state(
        &self,
        mode: &str,
        acc: &LiveAccumulator,
        queue_program_ids: &[u8],
        queue_index: usize,
        queue_total: usize,
        target_secs: u32,
        adjusting: bool,
        cooling_down: bool,
        cooldown_remaining_secs: u32,
        cooldown_total_secs: u32,
        elapsed_override: Option<u32>,
    ) {
        // Any active recording polls the chair fast so short airbag / lower-mech pulses are caught.
        self.ctrl.set_poll_interval_ms(POLL_INTERVAL_CAPTURE_MS);
        let phases = count_detected_phases(&acc.frames);
        let auto_passive = self.auto_passive.load(Ordering::SeqCst);
        {
            let mut snap = self.ctrl.snapshot.write().await;
            snap.capture_run = CaptureRunState {
                active: true,
                mode: mode.into(),
                auto_passive,
                current_program_id: Some(acc.program_id),
                current_program_name: Some(acc.program_name.clone()),
                queue_program_ids: queue_program_ids.to_vec(),
                queue_index,
                queue_total,
                adjusting,
                cooling_down,
                cooldown_remaining_secs,
                cooldown_total_secs,
                elapsed_secs: if cooling_down {
                    0
                } else {
                    elapsed_override.unwrap_or_else(|| acc.elapsed_secs())
                },
                target_secs,
                frames_recorded: acc.sample_count,
                phases_detected: phases,
            };
        }
        self.ctrl.broadcast().await;
    }

    async fn update_idle_state(&self) {
        self.ctrl.set_poll_interval_ms(POLL_INTERVAL_IDLE_MS);
        let auto_passive = self.auto_passive.load(Ordering::SeqCst);
        {
            let mut snap = self.ctrl.snapshot.write().await;
            snap.capture_run = CaptureRunState {
                active: false,
                mode: "idle".into(),
                auto_passive,
                ..Default::default()
            };
        }
        self.ctrl.broadcast().await;
    }

    async fn finalize_and_save(
        ctrl: &Arc<ChairController>,
        acc: LiveAccumulator,
    ) -> Result<(), String> {
        let mut rec = acc.into_record();
        let routine = capture_to_routine(&rec);
        if !routine.steps.is_empty() {
            rec.generated_routine_id = Some(routine.id.clone());
        }
        storage::save_capture(&rec)?;
        if !routine.steps.is_empty() {
            Self::upsert_generated_routine(ctrl, routine).await?;
        }
        let summaries = storage::load_capture_summaries();
        {
            let mut snap = ctrl.snapshot.write().await;
            snap.captures = summaries;
        }
        ctrl.broadcast().await;
        Ok(())
    }

    async fn upsert_generated_routine(
        ctrl: &Arc<ChairController>,
        routine: imperial_protocol::Routine,
    ) -> Result<(), String> {
        if is_builtin_routine_id(&routine.id) {
            return Err("Refusing to overwrite built-in routine ID".into());
        }
        let updated = {
            let mut snap = ctrl.snapshot.write().await;
            if let Some(pos) = snap.routines.iter().position(|r| r.id == routine.id) {
                snap.routines[pos] = routine;
            } else {
                snap.routines.push(routine);
            }
            snap.routines.clone()
        };
        storage::save_routines(&updated)?;
        Ok(())
    }
}

struct ProbeStep {
    label: String,
    start: Vec<ChairCommand>,
    hold_secs: u32,
    end: Vec<ChairCommand>,
}

/// Ordered telemetry-map probe: idle baseline, each airbag zone alone, all airbags, each lower
/// technique alone, then an upper-only reference. Every action step is followed by a short settle.
fn probe_plan() -> Vec<ProbeStep> {
    let mut plan = vec![ProbeStep {
        label: "Baseline (powered on, idle)".into(),
        start: vec![ChairCommand::Power { on: true }],
        hold_secs: 20,
        end: vec![],
    }];
    let settle = |label: &str| ProbeStep {
        label: format!("Settle after {label}"),
        start: vec![],
        hold_secs: 10,
        end: vec![],
    };
    let zones = [
        (AirbagZone::Shoulder, "Shoulder"),
        (AirbagZone::Arm, "Arm"),
        (AirbagZone::Back, "Back"),
        (AirbagZone::Hips, "Hips"),
        (AirbagZone::CalfLeg, "Calf/Leg"),
        (AirbagZone::Foot, "Foot"),
        (AirbagZone::All, "All zones"),
    ];
    for (zone, name) in zones {
        let label = format!("Airbag: {name}");
        plan.push(ProbeStep {
            label: label.clone(),
            start: vec![
                ChairCommand::AirbagToggle { zone, on: true },
                ChairCommand::AirbagStrength { zone, level: 3 },
            ],
            hold_secs: 45,
            end: vec![ChairCommand::AirbagToggle { zone, on: false }],
        });
        plan.push(settle(&label));
    }
    let lowers = [
        (LowerMechTechnique::Knead, "Knead"),
        (LowerMechTechnique::Tap, "Tap"),
        (LowerMechTechnique::Knock, "Knock"),
        (LowerMechTechnique::Sync, "Sync"),
    ];
    for (technique, name) in lowers {
        plan.push(ProbeStep {
            label: format!("Lower mech: {name}"),
            start: vec![ChairCommand::LowerTechnique { technique }],
            hold_secs: 40,
            end: vec![],
        });
    }
    plan.push(ProbeStep {
        label: "Pause (mechs stopped)".into(),
        start: vec![ChairCommand::Pause { paused: true }],
        hold_secs: 10,
        end: vec![ChairCommand::Pause { paused: false }],
    });
    plan.push(ProbeStep {
        label: "Upper mech: Knead (reference)".into(),
        start: vec![ChairCommand::UpperTechnique { technique: MassageTechnique::Knead }],
        hold_secs: 40,
        end: vec![],
    });
    plan
}

/// Lower mech alone (two speeds per technique), power cycle to stop it, then upper alone.
/// The first probe's "upper reference" still had the lower mech selected (byte 19 stayed 5).
fn lower_mech_probe_plan() -> Vec<ProbeStep> {
    use imperial_protocol::MechSelector;
    let mut plan = vec![ProbeStep {
        label: "Baseline (powered on, idle)".into(),
        start: vec![ChairCommand::Power { on: true }],
        hold_secs: 15,
        end: vec![],
    }];
    let lowers = [
        (LowerMechTechnique::Knead, "Knead"),
        (LowerMechTechnique::Tap, "Tap"),
        (LowerMechTechnique::Knock, "Knock"),
        (LowerMechTechnique::Sync, "Sync"),
    ];
    for (technique, name) in lowers {
        for level in [1u8, 5] {
            plan.push(ProbeStep {
                label: format!("Lower only: {name} speed {level}"),
                start: vec![
                    ChairCommand::LowerTechnique { technique },
                    ChairCommand::Speed { mech: MechSelector::Lower, level },
                ],
                hold_secs: 35,
                end: vec![],
            });
        }
    }
    plan.push(ProbeStep {
        label: "Power off (lower mech stops, chair resets)".into(),
        start: vec![ChairCommand::Power { on: false }],
        hold_secs: 45,
        end: vec![],
    });
    plan.push(ProbeStep {
        label: "Baseline 2 (powered on, idle)".into(),
        start: vec![ChairCommand::Power { on: true }],
        hold_secs: 15,
        end: vec![],
    });
    let uppers = [
        (MassageTechnique::Knead, "Knead"),
        (MassageTechnique::Tap, "Tap"),
        (MassageTechnique::Knock, "Knock"),
        (MassageTechnique::Shiatsu, "Shiatsu"),
    ];
    for (technique, name) in uppers {
        for level in [1u8, 5] {
            plan.push(ProbeStep {
                label: format!("Upper only: {name} speed {level}"),
                start: vec![
                    ChairCommand::UpperTechnique { technique },
                    ChairCommand::Speed { mech: MechSelector::Upper, level },
                ],
                hold_secs: 35,
                end: vec![],
            });
        }
    }
    plan
}
