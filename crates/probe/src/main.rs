//! imperial-probe: command-line tools for measurements on the chair, and for reading what
//! was recorded. The ones that touch the chair sign in to imperial-server and send actions
//! like the web app does, so the server stays the one place that talks to the chair.

mod audit;
mod chair;
mod extras;
mod marks;
mod probes;
mod recordings;
mod rerun;
mod session;

use chair::{Chair, Res, Stop};
use clap::{Args, Parser, Subcommand};
use imperial_client::{block_on, ClientError, ImperialClient};
use imperial_protocol::{ActuatorAxis, AppSnapshot, ClientAction};
use rerun::Plan;
use session::{Ending, Files, Session, Start};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Parser)]
#[command(name = "imperial-probe", about = "Measurements on the chair, driven through imperial-server, and what the recordings show")]
struct Cli {
    /// The server to drive.
    #[arg(long, env = "IMPERIAL_URL", default_value = "http://localhost:8792", global = true)]
    url: String,
    /// Sign-in name (the app's own default on a local server).
    #[arg(long, env = "IMPERIAL_USER", default_value = "admin", global = true)]
    user: String,
    #[arg(long, env = "IMPERIAL_PASS", default_value = "admin", global = true, hide_default_value = true, hide_env_values = true)]
    password: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Record built-in programs at full rate, each from a cold start (chair EMPTY; about
    /// 34 minutes per program).
    Rerun {
        /// Programs to record, in this order. Default: all eleven (Demo is not recorded:
        /// it does not massage an empty chair).
        programs: Vec<u8>,
        /// Timer for each program: 30 for the real thing, 10 for a short trial.
        #[arg(long, default_value_t = 30)]
        minutes: u8,
        /// Look at the chair and the plan, send nothing.
        #[arg(long)]
        check: bool,
        /// Where the server saves its recordings.
        #[arg(long, env = "IMPERIAL_CAPTURES")]
        captures: Option<PathBuf>,
    },
    /// Say what saved recordings show of their program really running (touches nothing).
    Judge {
        /// Recording files (`auto-<program>-<started>.json`).
        files: Vec<PathBuf>,
        /// The timer the program ran on.
        #[arg(long, default_value_t = 30)]
        minutes: u8,
    },
    /// Account for every bit of the status frame across all recordings: which bits change,
    /// and which of those the byte map does not explain.
    AuditBits {
        /// Count the bits the audit itself attributed as unexplained again.
        #[arg(long)]
        all: bool,
        /// Every bit that differs between steps with a known lower-mech technique.
        #[arg(long)]
        lower: bool,
        /// Per-recording, per-step detail for these bytes.
        #[arg(long, num_args = 1..)]
        byte: Vec<usize>,
        #[command(flatten)]
        data: Recordings,
    },
    /// What the built-in recordings hold beyond the techniques: recline, kneading
    /// direction, where a program repeats, the timer.
    BuiltinExtras {
        /// Kneading direction and rate in manual sessions instead.
        #[arg(long)]
        manual: bool,
        #[command(flatten)]
        data: Recordings,
    },
    /// Summarize a full-rate recording against a probe's marks file.
    Marks {
        capture: PathBuf,
        marks: PathBuf,
        /// Print the frames of the steps whose label contains this, instead of the summary.
        #[arg(long)]
        dump: Option<String>,
        /// With --dump: print every Nth frame.
        #[arg(long, default_value_t = 3)]
        every: usize,
    },
    /// Chair probe (EMPTY): map the recline actuators at idle, then upper-only and
    /// lower-only manual sessions on Whole track and Point after the body scan.
    Track {
        /// Leave out the actuators at idle.
        #[arg(long)]
        skip_actuators: bool,
        /// After the scan, step the 4D level, width and speed settings instead.
        #[arg(long)]
        settings: bool,
        /// Use the session already running on the chair (past its scan); power nothing on.
        #[arg(long)]
        attach: bool,
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair probe (EMPTY): lower kneading rate per speed level, which way each technique
    /// turns the kneading motor, and the leg extension keys.
    Calibrate {
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair probe (EMPTY): does a built-in hand its lower technique over to manual mode?
    Handoff {
        /// The built-in to start (10, Rest & Restore: its lower mech kneads from the start).
        #[arg(default_value_t = 10)]
        program: u8,
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair probe (EMPTY): how each back mech can be steered with the position keys and
    /// the focus zones.
    Position {
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair probe (EMPTY, clear all round: it reclines fully): how the recline keys behave.
    ReclineKeys {
        /// Only at idle; leave out the manual session after the body scan.
        #[arg(long)]
        skip_session: bool,
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair probe (EMPTY, clear all round): does the legrest stay put while a backrest key
    /// is held?
    ReclineCoupling {
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair check (EMPTY): run a temporary routine whose stages each use one position
    /// steering mode.
    SteeringCheck {
        #[command(flatten)]
        out: ProbeFiles,
    },
    /// Chair check (EMPTY, clear all round): run a temporary routine whose stages each hold
    /// a different recline pose, and say how long each took to reach.
    ReclineCheck {
        #[command(flatten)]
        out: ProbeFiles,
    },
}

/// Which recordings an analysis reads.
#[derive(Args)]
struct Recordings {
    /// The server's data folder (with `captures/` and `probes/`).
    #[arg(long, env = "IMPERIAL_DATA")]
    root: Option<PathBuf>,
    /// Keep the frames the server stored twice after a reconnect (dropped by default).
    #[arg(long)]
    keep_copies: bool,
}

impl Recordings {
    fn load(&self) -> Vec<recordings::Row> {
        recordings::load_all(&self.root.clone().unwrap_or_else(recordings::default_root), self.keep_copies)
    }
}

/// Where a chair probe writes its marks and finds its recording.
#[derive(Args)]
struct ProbeFiles {
    /// The server's data folder (with `captures/` and `probes/`).
    #[arg(long, env = "IMPERIAL_DATA")]
    root: Option<PathBuf>,
}

impl ProbeFiles {
    fn files(&self) -> Files {
        Files::under(&self.root.clone().unwrap_or_else(recordings::default_root))
    }
}

/// Set by SIGTERM / SIGINT; every wait checks it.
static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

/// Sleep in short slices so a stop from outside is noticed within a moment.
fn nap(secs: f64) -> Res<()> {
    let until = Instant::now() + Duration::from_secs_f64(secs.max(0.0));
    loop {
        if STOP.load(Ordering::SeqCst) {
            return Err(Stop::Outside);
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(());
        }
        std::thread::sleep(left.min(Duration::from_millis(100)));
    }
}

/// The local time, formatted by `strftime`.
fn local_time(format: &str) -> String {
    let Ok(format) = std::ffi::CString::new(format) else { return String::new() };
    let mut buf = [0u8; 64];
    // SAFETY: `tm` is filled by localtime_r before it is read, and strftime writes at most
    // `buf.len()` bytes and returns how many it wrote.
    let n = unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), format.as_ptr(), &tm)
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

fn epoch_s() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The real chair, by way of imperial-server.
struct Server {
    client: Arc<ImperialClient>,
    user: String,
    password: String,
    started: Instant,
}

impl Server {
    /// Call the server, waiting out a restart (not reachable, signed out) for up to ten
    /// minutes. A refusal comes back as `Ok(Err(reason))` when `refusal_is_an_answer`.
    fn call<T>(&mut self, refusal_is_an_answer: bool, what: &dyn Fn(&ImperialClient) -> Result<T, ClientError>) -> Res<Result<T, String>> {
        let t0 = Instant::now();
        let mut said = false;
        loop {
            let err = match what(&self.client) {
                Ok(v) => return Ok(Ok(v)),
                Err(ClientError::Refused { message }) if refusal_is_an_answer => return Ok(Err(message)),
                Err(e) => e,
            };
            if t0.elapsed() > Duration::from_secs(600) {
                return Err(Stop::Abort { why: format!("server not answering for 600 s: {err}"), hands_off: false });
            }
            // A sign-in now and then is routine; anything else is worth a line, once.
            if !said && !matches!(err, ClientError::SignInNeeded) {
                self.log(&format!("   the server did not answer ({err}); trying again"));
                said = true;
            }
            nap(if matches!(err, ClientError::SignInNeeded) { 0.5 } else { 5.0 })?;
            let _ = block_on(self.client.sign_in(self.user.clone(), self.password.clone()));
        }
    }
}

impl Chair for Server {
    fn snapshot(&mut self) -> Res<AppSnapshot> {
        // `call` only hands back a refusal when asked to.
        self.call(false, &|c| block_on(c.snapshot()))?.map_err(|why| Stop::Abort { why, hands_off: false })
    }

    fn act(&mut self, action: ClientAction) -> Res<()> {
        if let Err(why) = self.call(true, &|c| block_on(c.send(action.clone())))? {
            self.log(&format!("   not accepted: {action:?} -> {why}"));
        }
        Ok(())
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    fn epoch_ms(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
    }

    fn sleep(&mut self, secs: f64) -> Res<()> {
        nap(secs)
    }

    fn log(&mut self, msg: &str) {
        println!("{} {msg}", local_time("%H:%M:%S"));
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

/// One chair probe: its name in the file names, how it starts and ends, and what it does.
struct Probe<'a> {
    name: &'static str,
    start: Start,
    ending: Ending,
    out: &'a ProbeFiles,
    body: Box<dyn FnOnce(&mut Session<Server>) -> Res<()> + 'a>,
}

impl<'a> Probe<'a> {
    fn new(name: &'static str, out: &'a ProbeFiles, body: impl FnOnce(&mut Session<Server>) -> Res<()> + 'a) -> Self {
        Probe { name, start: Start::Fresh, ending: Ending::default(), out, body: Box::new(body) }
    }
    fn stopping(mut self, axes: &[ActuatorAxis]) -> Self {
        self.ending.stop_axes = axes.to_vec();
        self
    }
    fn with_routine(mut self, id: &str) -> Self {
        self.ending.routine_id = Some(id.to_string());
        self
    }
}

fn main() {
    let cli = Cli::parse();
    let connect = |url: String, user: String, password: String| {
        // SAFETY: the handler only stores to an atomic.
        unsafe {
            libc::signal(libc::SIGTERM, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
            libc::signal(libc::SIGINT, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
        }
        let state_dir = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/state")).join("imperial-probe");
        Server { client: ImperialClient::new(url, state_dir.to_string_lossy().into_owned()), user, password, started: Instant::now() }
    };
    const RECLINE_AXES: [ActuatorAxis; 2] = [ActuatorAxis::Backrest, ActuatorAxis::Footrest];

    let probe = match &cli.command {
        Command::Rerun { programs, minutes, check, captures } => {
            let plan = Plan {
                programs: if programs.is_empty() { rerun::PROGRAMS.to_vec() } else { programs.clone() },
                minutes: *minutes,
                captures: captures.clone().unwrap_or_else(|| home().join(".config/imperial-chair/captures")),
                keep: home().join(format!(".config/imperial-chair/probes/rerun-{}", local_time("%Y%m%d"))),
            };
            if let Err(why) = plan.check() {
                eprintln!("{why}");
                std::process::exit(2);
            }
            let mut chair = connect(cli.url.clone(), cli.user.clone(), cli.password.clone());
            let view = match rerun::preflight(&mut chair, &plan, !check) {
                Ok(v) => v,
                Err(Stop::Abort { why, .. }) => {
                    eprintln!("not starting: {why}");
                    std::process::exit(1);
                }
                Err(Stop::Outside) => std::process::exit(1),
            };
            if *check {
                return;
            }
            if view.powered_on {
                eprintln!("the chair is on (someone may be using it); not starting");
                std::process::exit(1);
            }
            if view.recording || view.routine {
                eprintln!("a recording or routine is already running; not starting");
                std::process::exit(1);
            }
            let summary = rerun::run(&mut chair, &plan, &epoch_s);
            std::process::exit(if summary.iter().all(|(_, out)| out.ok) { 0 } else { 1 });
        }
        Command::Judge { files, minutes } => {
            let mut all_ok = true;
            for path in files {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                // The program is in the file name: auto-<program>-<started>.json.
                let Some(pid) = name.split('-').nth(1).and_then(|p| p.parse::<u8>().ok()) else {
                    eprintln!("{name}: not named auto-<program>-<started>.json");
                    all_ok = false;
                    continue;
                };
                let out = rerun::judge(&name, &rerun::measure(&rerun::load_frames(path), pid), *minutes, None);
                println!("{} {}", if out.ok { "ok   " } else { "CHECK" }, out.note);
                all_ok &= out.ok;
            }
            std::process::exit(if all_ok { 0 } else { 1 });
        }
        Command::AuditBits { all, lower, byte, data } => {
            let rows = data.load();
            let known = audit::known_masks(!all);
            print!(
                "{}",
                if !byte.is_empty() {
                    audit::detail(&rows, byte, &known)
                } else if *lower {
                    audit::lower(&rows, &known)
                } else {
                    audit::summary(&rows, &known)
                }
            );
            return;
        }
        Command::BuiltinExtras { manual, data } => {
            let rows = data.load();
            print!("{}", if *manual { extras::manual(&rows) } else { extras::builtins(&rows) });
            return;
        }
        Command::Marks { capture, marks, dump, every } => {
            match marks::load(capture, marks) {
                Ok((frames, ms)) => print!(
                    "{}",
                    match dump {
                        Some(want) => marks::dump(&frames, &ms, want, *every),
                        None => marks::summary(&frames, &ms),
                    }
                ),
                Err(why) => {
                    eprintln!("{why}");
                    std::process::exit(1);
                }
            }
            return;
        }
        Command::Track { skip_actuators, settings, attach, out } => {
            let opt = probes::track::Options { skip_actuators: *skip_actuators, settings: *settings, attach: *attach };
            let mut p = Probe::new(if *settings { "settings-probe" } else { "track-probe" }, out, move |s| probes::track::run(s, opt));
            if *attach {
                p.start = Start::Attach;
            }
            p
        }
        Command::Calibrate { out } => Probe::new("calibration-probe", out, |s| probes::calibration::run(s)).stopping(&[ActuatorAxis::LegExtension]),
        Command::Handoff { program, out } => {
            let program = *program;
            Probe::new("handoff-probe", out, move |s| probes::handoff::run(s, program))
        }
        Command::Position { out } => Probe::new("position-probe", out, |s| probes::position::run(s)),
        Command::ReclineKeys { skip_session, out } => {
            let skip = *skip_session;
            Probe::new("recline-probe", out, move |s| probes::recline::keys(s, skip)).stopping(&RECLINE_AXES)
        }
        Command::ReclineCoupling { out } => Probe::new("recline-probe2", out, |s| probes::recline::coupling(s)).stopping(&RECLINE_AXES),
        Command::SteeringCheck { out } => Probe::new("steering-check", out, |s| probes::checks::steering(s)).with_routine(probes::checks::STEERING_ROUTINE),
        Command::ReclineCheck { out } => Probe::new("recline-check", out, |s| probes::checks::recline(s).map(|_| ()))
            .with_routine(probes::checks::RECLINE_ROUTINE)
            .stopping(&RECLINE_AXES),
    };

    let mut chair = connect(cli.url.clone(), cli.user.clone(), cli.password.clone());
    let files = probe.out.files();
    match session::run_probe(&mut chair, probe.name, Some(&files), probe.start, probe.ending, probe.body) {
        Ok(()) => {}
        Err(Stop::Abort { why, .. }) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
        Err(Stop::Outside) => std::process::exit(1),
    }
}
