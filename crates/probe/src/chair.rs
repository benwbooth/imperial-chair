//! What every probe needs from the outside world, and the few steps they all share.
//!
//! Everything a probe does to the chair goes through [`Chair`]. The real one talks to
//! imperial-server (see `main.rs`); the tests drive the same code with a simulated chair and
//! clock.

use imperial_protocol::{AppSnapshot, BleConnectionState, ChairCommand, ChairStatus, ClientAction};

/// With nobody in the chair the body scan times out after about 110 s.
const SCAN_LIMIT_S: f64 = 330.0;

/// Why a run stops before its plan is done.
#[derive(Debug, Clone, PartialEq)]
pub enum Stop {
    /// Stop the whole run. `hands_off`: send the chair nothing more, not even power off
    /// (a pinch sensor triggered, or someone else is using the chair).
    Abort { why: String, hands_off: bool },
    /// Stopped from outside (SIGTERM or Ctrl-C): switch the chair off and leave.
    Outside,
}

pub type Res<T> = Result<T, Stop>;

pub fn abort<T>(why: impl Into<String>) -> Res<T> {
    Err(Stop::Abort { why: why.into(), hands_off: false })
}

pub fn hands_off<T>(why: impl Into<String>) -> Res<T> {
    Err(Stop::Abort { why: why.into(), hands_off: true })
}

/// What an unattended run reads from one snapshot of the server.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    /// The server has its Bluetooth link to the chair.
    pub connected: bool,
    /// Status frames received over this link so far.
    pub rx_frames: u64,
    pub powered_on: bool,
    /// 0 standby, 1 resetting (returning upright), 2 on, 3 running.
    pub running_state: u8,
    pub program: u8,
    pub paused: bool,
    pub scanning: u8,
    pub adjust_countdown: u8,
    pub remain_s: u16,
    pub elapsed_s: u16,
    pub pinch: bool,
    /// A recording is running on the server.
    pub recording: bool,
    /// A custom routine is running on the server.
    pub routine: bool,
    pub upper_track: u8,
    pub lower_track: u8,
    pub backrest: u8,
    pub legrest: u8,
}

impl From<&AppSnapshot> for View {
    fn from(s: &AppSnapshot) -> Self {
        let st = &s.status;
        View {
            connected: s.connection == BleConnectionState::Connected,
            rx_frames: s.link_quality.rx_frames,
            powered_on: st.powered_on,
            running_state: st.running_state,
            program: st.auto_program_id,
            paused: st.paused,
            scanning: st.shoulder_scanning,
            adjust_countdown: st.shoulder_adjust_countdown,
            remain_s: st.remain_seconds,
            elapsed_s: st.elapsed_seconds,
            pinch: st.pinch.any_triggered(),
            recording: s.capture_run.active,
            routine: s.routine_run.active,
            upper_track: st.mechs.upper_track,
            lower_track: st.mechs.lower_track,
            backrest: st.mechs.backrest,
            legrest: st.mechs.legrest,
        }
    }
}

/// What a probe needs from the outside world.
pub trait Chair {
    /// The server's current state. Waits out a server restart; `Err` once it gives up.
    fn snapshot(&mut self) -> Res<AppSnapshot>;
    /// Do something on the server or chair. A refusal is logged, not an error: every step
    /// that matters is checked against the next snapshot.
    fn act(&mut self, action: ClientAction) -> Res<()>;
    /// Seconds on a clock that only moves forward.
    fn now(&self) -> f64;
    /// The wall clock, in milliseconds since 1970 (marks and recording names carry it).
    fn epoch_ms(&self) -> u64;
    fn sleep(&mut self, secs: f64) -> Res<()>;
    fn log(&mut self, msg: &str);

    fn view(&mut self) -> Res<View> {
        self.snapshot().map(|s| View::from(&s))
    }
    fn status(&mut self) -> Res<ChairStatus> {
        self.snapshot().map(|s| s.status)
    }
}

/// Press a key on the chair and give it the usual 0.45 s before the next one.
pub fn send(c: &mut impl Chair, command: ChairCommand) -> Res<()> {
    c.act(ClientAction::SendCommand { command })?;
    c.sleep(0.45)
}

pub fn check_pinch(v: &View) -> Res<()> {
    if v.pinch {
        return hands_off("a pinch sensor triggered");
    }
    Ok(())
}

/// The server connected to the chair, with frames arriving.
pub fn wait_connected(c: &mut impl Chair, wait_s: f64) -> Res<View> {
    let t0 = c.now();
    loop {
        let v = c.view()?;
        if v.connected && v.rx_frames > 3 {
            return Ok(v);
        }
        if c.now() - t0 >= wait_s {
            return abort("the server did not get its Bluetooth link to the chair back");
        }
        c.sleep(3.0)?;
    }
}

/// The chair connected and fully off. After a power-off it reports state 1 while it returns
/// upright, which is waited for; state 2 or 3 means someone switched it on.
pub fn wait_off(c: &mut impl Chair, wait_s: f64) -> Res<View> {
    let t0 = c.now();
    loop {
        let v = wait_connected(c, 600.0)?;
        if !v.powered_on {
            return Ok(v);
        }
        check_pinch(&v)?;
        if v.running_state >= 2 {
            return hands_off("the chair is on although this run left it off: someone may be using it");
        }
        if c.now() - t0 > wait_s {
            return abort(format!("the chair did not finish switching off within {wait_s:.0} s"));
        }
        c.sleep(3.0)?;
    }
}

/// Body scan: nobody is in the chair, so it times out after about 110 s. The adjust prompt
/// that follows is skipped. True once the program itself is running.
pub fn wait_scan(c: &mut impl Chair, pid: u8) -> Res<bool> {
    let t0 = c.now();
    let mut last_skip = f64::NEG_INFINITY;
    while c.now() - t0 < SCAN_LIMIT_S {
        let v = c.view()?;
        check_pinch(&v)?;
        let wall = c.now() - t0;
        // The countdown byte reads 10 from power-on and through the scan, so this presses
        // the skip key every 8 s all along; the chair ignores it until the prompt is up.
        if v.adjust_countdown > 0 && wall >= 6.0 && c.now() - last_skip >= 8.0 {
            send(c, ChairCommand::SkipShoulderAdjust)?;
            last_skip = c.now();
        }
        if wall >= 6.0 && v.running_state >= 2 && !v.paused && v.scanning == 0 && v.adjust_countdown == 0 && v.program == pid {
            return Ok(true);
        }
        if wall >= 20.0 && !v.powered_on {
            return Ok(false);
        }
        c.sleep(1.0)?;
    }
    Ok(false)
}

/// A snapshot that reads back as `v`, for simulated chairs.
#[cfg(test)]
pub fn snapshot_of(v: &View) -> AppSnapshot {
    let mut s = AppSnapshot::default();
    s.connection = if v.connected { BleConnectionState::Connected } else { BleConnectionState::Disconnected };
    s.link_quality.rx_frames = v.rx_frames;
    s.status.powered_on = v.powered_on;
    s.status.running_state = v.running_state;
    s.status.auto_program_id = v.program;
    s.status.paused = v.paused;
    s.status.shoulder_scanning = v.scanning;
    s.status.shoulder_adjust_countdown = v.adjust_countdown;
    s.status.remain_seconds = v.remain_s;
    s.status.elapsed_seconds = v.elapsed_s;
    s.status.pinch.back = v.pinch;
    s.capture_run.active = v.recording;
    s.routine_run.active = v.routine;
    s.status.mechs.upper_track = v.upper_track;
    s.status.mechs.lower_track = v.lower_track;
    s.status.mechs.backrest = v.backrest;
    s.status.mechs.legrest = v.legrest;
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_survives_the_round_trip_through_a_snapshot() {
        let v = View {
            connected: true,
            rx_frames: 9,
            powered_on: true,
            running_state: 3,
            program: 7,
            paused: true,
            scanning: 2,
            adjust_countdown: 4,
            remain_s: 1234,
            elapsed_s: 56,
            pinch: true,
            recording: true,
            routine: true,
            upper_track: 150,
            lower_track: 40,
            backrest: 70,
            legrest: 200,
        };
        assert_eq!(View::from(&snapshot_of(&v)), v);
        assert_eq!(View::from(&snapshot_of(&View::default())), View::default());
    }
}
