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
    pub cwd: &'a Path,
    /// The minimal environment plus the variables the calling function declared.
    pub env: &'a [(OsString, OsString)],
    pub timeout: Duration,
    /// For `OUGHTA_IS_RUNNING`, as it is: it may not be valid Unicode.
    pub project_root: &'a Path,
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
    let mut command = Command::new(&path);
    command
        .args(&spec.arguments[1..])
        .current_dir(spec.cwd)
        .env_clear()
        .envs(spec.env.iter().map(|(k, v)| (k, v)))
        .env(crate::project::IS_RUNNING_VAR, spec.project_root)
        .stdin(Stdio::null())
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
    let mut child = command.spawn().map_err(could_not_start)?;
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
    let readers = [
        spawn_reader(out_read, out_end),
        spawn_reader(err_read, err_end),
    ];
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

fn spawn_reader(mut source: std::io::PipeReader, end: std::io::PipeWriter) -> Reader {
    let (tx, done) = std::sync::mpsc::channel();
    let buffer = std::sync::Arc::new(Mutex::new(CappedBuffer::default()));
    let shared = buffer.clone();
    let marker = end_marker();
    std::thread::spawn(move || {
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
    });
    Reader {
        buffer,
        done,
        end,
        marker,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// Runs `args` in `dir` with the minimal environment, `PATH` replaced when given, then
    /// stops whatever it left running (without touching other tests' processes).
    fn run_in(
        dir: &Path,
        args: &[&str],
        path: Option<&Path>,
        timeout_ms: u64,
    ) -> Result<CommandOutput, CommandError> {
        let mut env = minimal_environment();
        if let Some(path) = path {
            env.retain(|(k, _)| !k.eq_ignore_ascii_case("PATH"));
            env.push(("PATH".into(), path.into()));
        }
        let arguments: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let tracker = ProcessTracker::default();
        let result = run(
            &CommandSpec {
                arguments: &arguments,
                cwd: dir,
                env: &env,
                timeout: Duration::from_millis(timeout_ms),
                project_root: dir,
            },
            &tracker,
        );
        #[cfg(unix)]
        for g in std::mem::take(&mut *tracker.groups.lock().unwrap()) {
            kill_group(g);
        }
        #[cfg(windows)]
        for job in std::mem::take(&mut *tracker.jobs.lock().unwrap()) {
            job.terminate();
        }
        result
    }

    /// Writes a script that prints `word`: `NAME.cmd` on Windows, an executable `NAME` elsewhere.
    fn script(dir: &Path, name: &str, word: &str) -> String {
        std::fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
        if cfg!(windows) {
            let file = format!("{name}.cmd");
            std::fs::write(dir.join(&file), format!("@echo {word}\r\n")).unwrap();
            file
        } else {
            let path = dir.join(name);
            std::fs::write(&path, format!("#!/bin/sh\necho {word}\n")).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            name.to_string()
        }
    }

    #[test]
    fn command_paths_relative_to_project_root() {
        let root = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let empty = tempfile::tempdir().unwrap();
        let hello = script(root.path(), "sub/hello", "hello");
        let out = run_in(root.path(), &[&hello], Some(empty.path()), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "hello");
        if cfg!(windows) {
            let back = hello.replace('/', "\\");
            let out = run_in(root.path(), &[&back], Some(empty.path()), 10000).unwrap();
            assert_eq!(out.standard_output.trim(), "hello");
        }
        // A path is never looked up on PATH, even where PATH has it.
        let other = script(elsewhere.path(), "sub/other", "other");
        let err = run_in(root.path(), &[&other], Some(elsewhere.path()), 10000).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::NotFound, "{err:?}");
    }

    #[test]
    fn absolute_command_path() {
        let root = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let empty = tempfile::tempdir().unwrap();
        let file = script(elsewhere.path(), "sub/tool", "absolute");
        let absolute = elsewhere.path().join(file);
        let absolute = absolute.to_string_lossy();
        let out = run_in(root.path(), &[&absolute], Some(empty.path()), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "absolute");
    }

    // PATHEXT exists only on Windows.
    #[cfg(windows)]
    #[test]
    fn windows_name_with_pathext_extension() {
        let dir = tempfile::tempdir().unwrap();
        let file = script(dir.path(), "tool", "hi");
        std::fs::write(dir.path().join("data.txt"), "data\n").unwrap();
        let path = vec![(
            "PATH".to_string(),
            dir.path().to_string_lossy().into_owned(),
        )];
        assert_eq!(
            resolve(&file, &path, dir.path()),
            Some(dir.path().join(&file))
        );
        let upper = file.to_uppercase();
        assert_eq!(
            resolve(&upper, &path, dir.path()),
            Some(dir.path().join(&upper))
        );
        assert_eq!(resolve("data.txt", &path, dir.path()), None);
        let out = run_in(dir.path(), &[&file], Some(dir.path()), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "hi");
    }

    // PATHEXT exists only on Windows.
    #[cfg(windows)]
    #[test]
    fn pathext_defaults_when_unset() {
        let dir = tempfile::tempdir().unwrap();
        let file = script(dir.path(), "tool", "hi");
        let path = vec![(
            "PATH".to_string(),
            dir.path().to_string_lossy().into_owned(),
        )];
        let found = resolve("tool", &path, dir.path()).expect("found through .CMD");
        // Windows file names are case-insensitive: it's found as `tool.CMD`.
        let expected = dir.path().join(file);
        assert!(
            found
                .to_string_lossy()
                .eq_ignore_ascii_case(&expected.to_string_lossy()),
            "{found:?}"
        );
        let mut only_exe = path.clone();
        only_exe.push(("PATHEXT".into(), ".EXE".into()));
        assert_eq!(resolve("tool", &only_exe, dir.path()), None);
        // Each default extension finds its file, and no other extension does.
        for (env, ext, found) in default_extensions_found("") {
            assert_eq!(found, ext != "js", "PATHEXT {env:?}: tool.{ext}");
        }
    }

    /// With PATHEXT `pathext` ("" for unset): for each of .com, .exe, .bat, .cmd and .js, whether
    /// `tool` finds `tool.EXT` alone in a PATH directory.
    #[cfg(windows)]
    fn default_extensions_found(pathext: &str) -> Vec<(String, &'static str, bool)> {
        let mut out = Vec::new();
        for ext in ["com", "exe", "bat", "cmd", "js"] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join(format!("tool.{ext}")), "x").unwrap();
            let mut env = vec![(
                "PATH".to_string(),
                dir.path().to_string_lossy().into_owned(),
            )];
            if !pathext.is_empty() {
                env.push(("PATHEXT".to_string(), pathext.to_string()));
            }
            let found = resolve("tool", &env, dir.path()).is_some();
            out.push((pathext.to_string(), ext, found));
        }
        out
    }

    // PATHEXT exists only on Windows.
    #[cfg(windows)]
    #[test]
    fn empty_pathext_counts_as_unset() {
        let dir = tempfile::tempdir().unwrap();
        script(dir.path(), "tool", "hi");
        for empty in ["", ";"] {
            let env = vec![
                (
                    "PATH".to_string(),
                    dir.path().to_string_lossy().into_owned(),
                ),
                ("PATHEXT".to_string(), empty.to_string()),
            ];
            assert!(resolve("tool", &env, dir.path()).is_some(), "{empty:?}");
            assert!(resolve("tool.cmd", &env, dir.path()).is_some(), "{empty:?}");
        }
        // With an empty list, each default extension finds its file, and no other extension does.
        for (env, ext, found) in default_extensions_found(";") {
            assert_eq!(found, ext != "js", "PATHEXT {env:?}: tool.{ext}");
        }
    }

    // PATHEXT exists only on Windows.
    #[cfg(windows)]
    #[test]
    fn windows_path_needs_full_file_name() {
        let root = tempfile::tempdir().unwrap();
        let file = script(root.path(), "sub/tool", "hi");
        let path = vec![(
            "PATH".to_string(),
            root.path().join("sub").to_string_lossy().into_owned(),
        )];
        // As a path, only the full file name is found; as a name, PATHEXT applies.
        assert_eq!(resolve("sub/tool", &path, root.path()), None);
        assert_eq!(resolve("sub\\tool", &path, root.path()), None);
        assert_eq!(
            resolve(&file, &path, root.path()),
            Some(root.path().join(&file))
        );
        assert!(resolve("tool", &path, root.path()).is_some());
    }

    #[test]
    fn path_searched_in_order() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        script(first.path(), "tool", "first");
        script(second.path(), "tool", "second");
        let both = std::env::join_paths([first.path(), second.path()]).unwrap();
        let out = run_in(first.path(), &["tool"], Some(Path::new(&both)), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "first");
        let both = std::env::join_paths([second.path(), first.path()]).unwrap();
        let out = run_in(first.path(), &["tool"], Some(Path::new(&both)), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "second");
        if cfg!(windows) {
            // Within a directory, the extensions are tried in PATHEXT's order.
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("tool.bat"), "@echo bat\r\n").unwrap();
            std::fs::write(dir.path().join("tool.cmd"), "@echo cmd\r\n").unwrap();
            let mut env = vec![(
                "PATH".to_string(),
                dir.path().to_string_lossy().into_owned(),
            )];
            let found = |env: &[(String, String)]| {
                resolve("tool", env, dir.path())
                    .and_then(|p| p.extension().map(|e| e.to_string_lossy().to_lowercase()))
            };
            assert_eq!(found(&env).as_deref(), Some("bat"));
            env.push(("PATHEXT".into(), ".CMD;.BAT".into()));
            assert_eq!(found(&env).as_deref(), Some("cmd"));
        }
    }

    #[test]
    fn relative_path_entries_from_working_directory() {
        // A relative PATH entry is a directory under the command's working directory, wherever
        // oughta itself was started.
        let root = tempfile::tempdir().unwrap();
        script(root.path(), "tools/rel_tool", "from root");
        let rel = Path::new("tools");
        let out = run_in(root.path(), &["rel_tool"], Some(rel), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "from root");
        let found = resolve("rel_tool", &[("PATH", "tools")], root.path());
        assert!(found.is_some_and(|p| p.starts_with(root.path())));
    }

    // Windows has no executable bit; PATHEXT decides.
    #[cfg(unix)]
    #[test]
    fn path_lookup_needs_executable_files() {
        let dir = tempfile::tempdir().unwrap();
        script(dir.path(), "tool", "hi");
        std::fs::write(dir.path().join("plain"), "echo hi\n").unwrap();
        let path = vec![(
            "PATH".to_string(),
            dir.path().to_string_lossy().into_owned(),
        )];
        assert_eq!(
            resolve("tool", &path, dir.path()),
            Some(dir.path().join("tool"))
        );
        assert_eq!(resolve("plain", &path, dir.path()), None);
    }

    #[test]
    fn empty_command_could_not_start() {
        let dir = tempfile::tempdir().unwrap();
        let err = run_in(dir.path(), &[], None, 1000).unwrap_err();
        assert_eq!(
            err,
            CommandError {
                kind: CommandErrorKind::CouldNotStart,
                message: "run_command needs at least one argument: the command".into(),
            }
        );
    }

    #[test]
    fn command_error_messages() {
        let dir = tempfile::tempdir().unwrap();
        let err = run_in(dir.path(), &["no-such-oughta-command"], None, 1000).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::NotFound);
        assert_eq!(
            err.message,
            "command `no-such-oughta-command` not found on PATH"
        );
        // A path isn't looked up on PATH.
        let mut missing = vec!["./no-such-oughta-command", "sub/no-such-oughta-command"];
        if cfg!(windows) {
            missing.push("sub\\no-such-oughta-command");
        }
        for program in missing {
            let err = run_in(dir.path(), &[program], None, 1000).unwrap_err();
            assert_eq!(err.kind, CommandErrorKind::NotFound);
            assert_eq!(err.message, format!("command `{program}` not found"));
        }
        // A file that isn't a program.
        std::fs::create_dir_all(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/data.txt"), "data\n").unwrap();
        let err = run_in(dir.path(), &["sub/data.txt"], None, 1000).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::CouldNotStart, "{err:?}");
        assert!(
            err.message.starts_with("couldn't start `sub/data.txt`: ") && err.message.len() > 32,
            "{err:?}"
        );
        let sleep: &[&str] = if cfg!(windows) {
            &["powershell", "-NoProfile", "-Command", "Start-Sleep 10"]
        } else {
            &["sleep", "10"]
        };
        let err = run_in(dir.path(), sleep, None, 300).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::TimedOut);
        assert_eq!(
            err.message,
            format!("`{}` didn't finish within 300 ms", sleep[0])
        );
    }

    #[test]
    fn output_decoded_lossily() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("bad.bin"), b"\xffok").unwrap();
        let (out, err): (&[&str], &[&str]) = if cfg!(windows) {
            (
                &["cmd", "/c", "type bad.bin"],
                &["cmd", "/c", "type bad.bin 1>&2"],
            )
        } else {
            (&["cat", "bad.bin"], &["sh", "-c", "cat bad.bin >&2"])
        };
        let o = run_in(dir.path(), out, None, 10000).unwrap();
        assert_eq!(o.standard_output, "\u{FFFD}ok");
        let e = run_in(dir.path(), err, None, 10000).unwrap();
        assert_eq!(e.standard_error, "\u{FFFD}ok");
    }

    #[test]
    fn signal_exit_code_minus_one() {
        let dir = tempfile::tempdir().unwrap();
        // An exit code is passed through as it is.
        let exit3: &[&str] = if cfg!(windows) {
            &["cmd", "/c", "exit 3"]
        } else {
            &["sh", "-c", "exit 3"]
        };
        assert_eq!(run_in(dir.path(), exit3, None, 10000).unwrap().exit_code, 3);
        // Only Unix kills by signal; a Windows process always has an exit code.
        if cfg!(unix) {
            let killed = run_in(dir.path(), &["sh", "-c", "kill -9 $$"], None, 10000).unwrap();
            assert_eq!(killed.exit_code, -1);
        }
    }

    #[test]
    fn background_output_holders_dont_block() {
        let dir = tempfile::tempdir().unwrap();
        let args: &[&str] = if cfg!(windows) {
            &[
                "cmd",
                "/c",
                "start /b powershell -NoProfile -Command Start-Sleep 2; 'late'; Start-Sleep 20 & echo hi",
            ]
        } else {
            &["sh", "-c", "(sleep 2; echo late; sleep 20) & echo hi"]
        };
        let started = Instant::now();
        let out = run_in(dir.path(), args, None, 30000).unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "waited {:?} for the background process",
            started.elapsed()
        );
        assert_eq!(out.standard_output.trim(), "hi", "{out:?}");
    }

    #[test]
    fn command_tree_tracked_from_its_start() {
        let dir = tempfile::tempdir().unwrap();
        // On Unix the command leads its own process group from its first instruction: the group
        // is set before it runs, not after.
        if cfg!(unix) {
            let out = run_in(
                dir.path(),
                &["sh", "-c", "ps -o pgid= -p $$; echo $$"],
                None,
                10000,
            )
            .unwrap();
            let ids: Vec<&str> = out.standard_output.split_whitespace().collect();
            assert_eq!(ids.len(), 2, "{out:?}");
            assert_eq!(
                ids[0], ids[1],
                "the command isn't its group's leader: {out:?}"
            );
        }
        // A process the command starts at once, before anything else, is killed with it.
        let args: &[&str] = if cfg!(windows) {
            &[
                "powershell",
                "-NoProfile",
                "-Command",
                "(Start-Process -PassThru -WindowStyle Hidden powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 300').Id",
            ]
        } else {
            &["sh", "-c", "sleep 300 > /dev/null 2>&1 & echo $!"]
        };
        // Two PowerShell starts can take over 30 s on a busy CI runner.
        let out = run_in(dir.path(), args, None, 120000).unwrap();
        let pid = out.standard_output.trim().to_string();
        assert!(pid.parse::<u32>().is_ok(), "{out:?}");
        std::thread::sleep(Duration::from_millis(300));
        let alive = if cfg!(windows) {
            let out = Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/NH"])
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).contains(&pid)
        } else {
            // A zombie is dead too: under `oughta run` on Linux, the killed process waits as a
            // child of the outer oughta (its subreaper) until that run ends.
            let out = Command::new("ps")
                .args(["-o", "stat=", "-p", &pid])
                .output()
                .unwrap();
            let state = String::from_utf8_lossy(&out.stdout);
            !state.trim().is_empty() && !state.trim().starts_with('Z')
        };
        assert!(!alive, "process {pid} outlived its command");
    }

    #[test]
    fn interrupt_reaps_only_adopted_orphans() {
        // (pid, parent pid) of processes seen in /proc. oughta is 10; 20 and 21 are commands a
        // worker is still waiting for, so only its own wait may reap them.
        let seen = [(20, 10), (21, 10), (30, 10), (31, 10), (40, 99)];
        assert_eq!(adoptees(&seen, 10, &[20, 21]), [30, 31]);
        assert_eq!(adoptees(&seen, 10, &[]), [20, 21, 30, 31]);
        assert_eq!(adoptees(&seen, 99, &[40]), Vec::<i32>::new());
    }

    /// Sets the interrupt flag for its whole process, so it runs in a process of its own.
    #[test]
    #[ignore = "sets the process-wide interrupt flag; run by interrupt_stops_commands_being_started"]
    fn start_while_interrupted() {
        crate::rig::INTERRUPTED.store(true, std::sync::atomic::Ordering::SeqCst);
        let dir = tempfile::tempdir().unwrap();
        let sleep: &[&str] = if cfg!(windows) {
            &["ping", "-n", "31", "127.0.0.1"]
        } else {
            &["sleep", "30"]
        };
        let started = Instant::now();
        let err = run_in(dir.path(), sleep, None, 60000).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::CouldNotStart, "{err:?}");
        assert!(err.message.ends_with(": interrupted"), "{err:?}");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "waited for the command"
        );
    }

    #[test]
    fn interrupt_stops_commands_being_started() {
        // A command started once the run is being interrupted is stopped at once, not waited
        // for: the interrupt's own kill may have come before it was tracked.
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "command::tests::start_while_interrupted",
                "--exact",
                "--ignored",
                "--quiet",
                "--test-threads=1",
            ])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    // Only on Unix: Job Objects are handles, never reused; process group IDs are.
    #[cfg(unix)]
    #[test]
    fn finished_command_groups_forgotten() {
        let dir = tempfile::tempdir().unwrap();
        let env = minimal_environment();
        let tracker = ProcessTracker::default();
        let go = |args: &[&str]| {
            let arguments: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            let spec = CommandSpec {
                arguments: &arguments,
                cwd: dir.path(),
                env: &env,
                timeout: Duration::from_secs(10),
                project_root: dir.path(),
            };
            run(&spec, &tracker).unwrap();
            tracker.groups.lock().unwrap().clone()
        };
        // Nothing left in its group: forgotten.
        assert_eq!(go(&["true"]), Vec::<i32>::new());
        // Stopped at its timeout, nothing is left in its group either: forgotten.
        let arguments: Vec<String> = ["sleep", "30"].map(String::from).to_vec();
        let spec = CommandSpec {
            arguments: &arguments,
            cwd: dir.path(),
            env: &env,
            timeout: Duration::from_millis(300),
            project_root: dir.path(),
        };
        let err = run(&spec, &tracker).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::TimedOut, "{err:?}");
        assert_eq!(*tracker.groups.lock().unwrap(), Vec::<i32>::new());
        // A background process left in its group: kept, to be killed at the end of the run.
        let kept = go(&["sh", "-c", "sleep 300 > /dev/null 2>&1 &"]);
        assert_eq!(kept.len(), 1);
        for g in kept {
            kill_group(g);
        }
    }

    #[test]
    fn output_complete_up_to_exit() {
        // Everything written before the command exits is read, however much is still in the
        // pipe, even while a silent background process holds the pipe open.
        let dir = tempfile::tempdir().unwrap();
        let args: &[&str] = if cfg!(windows) {
            &[
                "cmd",
                "/c",
                "start /b powershell -NoProfile -Command Start-Sleep 20 & powershell -NoProfile -Command [Console]::Out.Write('x'*3000000+'END')",
            ]
        } else {
            &[
                "sh",
                "-c",
                "sleep 20 & head -c 3000000 /dev/zero | tr '\\0' x; printf END",
            ]
        };
        let started = Instant::now();
        let out = run_in(dir.path(), args, None, 30000).unwrap();
        assert!(started.elapsed() < Duration::from_secs(15));
        let text = out.standard_output;
        assert!(
            text.ends_with("xxxEND"),
            "{:?}",
            &text[text.len().saturating_sub(50)..]
        );
        assert!(
            text.starts_with("[oughta: "),
            "{:?}",
            &text[..50.min(text.len())]
        );
        assert_eq!(text.len() - text.find('\n').unwrap() - 1, OUTPUT_CAP);
    }

    #[test]
    fn capped_buffer_keeps_the_last_mib() {
        assert_eq!(OUTPUT_CAP, 1024 * 1024);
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

    #[test]
    fn capped_output_starts_at_a_character() {
        // The cut falls inside a 4-byte character: its 3 remaining bytes are dropped too.
        let mut b = CappedBuffer::default();
        b.push("😀".as_bytes());
        b.push(&vec![b'a'; OUTPUT_CAP - 3]);
        let s = b.into_string();
        assert!(
            s.starts_with("[oughta: 4 earlier bytes dropped]\naaa"),
            "{}",
            &s[..40]
        );
        assert!(!s.contains('\u{FFFD}'));
        // A character has at most 3 bytes after its first: more were never UTF-8, and stay.
        let mut b = CappedBuffer::default();
        b.push(&[b'a', 0x80, 0x80, 0x80, 0x80, 0x80]);
        b.push(&vec![b'a'; OUTPUT_CAP - 5]);
        let s = b.into_string();
        let start = "[oughta: 4 earlier bytes dropped]\n\u{FFFD}\u{FFFD}a";
        assert!(s.starts_with(start), "{}", &s[..40]);
    }
}
