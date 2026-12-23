//! `ctx.run_command`: direct exec, minimal environment, capped capture, timeouts, and
//! killing every process a run started (sections 4.1, G6, G7, G9, G21).

use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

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
        let mut dropped = self.dropped;
        if dropped > 0 {
            // The cut may have split a character: its last (at most 3) bytes go with its first.
            let split = all
                .iter()
                .take(3)
                .take_while(|&&b| b & 0xC0 == 0x80)
                .count();
            all.drain(..split);
            dropped += split as u64;
        }
        let text = String::from_utf8_lossy(&all).into_owned();
        if dropped > 0 {
            format!("[oughta: {dropped} earlier bytes dropped]\n{text}")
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
    jobs: Mutex<Vec<std::sync::Arc<windows_job::Job>>>,
    #[cfg(not(any(unix, windows)))]
    _none: Mutex<()>,
}

impl ProcessTracker {
    /// Kills everything started so far.
    pub fn kill_all(&self) {
        #[cfg(unix)]
        {
            let groups = std::mem::take(&mut *self.groups.lock().unwrap());
            for &g in &groups {
                kill_group(g);
            }
            // Each group's leader is a command whose own wait reaps it: reaping it here would
            // make that wait fail.
            #[cfg(target_os = "linux")]
            linux::kill_orphans(&groups);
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

    /// Forgets a finished command's process group once it's empty: from then on its ID can be
    /// reused by an unrelated process, which killing the group at the end would hit.
    #[cfg(unix)]
    fn forget_if_gone(&self, pgid: i32) {
        use nix::sys::signal::{Signal, killpg};
        use nix::unistd::Pid;
        if killpg(Pid::from_raw(pgid), None::<Signal>).is_err() {
            self.groups.lock().unwrap().retain(|&g| g != pgid);
        }
    }
}

/// Call once at startup: on Linux, adopt orphaned descendants so they can be killed (G7).
pub fn become_subreaper() {
    #[cfg(target_os = "linux")]
    linux::become_subreaper();
}

/// Of the processes seen, as (pid, parent pid), the children of `me` other than the commands
/// still being waited for: the orphans it adopted, which only it can reap.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn adoptees(seen: &[(i32, i32)], me: i32, waited: &[i32]) -> Vec<i32> {
    seen.iter()
        .filter(|&&(pid, parent)| parent == me && !waited.contains(&pid))
        .map(|&(pid, _)| pid)
        .collect()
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

    /// Kills and reaps the orphans this process adopted as subreaper: every child but the
    /// commands in `waited`, which their own waits reap.
    pub fn kill_orphans(waited: &[i32]) {
        use nix::sys::signal::{Signal, kill};
        use nix::sys::wait::{WaitPidFlag, waitpid};
        use nix::unistd::Pid;
        let me = std::process::id() as i32;
        for _ in 0..50 {
            let mut seen = Vec::new();
            if let Ok(entries) = std::fs::read_dir("/proc") {
                for e in entries.flatten() {
                    let Ok(pid) = e.file_name().to_string_lossy().parse::<i32>() else {
                        continue;
                    };
                    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
                        continue;
                    };
                    let after = stat.rsplit_once(')').map(|(_, r)| r).unwrap_or("");
                    let parent: i32 = after
                        .split_whitespace()
                        .nth(1)
                        .and_then(|p| p.parse().ok())
                        .unwrap_or(0);
                    if !is_own_thread(pid) {
                        seen.push((pid, parent));
                    }
                }
            }
            let orphans = super::adoptees(&seen, me, waited);
            if orphans.is_empty() {
                return;
            }
            for &pid in &orphans {
                let _ = kill(Pid::from_raw(pid), Signal::SIGKILL);
                // By pid only: never another thread's command.
                let _ = waitpid(Pid::from_raw(pid), Some(WaitPidFlag::WNOHANG));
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
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

    /// Starts the threads of a process created suspended. False if none could be started.
    pub fn resume(pid: u32) -> bool {
        let mut resumed = false;
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return false;
            }
            let mut entry = THREADENTRY32 {
                dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
                ..Default::default()
            };
            let mut more = Thread32First(snapshot, &mut entry) != 0;
            while more {
                if entry.th32OwnerProcessID == pid {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if !thread.is_null() {
                        resumed |= ResumeThread(thread) != u32::MAX;
                        CloseHandle(thread);
                    }
                }
                more = Thread32Next(snapshot, &mut entry) != 0;
            }
            CloseHandle(snapshot);
        }
        resumed
    }

    pub struct Job(HANDLE);

    // The handle is only used to terminate or close the job, which any thread may do.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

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
    /// Where a first argument that is a path is from: the project root or `subject_root`.
    pub root: &'a Path,
    /// Where the command runs.
    pub cwd: &'a Path,
    /// The minimal environment plus the variables the calling function declared.
    pub env: &'a [(OsString, OsString)],
    pub timeout: Duration,
    /// For `OUGHTA_IS_RUNNING`, as it is: it may not be valid Unicode.
    pub project_root: &'a Path,
    /// Written to the command's standard input, which is then closed; without it, standard
    /// input is closed from the start.
    pub standard_input: Option<&'a [u8]>,
}

/// The minimal environment (`oughta help contract`) from this process's environment, but for
/// `OUGHTA_IS_RUNNING`, which `run` adds. Values are kept as they are, even when they aren't
/// valid Unicode.
pub fn minimal_environment() -> Vec<(OsString, OsString)> {
    let mut env = Vec::new();
    for (key, value) in std::env::vars_os() {
        // A name that isn't valid Unicode is none of the names kept.
        let Some(k) = key.to_str() else {
            continue;
        };
        // Names are case-insensitive only on Windows (`Path`).
        let upper = if cfg!(windows) {
            k.to_ascii_uppercase()
        } else {
            k.to_string()
        };
        let keep = matches!(upper.as_str(), "PATH" | "HOME" | "LANG" | "TMPDIR")
            || upper.starts_with("LC_")
            || (cfg!(windows)
                && matches!(
                    upper.as_str(),
                    "SYSTEMROOT"
                        | "PATHEXT"
                        | "TEMP"
                        | "TMP"
                        | "USERPROFILE"
                        | "COMSPEC"
                        | "PROGRAMDATA"
                        | "LOCALAPPDATA"
                        | "APPDATA"
                ));
        if keep && upper != crate::project::IS_RUNNING_VAR {
            env.push((key, value));
        }
    }
    env
}

/// A program given with a path separator, which is never looked up on `PATH`.
fn is_path(program: &str) -> bool {
    program.contains('/') || (cfg!(windows) && program.contains('\\'))
}

/// Finds a program the way a shell would: a path as given, else through `PATH` (and
/// `PATHEXT` on Windows).
fn resolve<K: AsRef<OsStr>, V: AsRef<OsStr>>(
    program: &str,
    env: &[(K, V)],
    cwd: &Path,
) -> Option<PathBuf> {
    if is_path(program) {
        let p = cwd.join(program);
        return p.is_file().then_some(p);
    }
    let get = |name: &str| {
        env.iter()
            .find(|(k, _)| k.as_ref().eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_ref().to_owned())
    };
    let path = get("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        let mut e = vec![String::new()];
        // An empty PATHEXT counts as unset, as in cmd.
        let pathext = get("PATHEXT")
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|p| p.split(';').any(|s| !s.is_empty()));
        e.extend(
            pathext
                .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into())
                .split(';')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
        );
        e
    } else {
        vec![String::new()]
    };
    // On Windows, a name already ending in one of the extensions (`npm.cmd`) is found as it is.
    let has_ext = |p: &Path| {
        p.extension().is_some_and(|e| {
            exts.iter()
                .any(|x| x.eq_ignore_ascii_case(&format!(".{}", e.to_string_lossy())))
        })
    };
    for dir in std::env::split_paths(&path) {
        // A relative entry is relative to where the command runs, not to where oughta started.
        let dir = cwd.join(dir);
        for ext in &exts {
            let candidate = dir.join(format!("{program}{ext}"));
            let runnable = if cfg!(windows) {
                !ext.is_empty() || has_ext(&candidate)
            } else {
                is_executable(&candidate)
            };
            if candidate.is_file() && runnable {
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
fn is_executable(_: &Path) -> bool {
    false
}

/// Starts the command, again for up to half a second while its file is busy: Linux refuses to
/// start a file still held open for writing, as it is when another process starts just as the
/// file is written.
fn spawn_unless_busy(command: &mut Command) -> std::io::Result<std::process::Child> {
    let mut tries = 0;
    loop {
        match command.spawn() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && tries < 10 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            started => return started,
        }
    }
}

/// Runs one command to completion or timeout. Every process it starts is tracked.
pub fn run(spec: &CommandSpec, tracker: &ProcessTracker) -> Result<CommandOutput, CommandError> {
    run_with_stacks(spec, tracker, READER_STACK, READER_STACK)
}

/// `run`, with `reader_stack` bytes of stack for each thread reading the command's output and
/// `writer_stack` for the one writing its standard input.
fn run_with_stacks(
    spec: &CommandSpec,
    tracker: &ProcessTracker,
    reader_stack: usize,
    writer_stack: usize,
) -> Result<CommandOutput, CommandError> {
    let Some(program) = spec.arguments.first() else {
        return Err(CommandError {
            kind: CommandErrorKind::CouldNotStart,
            message: "run_command needs at least one argument: the command".into(),
        });
    };
    // A path is from the root, wherever the command runs; a relative `PATH` entry is from where
    // it runs.
    let from = if is_path(program) {
        spec.root
    } else {
        spec.cwd
    };
    let Some(path) = resolve(program, spec.env, from) else {
        return Err(CommandError {
            kind: CommandErrorKind::NotFound,
            message: if is_path(program) {
                format!("command `{program}` not found")
            } else {
                format!("command `{program}` not found on PATH")
            },
        });
    };
    let could_not_start = |e: std::io::Error| CommandError {
        kind: CommandErrorKind::CouldNotStart,
        message: format!("couldn't start `{program}`: {e}"),
    };
    // Pipes of our own: we keep a writer of each, to write an end marker after the command.
    let (out_read, out_write) = std::io::pipe().map_err(could_not_start)?;
    let (err_read, err_write) = std::io::pipe().map_err(could_not_start)?;
    let out_end = out_write.try_clone().map_err(could_not_start)?;
    let err_end = err_write.try_clone().map_err(could_not_start)?;
    // A thread for each stream, before the command starts: refused one, it isn't started.
    let readers = [
        spawn_reader(out_read, out_end, reader_stack).map_err(could_not_start)?,
        spawn_reader(err_read, err_end, reader_stack).map_err(could_not_start)?,
    ];
    // Standard input is written on a thread of its own, so a command that writes before it has
    // read all its input never waits for us, nor we for it.
    let stdin = match spec.standard_input {
        None => Stdio::null(),
        Some(input) => {
            let (read, write) = std::io::pipe().map_err(could_not_start)?;
            spawn_writer(write, input.to_vec(), writer_stack).map_err(could_not_start)?;
            Stdio::from(read)
        }
    };
    let mut command = Command::new(&path);
    command
        .args(&spec.arguments[1..])
        .current_dir(spec.cwd)
        .env_clear()
        .envs(spec.env.iter().map(|(k, v)| (k, v)))
        .env(crate::project::IS_RUNNING_VAR, spec.project_root)
        .stdin(stdin)
        .stdout(out_write)
        .stderr(err_write);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    // Suspended until it's in its Job Object, so nothing it starts can escape the job.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);
    }
    // Started and tracked under the lock: an interrupt in between would take it for an orphan.
    #[cfg(unix)]
    let mut groups = tracker.groups.lock().unwrap();
    let mut child = spawn_unless_busy(&mut command).map_err(could_not_start)?;
    // It holds the command's ends of the pipes.
    drop(command);
    #[cfg(unix)]
    {
        groups.push(child.id() as i32);
        drop(groups);
    }
    #[cfg(windows)]
    let job = {
        use std::os::windows::io::AsRawHandle;
        let job =
            windows_job::Job::for_process(child.as_raw_handle() as _).map(std::sync::Arc::new);
        if let Some(job) = &job {
            tracker.jobs.lock().unwrap().push(job.clone());
        }
        if !windows_job::resume(child.id()) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CommandError {
                kind: CommandErrorKind::CouldNotStart,
                message: format!("couldn't start `{program}`: its process couldn't be resumed"),
            });
        }
        job
    };
    // The whole tree: the command and everything it started.
    let stop = |child: &mut std::process::Child| {
        let _ = child.kill();
        #[cfg(unix)]
        kill_group(child.id() as i32);
        #[cfg(windows)]
        if let Some(job) = &job {
            job.terminate();
        }
        let _ = child.wait();
        // Killed, it's as finished as a command that returned: its ID may be reused from now on.
        #[cfg(unix)]
        tracker.forget_if_gone(child.id() as i32);
    };
    // An interrupt whose kill came before the command was tracked missed it: stop it now,
    // rather than wait for it.
    if crate::rig::INTERRUPTED.load(std::sync::atomic::Ordering::SeqCst) {
        stop(&mut child);
        return Err(CommandError {
            kind: CommandErrorKind::CouldNotStart,
            message: format!("couldn't start `{program}`: interrupted"),
        });
    }
    let status = child.wait_timeout(spec.timeout).ok().flatten();
    let Some(status) = status else {
        stop(&mut child);
        return Err(CommandError {
            kind: CommandErrorKind::TimedOut,
            message: format!(
                "`{program}` didn't finish within {} ms",
                spec.timeout.as_millis()
            ),
        });
    };
    #[cfg(unix)]
    tracker.forget_if_gone(child.id() as i32);
    let [out, err] = readers.map(Reader::finish);
    Ok(CommandOutput {
        exit_code: status.code().map(i64::from).unwrap_or(-1),
        standard_output: out,
        standard_error: err,
    })
}

struct Reader {
    buffer: std::sync::Arc<Mutex<CappedBuffer>>,
    done: std::sync::mpsc::Receiver<()>,
    /// Our writer of the pipe, for the end marker.
    end: std::io::PipeWriter,
    marker: [u8; 32],
}

impl Reader {
    /// What the command and its processes wrote before it exited. The marker written now comes
    /// after all of it in the pipe, so it's read completely, however long that takes; what a
    /// background process still holding the pipe writes after the marker isn't waited for.
    fn finish(self) -> String {
        let Reader {
            buffer,
            done,
            mut end,
            marker,
        } = self;
        let _ = end.write_all(&marker);
        drop(end);
        let _ = done.recv();
        std::mem::take(&mut *buffer.lock().unwrap()).into_string()
    }
}

/// 32 bytes no command can be expected to write.
fn end_marker() -> [u8; 32] {
    use std::hash::{BuildHasher, Hasher};
    let mut marker = [0u8; 32];
    for (i, part) in marker.chunks_mut(8).enumerate() {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_usize(i);
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default(),
        );
        part.copy_from_slice(&h.finish().to_le_bytes());
    }
    marker
}

/// The stack of a thread reading a command's output: it only copies bytes.
const READER_STACK: usize = 256 * 1024;

/// Starts a thread with `stack` bytes of stack writing `input` to `sink`, then closing it. A
/// command that exits or is killed before reading all of it ends the write with an error.
fn spawn_writer(
    mut sink: std::io::PipeWriter,
    input: Vec<u8>,
    stack: usize,
) -> std::io::Result<()> {
    std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            let _ = sink.write_all(&input);
        })?;
    Ok(())
}

/// Starts a thread with `stack` bytes of stack reading `source` until `end` writes the marker.
fn spawn_reader(
    mut source: std::io::PipeReader,
    end: std::io::PipeWriter,
    stack: usize,
) -> std::io::Result<Reader> {
    let (tx, done) = std::sync::mpsc::channel();
    let buffer = std::sync::Arc::new(Mutex::new(CappedBuffer::default()));
    let shared = buffer.clone();
    let marker = end_marker();
    std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            let mut chunk = vec![0u8; 64 * 1024];
            // Bytes read but not yet pushed: the last few may be the start of the marker.
            let mut held: Vec<u8> = Vec::new();
            loop {
                let n = match source.read(&mut chunk) {
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                held.extend_from_slice(&chunk[..n]);
                if let Some(at) = held.windows(marker.len()).position(|w| w == marker) {
                    shared.lock().unwrap().push(&held[..at]);
                    let _ = tx.send(());
                    // Keep draining, so a background process writing to the pipe isn't stopped.
                    while matches!(source.read(&mut chunk), Ok(n) if n > 0) {}
                    return;
                }
                let cut = held.len().saturating_sub(marker.len() - 1);
                shared.lock().unwrap().push(&held[..cut]);
                held.drain(..cut);
            }
            shared.lock().unwrap().push(&held);
            // The marker's writer may be waiting for room in the pipe: let it fail instead.
            drop(source);
            let _ = tx.send(());
        })?;
    Ok(Reader {
        buffer,
        done,
        end,
        marker,
    })
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/shared/rust/unit/command.rs"]
mod unit_helpers;

#[cfg(all(test, rigs, target_os = "linux"))]
#[path = "../.oughta/rigs/busy_command_file_retried/unit.rs"]
mod busy_command_file_retried;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/absolute_command_path/unit.rs"]
mod absolute_command_path;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/background_output_holders_dont_block/unit.rs"]
mod background_output_holders_dont_block;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/capped_output_starts_at_a_character/unit.rs"]
mod capped_output_starts_at_a_character;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/command_error_messages/unit.rs"]
mod command_error_messages;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/command_paths_relative_to_project_root/unit.rs"]
mod command_paths_relative_to_project_root;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/command_tree_tracked_from_its_start/unit.rs"]
mod command_tree_tracked_from_its_start;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/empty_command_could_not_start/unit.rs"]
mod empty_command_could_not_start;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/empty_pathext_counts_as_unset/unit.rs"]
mod empty_pathext_counts_as_unset;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/finished_command_groups_forgotten/unit.rs"]
mod finished_command_groups_forgotten;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/interrupt_reaps_only_adopted_orphans/unit.rs"]
mod interrupt_reaps_only_adopted_orphans;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/interrupt_stops_commands_being_started/unit.rs"]
mod interrupt_stops_commands_being_started;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/output_complete_up_to_exit/unit.rs"]
mod output_complete_up_to_exit;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/output_decoded_lossily/unit.rs"]
mod output_decoded_lossily;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/path_lookup_needs_executable_files/unit.rs"]
mod path_lookup_needs_executable_files;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/path_searched_in_order/unit.rs"]
mod path_searched_in_order;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/pathext_defaults_when_unset/unit.rs"]
mod pathext_defaults_when_unset;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/relative_path_entries_from_working_directory/unit.rs"]
mod relative_path_entries_from_working_directory;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/signal_exit_code_minus_one/unit.rs"]
mod signal_exit_code_minus_one;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/windows_name_with_pathext_extension/unit.rs"]
mod windows_name_with_pathext_extension;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/windows_path_needs_full_file_name/unit.rs"]
mod windows_path_needs_full_file_name;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/refused_threads_never_crash_a_run/unit.rs"]
mod refused_threads_never_crash_a_run;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/capped_output_says_what_was_dropped/unit.rs"]
mod capped_output_says_what_was_dropped;
