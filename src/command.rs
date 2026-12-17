//! `ctx.run_command`: direct exec, minimal environment, capped capture, timeouts, and
//! killing every process a run started (sections 4.1, G6, G7, G9, G21).

use std::collections::VecDeque;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use wait_timeout::ChildExt;

/// Each stream and `print()` output keep their last 1 MiB.
pub const OUTPUT_CAP: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub exit_code: i64,
    pub standard_output: String,
    pub standard_error: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandErrorKind {
    NotFound,
    CouldNotStart,
    TimedOut,
}

impl CommandErrorKind {
    pub fn name(self) -> &'static str {
        match self {
            CommandErrorKind::NotFound => "NotFound",
            CommandErrorKind::CouldNotStart => "CouldNotStart",
            CommandErrorKind::TimedOut => "TimedOut",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandError {
    pub kind: CommandErrorKind,
    pub message: String,
}

/// Keeps the last `OUTPUT_CAP` bytes written to it.
#[derive(Debug, Default)]
pub struct CappedBuffer {
    bytes: VecDeque<u8>,
    dropped: u64,
}

impl CappedBuffer {
    pub fn push(&mut self, data: &[u8]) {
        self.bytes.extend(data);
        if self.bytes.len() > OUTPUT_CAP {
            let excess = self.bytes.len() - OUTPUT_CAP;
            self.bytes.drain(..excess);
            self.dropped += excess as u64;
        }
    }

    pub fn into_string(self) -> String {
        let (a, b) = self.bytes.as_slices();
        let mut all = Vec::with_capacity(a.len() + b.len());
        all.extend_from_slice(a);
        all.extend_from_slice(b);
        let text = String::from_utf8_lossy(&all).into_owned();
        if self.dropped > 0 {
            format!("[oughta: {} earlier bytes dropped]\n{text}", self.dropped)
        } else {
            text
        }
    }
}

/// Every process group (Unix) or Job Object (Windows) started during a run, killed at the
/// end of the run or on interrupt (G7, G8).
#[derive(Default)]
pub struct ProcessTracker {
    #[cfg(unix)]
    groups: Mutex<Vec<i32>>,
    #[cfg(windows)]
    jobs: Mutex<Vec<windows_job::Job>>,
    #[cfg(not(any(unix, windows)))]
    _none: Mutex<()>,
}

impl ProcessTracker {
    /// Kills everything started so far.
    pub fn kill_all(&self) {
        #[cfg(unix)]
        {
            let groups = std::mem::take(&mut *self.groups.lock().unwrap());
            for g in groups {
                kill_group(g);
            }
            #[cfg(target_os = "linux")]
            linux::kill_orphans();
        }
        #[cfg(windows)]
        {
            // Closing a job with KILL_ON_JOB_CLOSE kills its whole tree.
            let jobs = std::mem::take(&mut *self.jobs.lock().unwrap());
            for job in jobs {
                job.terminate();
            }
        }
    }
}

/// Call once at startup: on Linux, adopt orphaned descendants so they can be killed (G7).
pub fn become_subreaper() {
    #[cfg(target_os = "linux")]
    linux::become_subreaper();
}

#[cfg(unix)]
fn kill_group(pgid: i32) {
    use nix::sys::signal::{Signal, killpg};
    use nix::unistd::Pid;
    let _ = killpg(Pid::from_raw(pgid), Signal::SIGKILL);
}

#[cfg(target_os = "linux")]
mod linux {
    pub fn become_subreaper() {
        // PR_SET_CHILD_SUBREAPER = 36
        unsafe extern "C" {
            fn prctl(option: i32, arg2: u64, arg3: u64, arg4: u64, arg5: u64) -> i32;
        }
        unsafe {
            prctl(36, 1, 0, 0, 0);
        }
    }

    /// Kills and reaps every remaining child of this process (orphans adopted as subreaper).
    pub fn kill_orphans() {
        use nix::sys::signal::{Signal, kill};
        use nix::sys::wait::{WaitPidFlag, waitpid};
        use nix::unistd::Pid;
        let me = std::process::id() as i32;
        for _ in 0..50 {
            let mut found = false;
            if let Ok(entries) = std::fs::read_dir("/proc") {
                for e in entries.flatten() {
                    let Ok(pid) = e.file_name().to_string_lossy().parse::<i32>() else {
                        continue;
                    };
                    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
                        continue;
                    };
                    let after = stat.rsplit_once(')').map(|(_, r)| r).unwrap_or("");
                    let ppid: i32 = after
                        .split_whitespace()
                        .nth(1)
                        .and_then(|p| p.parse().ok())
                        .unwrap_or(0);
                    if ppid == me && !is_own_thread(pid) {
                        found = true;
                        let _ = kill(Pid::from_raw(pid), Signal::SIGKILL);
                    }
                }
            }
            while let Ok(status) = waitpid(None, Some(WaitPidFlag::WNOHANG)) {
                if status == nix::sys::wait::WaitStatus::StillAlive {
                    break;
                }
            }
            if !found {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    fn is_own_thread(pid: i32) -> bool {
        std::path::Path::new(&format!("/proc/self/task/{pid}")).exists()
    }
}

#[cfg(windows)]
mod windows_job {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };

    pub struct Job(HANDLE);

    // The handle is only used to terminate or close the job.
    unsafe impl Send for Job {}

    impl Job {
        /// A job that kills its processes when closed, with `process` in it.
        pub fn for_process(process: HANDLE) -> Option<Job> {
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return None;
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                AssignProcessToJobObject(job, process);
                Some(Job(job))
            }
        }

        pub fn terminate(&self) {
            unsafe {
                TerminateJobObject(self.0, 1);
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

/// What a command runs with.
pub struct CommandSpec<'a> {
    pub arguments: &'a [String],
    pub cwd: &'a Path,
    /// The minimal environment plus the variables the calling function declared.
    pub env: &'a [(String, String)],
    pub timeout: Duration,
}

/// The minimal environment (`oughta help contract`) from this process's environment.
pub fn minimal_environment(project_root: &Path) -> Vec<(String, String)> {
    let mut env = Vec::new();
    for (key, value) in std::env::vars_os() {
        let (Some(k), Some(v)) = (key.to_str(), value.to_str()) else {
            continue;
        };
        let upper = k.to_ascii_uppercase();
        let keep = matches!(upper.as_str(), "PATH" | "HOME" | "LANG" | "TMPDIR")
            || upper.starts_with("LC_")
            || (cfg!(windows)
                && matches!(
                    upper.as_str(),
                    "SYSTEMROOT" | "PATHEXT" | "TEMP" | "TMP" | "USERPROFILE" | "COMSPEC"
                ));
        if keep && upper != crate::project::IS_RUNNING_VAR {
            env.push((k.to_string(), v.to_string()));
        }
    }
    env.push((
        crate::project::IS_RUNNING_VAR.to_string(),
        project_root.to_string_lossy().into_owned(),
    ));
    env
}

/// Finds a program the way a shell would: a path as given, else through `PATH` (and
/// `PATHEXT` on Windows).
fn resolve(program: &str, env: &[(String, String)], cwd: &Path) -> Option<PathBuf> {
    if program.contains('/') || (cfg!(windows) && program.contains('\\')) {
        let p = cwd.join(program);
        return p.is_file().then_some(p);
    }
    let get = |name: &str| {
        env.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    };
    let path = get("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        let mut e = vec![String::new()];
        e.extend(
            get("PATHEXT")
                .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into())
                .split(';')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
        );
        e
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let candidate = dir.join(format!("{program}{ext}"));
            if candidate.is_file()
                && (cfg!(windows) && !ext.is_empty() || is_executable(&candidate))
            {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(unix)]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata()
        .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
}

/// Runs one command to completion or timeout. Every process it starts is tracked.
pub fn run(spec: &CommandSpec, tracker: &ProcessTracker) -> Result<CommandOutput, CommandError> {
    let Some(program) = spec.arguments.first() else {
        return Err(CommandError {
            kind: CommandErrorKind::CouldNotStart,
            message: "run_command needs at least one argument: the command".into(),
        });
    };
    let Some(path) = resolve(program, spec.env, spec.cwd) else {
        return Err(CommandError {
            kind: CommandErrorKind::NotFound,
            message: format!("command `{program}` not found on PATH"),
        });
    };
    let mut command = Command::new(&path);
    command
        .args(&spec.arguments[1..])
        .current_dir(spec.cwd)
        .env_clear()
        .envs(spec.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().map_err(|e| CommandError {
        kind: CommandErrorKind::CouldNotStart,
        message: format!("couldn't start `{program}`: {e}"),
    })?;
    #[cfg(unix)]
    tracker.groups.lock().unwrap().push(child.id() as i32);
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        if let Some(job) = windows_job::Job::for_process(child.as_raw_handle() as _) {
            tracker.jobs.lock().unwrap().push(job);
        }
    }
    let readers = [
        child.stdout.take().map(|s| spawn_reader(Box::new(s))),
        child.stderr.take().map(|s| spawn_reader(Box::new(s))),
    ];
    let start = Instant::now();
    let status = child.wait_timeout(spec.timeout).ok().flatten();
    let Some(status) = status else {
        let _ = child.kill();
        #[cfg(unix)]
        kill_group(child.id() as i32);
        let _ = child.wait();
        return Err(CommandError {
            kind: CommandErrorKind::TimedOut,
            message: format!(
                "`{program}` didn't finish within {} ms",
                spec.timeout.as_millis()
            ),
        });
    };
    // A background process may keep a pipe open: wait briefly, then take what was read.
    let _ = start;
    let [out, err] = readers.map(|r| r.map(|r| r.finish()).unwrap_or_default());
    Ok(CommandOutput {
        exit_code: status.code().map(i64::from).unwrap_or(-1),
        standard_output: out,
        standard_error: err,
    })
}

struct Reader {
    buffer: std::sync::Arc<Mutex<CappedBuffer>>,
    done: std::sync::mpsc::Receiver<()>,
}

impl Reader {
    fn finish(self) -> String {
        let _ = self.done.recv_timeout(Duration::from_millis(200));
        std::mem::take(&mut *self.buffer.lock().unwrap()).into_string()
    }
}

fn spawn_reader(mut source: Box<dyn Read + Send>) -> Reader {
    let (tx, done) = std::sync::mpsc::channel();
    let buffer = std::sync::Arc::new(Mutex::new(CappedBuffer::default()));
    let shared = buffer.clone();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 64 * 1024];
        loop {
            match source.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => shared.lock().unwrap().push(&chunk[..n]),
            }
        }
        let _ = tx.send(());
    });
    Reader { buffer, done }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capped_buffer_keeps_the_last_mib() {
        let mut b = CappedBuffer::default();
        b.push(&vec![b'a'; OUTPUT_CAP]);
        b.push(b"tail");
        let s = b.into_string();
        assert!(s.starts_with("[oughta: 4 earlier bytes dropped]\n"));
        assert!(s.ends_with("tail"));
        assert_eq!(
            s.len(),
            OUTPUT_CAP + "[oughta: 4 earlier bytes dropped]\n".len()
        );
    }
}
