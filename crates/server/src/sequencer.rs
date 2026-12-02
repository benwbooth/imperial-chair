use crate::ble::{ChairController, POLL_BOOST_ROUTINE};
use imperial_protocol::{
    command_already_active, decode_lower_mode, decode_upper_mode, mech_stop, ActuatorAxis, ActuatorDirection, ChairCommand,
    ReclineSteering, Routine, RoutineRunState, StageSteering, StepMode,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{info, warn};

pub struct RoutineSequencer {
    ctrl: Arc<ChairController>,
    task: Mutex<Option<JoinHandle<()>>>,
    skip_flag: Arc<std::sync::atomic::AtomicBool>,
    pause_flag: Arc<std::sync::atomic::AtomicBool>,
    /// A mech-position key is latched right now. The key keeps the mech moving until a stop
    /// key arrives, so anything that ends the routine early must release it.
    key_held: Arc<AtomicBool>,
    /// A recline key (backrest or legrest) is held by the running routine.
    recline_held: Arc<AtomicBool>,
}

/// Pause between steering commands sent in the same frame.
const STEERING_COMMAND_GAP: Duration = Duration::from_millis(120);

impl RoutineSequencer {
    pub fn new(ctrl: Arc<ChairController>) -> Arc<Self> {
        Arc::new(Self {
            ctrl,
            task: Mutex::new(None),
            skip_flag: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            pause_flag: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            key_held: Arc::new(AtomicBool::new(false)),
            recline_held: Arc::new(AtomicBool::new(false)),
        })
    }

    pub async fn start(self: &Arc<Self>, routine: Routine) -> Result<(), String> {
        if self.ctrl.snapshot.read().await.read_only {
            return Err("Unlock Control Mode before running a custom routine.".into());
        }
        if routine.steps.is_empty() {
            return Err("Routine has no stages.".into());
        }
        self.stop().await;

        self.skip_flag.store(false, std::sync::atomic::Ordering::SeqCst);
        self.pause_flag.store(false, std::sync::atomic::Ordering::SeqCst);

        let ctrl = Arc::clone(&self.ctrl);
        let skip = Arc::clone(&self.skip_flag);
        let pause = Arc::clone(&self.pause_flag);
        let key_held = Arc::clone(&self.key_held);
        let recline_held = Arc::clone(&self.recline_held);

        let handle = tokio::spawn(async move {
            info!("Starting custom routine '{}' ({} stages)", routine.name, routine.steps.len());
            let started = Instant::now();
            // Steering reacts to every status frame, so poll fast while any stage needs it.
            if routine.steps.iter().any(|s| StageSteering::for_step(s).is_some() || s.recline.is_some()) {
                ctrl.set_poll_boost(POLL_BOOST_ROUTINE, true);
            }
            // The recline is steered across stages: a stage with the pose of the one before
            // costs nothing, and a move still under way carries on.
            let mut recline = ReclineSteering::new();

            // Power on the chair if currently in standby.
            if !ctrl.snapshot.read().await.status.powered_on {
                if let Err(e) = ctrl.send_command(ChairCommand::Power { on: true }).await {
                    warn!("Routine power-on failed: {e}");
                    Self::clear_state(&ctrl).await;
                    return;
                }
                tokio::time::sleep(Duration::from_millis(2200)).await;
            }

            // Align the chair's hardware session timer ceiling so 25-30m routines aren't cut short.
            let total_mins = (routine.total_secs() + 59) / 60;
            let hw_timer = match total_mins {
                0..=10 => 10,
                11..=15 => 15,
                16..=20 => 20,
                21..=25 => 25,
                _ => 30,
            };
            let _ = ctrl
                .send_command(ChairCommand::SessionTimer { minutes: hw_timer })
                .await;
            tokio::time::sleep(Duration::from_millis(350)).await;

            let total_steps = routine.steps.len();
            for (idx, step) in routine.steps.iter().enumerate() {
                skip.store(false, std::sync::atomic::Ordering::SeqCst);

                // Send this stage's verified runtime commands spaced safely (350ms).
                for cmd in step.to_commands() {
                    // Technique keys toggle: re-sending the running one would switch it off.
                    if command_already_active(&ctrl.snapshot.read().await.status, &cmd) {
                        info!("Stage {}: {:?} already running — not re-sending", idx + 1, cmd);
                        continue;
                    }
                    if let Err(e) = ctrl.send_command(cmd).await {
                        warn!("Routine step command failed: {e}");
                        Self::clear_state(&ctrl).await;
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(350)).await;
                }

                // A stage without a lower technique means the lower mech rests. Its key toggles,
                // so sending the technique it is running switches it off.
                if matches!(&step.mode, StepMode::Manual { lower_technique: None, .. }) {
                    let running = decode_lower_mode(ctrl.snapshot.read().await.status.lower_manual_mode);
                    if let Some(technique) = running {
                        info!("Stage {}: lower mech off (was {:?})", idx + 1, technique);
                        let _ = ctrl.send_command(ChairCommand::LowerTechnique { technique }).await;
                        tokio::time::sleep(Duration::from_millis(350)).await;
                    }
                }

                // The same for an upper mech that is to rest.
                if step.upper_off && matches!(&step.mode, StepMode::Manual { .. }) {
                    let running = decode_upper_mode(ctrl.snapshot.read().await.status.upper_manual_mode);
                    if let Some(technique) = running {
                        info!("Stage {}: upper mech off (was {:?})", idx + 1, technique);
                        let _ = ctrl.send_command(ChairCommand::UpperTechnique { technique }).await;
                        tokio::time::sleep(Duration::from_millis(350)).await;
                    }
                }

                // Recline pose: bring the backrest and legrest to where this stage rests.
                let now_ms = started.elapsed().as_millis() as u64;
                if recline.target() != step.recline {
                    if let Some(pose) = step.recline {
                        info!("Stage {}: recline to backrest {} / legrest {}", idx + 1, pose.backrest, pose.legrest);
                    }
                }
                for cmd in recline.set_target(now_ms, step.recline) {
                    let _ = ctrl.send_command(cmd).await;
                }
                recline_held.store(recline.is_moving(), Ordering::SeqCst);

                // Position targets: steer each mech to where this stage should work.
                let mut steering = StageSteering::for_step(step);
                if let Some(s) = &steering {
                    info!(
                        "Stage {}: steering upper {:?}, lower {:?}",
                        idx + 1,
                        s.upper_plan(),
                        s.lower_plan()
                    );
                }
                let mut frames = ctrl.telemetry_tx.subscribe();

                let mut remaining = step.duration_secs;
                let mut ticker = tokio::time::interval(Duration::from_secs(1));
                while remaining > 0 {
                    // Safety watchdog: halt routine if any pinch sensor triggers!
                    {
                        let snap = ctrl.snapshot.read().await;
                        if snap.status.pinch.any_triggered() {
                            warn!("Pinch safety sensor triggered — pausing routine!");
                            pause.store(true, std::sync::atomic::Ordering::SeqCst);
                        }
                    }

                    let future_secs: u32 = routine.steps[idx + 1..]
                        .iter()
                        .map(|s| s.duration_secs)
                        .sum();
                    let is_paused = pause.load(std::sync::atomic::Ordering::SeqCst);

                    {
                        let mut snap = ctrl.snapshot.write().await;
                        snap.routine_run = RoutineRunState {
                            active: true,
                            paused: is_paused,
                            routine_id: Some(routine.id.clone()),
                            routine_name: Some(routine.name.clone()),
                            step_index: idx as u32,
                            total_steps: total_steps as u32,
                            step_title: step.title.clone(),
                            step_remaining_secs: remaining,
                            total_remaining_secs: remaining + future_secs,
                        };
                    }
                    ctrl.broadcast().await;

                    // Wait out this second, steering on every status frame that arrives.
                    loop {
                        if steering.is_none() && !recline.is_active() {
                            ticker.tick().await;
                            break;
                        }
                        tokio::select! {
                            _ = ticker.tick() => break,
                            frame = frames.recv() => match frame {
                                Ok((status, _)) => {
                                    let t_ms = started.elapsed().as_millis() as u64;
                                    let paused = pause.load(Ordering::SeqCst);
                                    let mut cmds = Vec::new();
                                    if let Some(steer) = steering.as_mut() {
                                        cmds.extend(steer.on_status(t_ms, &status, paused));
                                    }
                                    let recline_cmds = recline.on_status(t_ms, &status, paused);
                                    for cmd in &recline_cmds {
                                        info!(
                                            "Recline: {:?} at backrest {} / legrest {}",
                                            cmd, status.mechs.backrest, status.mechs.legrest
                                        );
                                    }
                                    cmds.extend(recline_cmds);
                                    let several = cmds.len() > 1;
                                    for cmd in cmds {
                                        if let Err(e) = ctrl.send_command(cmd).await {
                                            warn!("Steering command failed: {e}");
                                        }
                                        if several {
                                            tokio::time::sleep(STEERING_COMMAND_GAP).await;
                                        }
                                    }
                                    if let Some(steer) = steering.as_ref() {
                                        key_held.store(steer.is_moving(), Ordering::SeqCst);
                                    }
                                    recline_held.store(recline.is_moving(), Ordering::SeqCst);
                                }
                                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                                    steering = None;
                                    recline.set_target(started.elapsed().as_millis() as u64, None);
                                }
                            },
                        }
                    }
                    if skip.swap(false, std::sync::atomic::Ordering::SeqCst) {
                        break;
                    }
                    if !pause.load(std::sync::atomic::Ordering::SeqCst) {
                        remaining = remaining.saturating_sub(1);
                    }
                }

                // Never leave a position key latched across a stage change.
                if let Some(steer) = steering.as_mut() {
                    for cmd in steer.halt() {
                        let _ = ctrl.send_command(cmd).await;
                    }
                    key_held.store(false, Ordering::SeqCst);
                }
            }

            // Never leave a recline key held when the routine ends.
            for cmd in recline.halt(started.elapsed().as_millis() as u64) {
                let _ = ctrl.send_command(cmd).await;
            }
            recline_held.store(false, Ordering::SeqCst);

            if routine.power_off_at_end {
                let _ = ctrl.send_command(ChairCommand::Power { on: false }).await;
            }
            info!("Completed custom routine '{}'", routine.name);
            Self::clear_state(&ctrl).await;
        });

        *self.task.lock().await = Some(handle);
        Ok(())
    }

    pub async fn pause(&self) {
        self.pause_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = self.ctrl.send_command(ChairCommand::Pause { paused: true }).await;
        let mut snap = self.ctrl.snapshot.write().await;
        snap.routine_run.paused = true;
        drop(snap);
        self.ctrl.broadcast().await;
    }

    pub async fn resume(&self) {
        self.pause_flag.store(false, std::sync::atomic::Ordering::SeqCst);
        let _ = self.ctrl.send_command(ChairCommand::Pause { paused: false }).await;
        let mut snap = self.ctrl.snapshot.write().await;
        snap.routine_run.paused = false;
        drop(snap);
        self.ctrl.broadcast().await;
    }

    pub fn skip_step(&self) {
        self.skip_flag.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub async fn stop(&self) {
        if let Some(handle) = self.task.lock().await.take() {
            handle.abort();
        }
        // The aborted task cannot release a latched position key itself.
        if self.key_held.swap(false, Ordering::SeqCst) {
            let _ = self.ctrl.send_command(mech_stop()).await;
        }
        if self.recline_held.swap(false, Ordering::SeqCst) {
            for axis in [ActuatorAxis::Backrest, ActuatorAxis::Footrest] {
                let _ = self
                    .ctrl
                    .send_command(ChairCommand::Actuator { axis, direction: ActuatorDirection::Stop })
                    .await;
            }
        }
        Self::clear_state(&self.ctrl).await;
    }

    async fn clear_state(ctrl: &ChairController) {
        ctrl.set_poll_boost(POLL_BOOST_ROUTINE, false);
        {
            let mut snap = ctrl.snapshot.write().await;
            snap.routine_run = RoutineRunState::default();
        }
        ctrl.broadcast().await;
    }
}
