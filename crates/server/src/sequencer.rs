use crate::ble::ChairController;
use imperial_protocol::{command_already_active, ChairCommand, Routine, RoutineRunState};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{info, warn};

pub struct RoutineSequencer {
    ctrl: Arc<ChairController>,
    task: Mutex<Option<JoinHandle<()>>>,
    skip_flag: Arc<std::sync::atomic::AtomicBool>,
    pause_flag: Arc<std::sync::atomic::AtomicBool>,
}

impl RoutineSequencer {
    pub fn new(ctrl: Arc<ChairController>) -> Arc<Self> {
        Arc::new(Self {
            ctrl,
            task: Mutex::new(None),
            skip_flag: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            pause_flag: Arc::new(std::sync::atomic::AtomicBool::new(false)),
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

        let handle = tokio::spawn(async move {
            info!("Starting custom routine '{}' ({} stages)", routine.name, routine.steps.len());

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
                            step_index: idx,
                            total_steps,
                            step_title: step.title.clone(),
                            step_remaining_secs: remaining,
                            total_remaining_secs: remaining + future_secs,
                        };
                    }
                    ctrl.broadcast().await;

                    ticker.tick().await;
                    if skip.swap(false, std::sync::atomic::Ordering::SeqCst) {
                        break;
                    }
                    if !pause.load(std::sync::atomic::Ordering::SeqCst) {
                        remaining = remaining.saturating_sub(1);
                    }
                }
            }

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
        Self::clear_state(&self.ctrl).await;
    }

    async fn clear_state(ctrl: &ChairController) {
        {
            let mut snap = ctrl.snapshot.write().await;
            snap.routine_run = RoutineRunState::default();
        }
        ctrl.broadcast().await;
    }
}
