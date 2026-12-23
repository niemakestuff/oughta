//! Runs steps in a fresh project folder in the temporary folder, prints what happened as a JSON
//! list, and removes the folder. Rigs use it to check what a program does on a throwaway
//! project, never touching the real one.
//!
//! Steps, done in order:
//!
//! - `--write PATH TEXT`: writes TEXT to PATH, relative to the project folder.
//! - `--read PATH`: reports the file's text: `{"text": "..."}`, or `{"text": null}` if missing.
//! - `--dir PATH`: the next run's working folder, relative to the project folder; it's created
//!   if missing.
//! - `--input TEXT`: the next run's standard input. Without it, the run reads nothing.
//! - `--terminal`: the next run's standard input and output are a terminal, kept open until it
//!   ends, and `stdout` is what the terminal showed. TERM is left as it is (a probe's minimal
//!   environment has none) unless `--env` sets it.
//! - `--env NAME=VALUE`: sets NAME to VALUE for the next run only. Repeat it for more variables.
//! - `--run N PROGRAM ARG...`: runs PROGRAM with the N - 1 arguments after it, and reports
//!   `{"exit_code": 0, "stdout": "...", "stderr": "...", "ms": 12, "timed_out": false}`
//!   (`exit_code` is null when it was killed). A run is killed after 60 seconds.
//!
//! A PROGRAM holding a slash is a path relative to the folder the helper started in, with or
//! without the system's executable suffix. It's copied out of the way first, so a build that
//! replaces it meanwhile can't fail the run, nor the run the build. Any other PROGRAM is looked
//! up in PATH.
//!
//! Exit code 0 with the list; 125, with the reason on standard error, if a step couldn't be done.

use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const RUN_LIMIT: Duration = Duration::from_secs(60);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--copy-into") {
        if let Err(reason) = copy_into(&args[1..]) {
            eprintln!("sandbox: {reason}");
            std::process::exit(125);
        }
        return;
    }
    let root = std::env::temp_dir().join(format!("oughta-sandbox-{}", unique()));
    let result = steps(&args, &root);
    let _ = std::fs::remove_dir_all(&root);
    match result {
        Ok(json) => println!("{json}"),
        Err(reason) => {
            eprintln!("sandbox: {reason}");
            std::process::exit(125);
        }
    }
}

/// `--copy-into DIR FILE...`: copies each file (or FILE.exe) into DIR, where no build relinks it
/// while a probe runs it: cargo relinks a binary on every build, even when nothing changed. A
/// file already there with the same bytes is left as it is; any other is replaced in one rename.
/// A build relinking a file as it's read leaves it missing for a moment: retried.
fn copy_into(args: &[String]) -> Result<(), String> {
    let (dir, files) = args.split_first().ok_or("--copy-into needs a folder")?;
    let dir = Path::new(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for file in files {
        let mut from = PathBuf::from(file);
        if !from.exists() && from.with_extension("exe").exists() {
            from = from.with_extension("exe");
        }
        let name = from.file_name().ok_or(format!("{file}: no file name"))?;
        let to = dir.join(name);
        let bytes = retried(|| std::fs::read(&from)).map_err(|e| format!("{file}: {e}"))?;
        if std::fs::read(&to).is_ok_and(|there| there == bytes) {
            continue;
        }
        let part = dir.join(format!(".{}-{}", name.to_string_lossy(), unique()));
        std::fs::write(&part, &bytes).map_err(|e| format!("{}: {e}", part.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{}: {e}", part.display()))?;
        }
        retried(|| std::fs::rename(&part, &to)).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(())
}

/// Tries `f` for up to two seconds.
fn retried<T>(mut f: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut tries = 0;
    loop {
        match f() {
            Err(_) if tries < 20 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            done => return done,
        }
    }
}

fn unique() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{nanos}", std::process::id())
}

/// What the next run gets.
#[derive(Default)]
struct Next {
    dir: Option<PathBuf>,
    input: Option<String>,
    terminal: bool,
    env: Vec<(String, String)>,
}

fn steps(args: &[String], root: &Path) -> Result<String, String> {
    let project = root.join("project");
    let bin = root.join("bin");
    for dir in [&project, &bin] {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let start = std::env::current_dir().map_err(|e| format!("current folder: {e}"))?;
    let value = |i: usize| {
        args.get(i)
            .ok_or_else(|| format!("{} needs a value", args[i - 1]))
    };
    let mut results = Vec::new();
    let mut next = Next::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--write" => {
                let path = inside(&project, value(i + 1)?)?;
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::write(&path, value(i + 2)?)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                i += 3;
            }
            "--read" => {
                let path = inside(&project, value(i + 1)?)?;
                let text = match std::fs::read(&path) {
                    Ok(bytes) => json(&String::from_utf8_lossy(&bytes)),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => "null".to_string(),
                    Err(e) => return Err(format!("{}: {e}", path.display())),
                };
                results.push(format!("{{\"text\": {text}}}"));
                i += 2;
            }
            "--dir" => {
                let dir = inside(&project, value(i + 1)?)?;
                std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                next.dir = Some(dir);
                i += 2;
            }
            "--input" => {
                next.input = Some(value(i + 1)?.clone());
                i += 2;
            }
            "--terminal" => {
                next.terminal = true;
                i += 1;
            }
            "--env" => {
                let pair = value(i + 1)?;
                let (name, set) = pair
                    .split_once('=')
                    .filter(|(name, _)| !name.is_empty())
                    .ok_or_else(|| format!("--env needs NAME=VALUE, not `{pair}`"))?;
                next.env.push((name.to_string(), set.to_string()));
                i += 2;
            }
            "--run" => {
                let count: usize = value(i + 1)?
                    .parse()
                    .map_err(|_| "--run needs a count".to_string())?;
                let command = args
                    .get(i + 2..i + 2 + count)
                    .filter(|c| !c.is_empty())
                    .ok_or_else(|| {
                        format!("--run {count} needs a program and {count} - 1 arguments")
                    })?;
                let program = program(&command[0], &start, &bin)?;
                let mut next = std::mem::take(&mut next);
                let dir = next.dir.take().unwrap_or_else(|| project.clone());
                results.push(run(&program, &command[1..], &dir, next)?);
                i += 2 + count;
            }
            other => return Err(format!("unknown step `{other}`")),
        }
    }
    Ok(format!("[{}]", results.join(", ")))
}

/// `rel` inside `base`: no absolute paths, no `..`.
fn inside(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let plain = Path::new(rel)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !plain {
        return Err(format!("`{rel}` isn't a relative path without `..`"));
    }
    Ok(base.join(rel))
}

/// The program to start: a path is copied into `bin` first (retrying while it's missing, as
/// when a build is replacing it); a bare name is left for PATH.
fn program(name: &str, start: &Path, bin: &Path) -> Result<PathBuf, String> {
    if !name.contains('/') && !name.contains('\\') {
        return Ok(PathBuf::from(name));
    }
    let given = start.join(name);
    let suffixed = start.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let mut last = String::new();
    for _ in 0..500 {
        let source = if given.is_file() { &given } else { &suffixed };
        let file = source
            .file_name()
            .ok_or_else(|| format!("`{name}` names no file"))?;
        let copy = bin.join(file);
        if copy.exists() {
            return Ok(copy);
        }
        match std::fs::copy(source, &copy) {
            Ok(_) => return Ok(copy),
            Err(e) => {
                let _ = std::fs::remove_file(&copy);
                last = format!("couldn't copy {}: {e}", source.display());
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err(last)
}

/// Reads `from` to its end on a thread; the receiver gets the bytes.
fn collect(mut from: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 8192];
        // A terminal reports an error, not an end, once the program closed it.
        while let Ok(n) = from.read(&mut buffer) {
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&buffer[..n]);
        }
        let _ = send.send(bytes);
    });
    receive
}

/// What a collecting thread read, once given a moment to finish: a process the program started
/// may still hold its end open.
fn collected(from: mpsc::Receiver<Vec<u8>>) -> String {
    let bytes = from
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn run(program: &Path, args: &[String], dir: &Path, next: Next) -> Result<String, String> {
    let Next {
        input,
        terminal,
        env,
        ..
    } = next;
    let mut command = Command::new(program);
    command
        .args(args)
        .envs(env)
        .current_dir(dir)
        .stderr(Stdio::piped());
    let mut typed = None;
    let mut shown = None;
    if terminal {
        let t = terminal::open()?;
        command.stdin(t.program_input).stdout(t.program_output);
        typed = Some(t.input);
        shown = Some(collect(t.output));
    } else {
        let stdin = if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        };
        command.stdin(stdin).stdout(Stdio::piped());
    }
    let started = Instant::now();
    let spawned = command.spawn();
    // The command holds this side's copies of the terminal: they must close for it to end.
    drop(command);
    let mut child = spawned.map_err(|e| format!("couldn't start {}: {e}", program.display()))?;
    let stdout = child.stdout.take().map(collect).or(shown);
    let stderr = child.stderr.take().map(collect);
    if let Some(text) = &input {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        } else if let Some(t) = &mut typed {
            let _ = t.write_all(text.as_bytes());
        }
    }
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < RUN_LIMIT => {
                std::thread::sleep(Duration::from_millis(5))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let ms = started.elapsed().as_millis();
    drop(typed);
    let exit_code = match status.and_then(|s| s.code()) {
        Some(code) => code.to_string(),
        None => "null".to_string(),
    };
    Ok(format!(
        "{{\"exit_code\": {exit_code}, \"stdout\": {}, \"stderr\": {}, \"ms\": {ms}, \"timed_out\": {}}}",
        json(&stdout.map(collected).unwrap_or_default()),
        json(&stderr.map(collected).unwrap_or_default()),
        status.is_none(),
    ))
}

/// `text` as a JSON string.
fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The program's ends of a terminal, and this side's: `input` to type into, `output` to read
/// what it shows.
struct Terminal {
    program_input: std::fs::File,
    program_output: std::fs::File,
    input: std::fs::File,
    output: std::fs::File,
}

/// A pseudo-terminal.
#[cfg(unix)]
mod terminal {
    use std::ffi::CStr;
    use std::fs::{File, OpenOptions};
    use std::os::fd::FromRawFd;
    use std::os::raw::{c_char, c_int};
    use std::os::unix::fs::OpenOptionsExt;

    unsafe extern "C" {
        fn posix_openpt(flags: c_int) -> c_int;
        fn grantpt(fd: c_int) -> c_int;
        fn unlockpt(fd: c_int) -> c_int;
        fn ptsname(fd: c_int) -> *mut c_char;
    }

    const O_RDWR: c_int = 2;
    #[cfg(target_os = "linux")]
    const O_NOCTTY: c_int = 0o400;
    #[cfg(target_os = "macos")]
    const O_NOCTTY: c_int = 0x20000;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    const O_NOCTTY: c_int = 0;

    pub fn open() -> Result<super::Terminal, String> {
        let failed = |what: &str| format!("{what}: {}", std::io::Error::last_os_error());
        // SAFETY: plain libc calls; the descriptor is owned by `master` right away.
        let fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
        if fd < 0 {
            return Err(failed("posix_openpt"));
        }
        let master = unsafe { File::from_raw_fd(fd) };
        if unsafe { grantpt(fd) } != 0 || unsafe { unlockpt(fd) } != 0 {
            return Err(failed("grantpt"));
        }
        let name = unsafe { ptsname(fd) };
        if name.is_null() {
            return Err(failed("ptsname"));
        }
        let path = unsafe { CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned();
        let program_input = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(O_NOCTTY)
            .open(&path)
            .map_err(|e| format!("{path}: {e}"))?;
        let program_output = program_input.try_clone().map_err(|e| e.to_string())?;
        // Clones close on exec; the original doesn't, so the program mustn't get it.
        let input = master.try_clone().map_err(|e| e.to_string())?;
        let output = master.try_clone().map_err(|e| e.to_string())?;
        drop(master);
        Ok(super::Terminal {
            program_input,
            program_output,
            input,
            output,
        })
    }
}

/// Two pipes named as MSYS2 and Cygwin name a terminal's (`\\.\pipe\msys-ID-ptyN-from-master`
/// and `-to-master`), which Rust's standard library, like other runtimes, takes as a terminal.
#[cfg(windows)]
mod terminal {
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::os::windows::io::FromRawHandle;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateNamedPipeW(
            name: *const u16,
            open_mode: u32,
            pipe_mode: u32,
            max_instances: u32,
            out_size: u32,
            in_size: u32,
            timeout: u32,
            security: *mut c_void,
        ) -> *mut c_void;
    }

    const PIPE_ACCESS_DUPLEX: u32 = 3;
    const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;

    /// (this side's end, the program's end).
    fn pipe(name: &str) -> Result<(File, File), String> {
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `wide` is a NUL-terminated name; the handle is owned by a File right away.
        let handle = unsafe {
            CreateNamedPipeW(
                wide.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                0,
                1,
                65536,
                65536,
                0,
                std::ptr::null_mut(),
            )
        };
        if handle as isize == -1 {
            return Err(format!("{name}: {}", std::io::Error::last_os_error()));
        }
        let ours = unsafe { File::from_raw_handle(handle) };
        let theirs = OpenOptions::new()
            .read(true)
            .write(true)
            .open(name)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok((ours, theirs))
    }

    pub fn open() -> Result<super::Terminal, String> {
        let id = format!("{:016x}", {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash(&super::unique(), &mut h);
            std::hash::Hasher::finish(&h)
        });
        let (input, program_input) = pipe(&format!(r"\\.\pipe\msys-{id}-pty0-from-master"))?;
        let (output, program_output) = pipe(&format!(r"\\.\pipe\msys-{id}-pty0-to-master"))?;
        Ok(super::Terminal {
            program_input,
            program_output,
            input,
            output,
        })
    }
}
