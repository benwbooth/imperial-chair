//! imperial-probe: command-line tools that drive imperial-server for measurements on the
//! chair. They sign in and send actions like the web app does, so the server stays the one
//! place that talks to the chair.

mod rerun;

use clap::{Parser, Subcommand};
use imperial_client::{block_on, ClientError, ImperialClient};
use imperial_protocol::ClientAction;
use rerun::{Chair, Plan, Res, Stop, View};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Parser)]
#[command(name = "imperial-probe", about = "Measurements on the chair, driven through imperial-server")]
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
        loop {
            let err = match what(&self.client) {
                Ok(v) => return Ok(Ok(v)),
                Err(ClientError::Refused { message }) if refusal_is_an_answer => return Ok(Err(message)),
                Err(e) => e,
            };
            if t0.elapsed() > Duration::from_secs(600) {
                return Err(Stop::Abort { why: format!("server not answering for 600 s: {err}"), hands_off: false });
            }
            nap(if matches!(err, ClientError::SignInNeeded) { 0.5 } else { 5.0 })?;
            let _ = block_on(self.client.sign_in(self.user.clone(), self.password.clone()));
        }
    }
}

impl Chair for Server {
    fn view(&mut self) -> Res<View> {
        let snap = self.call(false, &|c| block_on(c.snapshot()))?;
        // `call` only hands back a refusal when asked to.
        snap.map(|s| View::from(&s)).map_err(|why| Stop::Abort { why, hands_off: false })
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

fn main() {
    let cli = Cli::parse();
    let (programs, minutes, check, captures) = match cli.command {
        Command::Rerun { programs, minutes, check, captures } => (programs, minutes, check, captures),
        Command::Judge { files, minutes } => {
            let mut all_ok = true;
            for path in &files {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                // The program is in the file name: auto-<program>-<started>.json.
                let Some(pid) = name.split('-').nth(1).and_then(|p| p.parse::<u8>().ok()) else {
                    eprintln!("{name}: not named auto-<program>-<started>.json");
                    all_ok = false;
                    continue;
                };
                let out = rerun::judge(&name, &rerun::measure(&rerun::load_frames(path), pid), minutes, None);
                println!("{} {}", if out.ok { "ok   " } else { "CHECK" }, out.note);
                all_ok &= out.ok;
            }
            std::process::exit(if all_ok { 0 } else { 1 });
        }
    };
    let plan = Plan {
        programs: if programs.is_empty() { rerun::PROGRAMS.to_vec() } else { programs },
        minutes,
        captures: captures.unwrap_or_else(|| home().join(".config/imperial-chair/captures")),
        keep: home().join(format!(".config/imperial-chair/probes/rerun-{}", local_time("%Y%m%d"))),
    };
    if let Err(why) = plan.check() {
        eprintln!("{why}");
        std::process::exit(2);
    }
    // SAFETY: the handler only stores to an atomic.
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
    }
    let state_dir = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/state")).join("imperial-probe");
    let mut chair = Server {
        client: ImperialClient::new(cli.url, state_dir.to_string_lossy().into_owned()),
        user: cli.user,
        password: cli.password,
        started: Instant::now(),
    };

    let view = match rerun::preflight(&mut chair, &plan, !check) {
        Ok(v) => v,
        Err(Stop::Abort { why, .. }) => {
            eprintln!("not starting: {why}");
            std::process::exit(1);
        }
        Err(Stop::Outside) => std::process::exit(1),
    };
    if check {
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
    if !summary.iter().all(|(_, out)| out.ok) {
        std::process::exit(1);
    }
}
