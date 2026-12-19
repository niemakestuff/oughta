//! `oughta run`: verdict mapping, execution guarantees and state (G1–G10, G17–G21).

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/run.rs"]
mod helpers;

use helpers::*;

use std::time::{Duration, Instant};

// Only g10_refused_in_a_project_whose_path_isnt_unicode, not built on macOS, uses these.
#[cfg(not(target_os = "macos"))]
use common::lock;
use common::{oughta, read, write};
#[cfg(not(target_os = "macos"))]
use serde_json::Value;

#[test]
fn g09_bounded_resources() {
    // An endless Starlark loop is stopped at the deadline.
    let body =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 300));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!((v.as_str(), r.as_str()), ("ERROR", "timeout"));
    // Command output and print() keep their last 1 MiB.
    let big = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"[Console]::Out.Write('x' * 3000000 + 'END')\"]"
    } else {
        "[\"sh\", \"-c\", \"head -c 3000000 /dev/zero | tr '\\\\0' x; printf END\"]"
    };
    let body = format!(
        "    out = ctx.run_command({big}).value.standard_output\n    print(\"y\" * 2000000)\n    return Verdict.Fail(\"%d %s|%s\" % (len(out), out.endswith(\"END\"), out.splitlines()[0]))"
    );
    let dir = setup("always", &probe_rig("", &body, 30000));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "FAIL");
    let (counts, marker) = r.split_once('|').unwrap();
    let parts: Vec<&str> = counts.split(' ').collect();
    let len: usize = parts[0].parse().unwrap();
    assert_eq!(parts[1], "True", "{r}");
    // The last 1 MiB, under a first line saying how much was dropped.
    assert_eq!(len, 1024 * 1024 + marker.len() + 1, "{r}");
    assert_dropped_marker(marker);
    let printed = read(dir.path(), ".oughta/rigs/x/state/last.output");
    let (marker, rest) = printed.split_once('\n').unwrap();
    assert_dropped_marker(marker);
    assert_eq!(rest.len(), 1024 * 1024, "{marker}");
}

#[test]
fn g07_no_processes_outlive_the_run() {
    let start = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"$p = Start-Process -PassThru -WindowStyle Hidden powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 300'; Set-Content -Path pid.txt -Value $p.Id\"]"
    } else {
        "[\"sh\", \"-c\", \"sleep 300 > /dev/null 2>&1 & echo $! > pid.txt\"]"
    };
    let body = format!("    ctx.run_command({start})\n    return Verdict.Pass");
    // Two PowerShell starts can take over 30 s on a busy CI runner.
    let dir = setup("always", &probe_rig("", &body, 120000));
    let (code, _, r) = verdict_of(dir.path());
    assert_eq!(code, 0, "{r}");
    let pid = read(dir.path(), "pid.txt").trim().to_string();
    assert!(!pid.is_empty());
    std::thread::sleep(Duration::from_millis(300));
    let alive = if cfg!(windows) {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).contains(&pid)
    } else {
        // A zombie is dead too: under `oughta run` on Linux, the killed process waits as a
        // child of the outer oughta (its subreaper) until that run ends.
        let out = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&out.stdout);
        !state.trim().is_empty() && !state.trim().starts_with('Z')
    };
    assert!(!alive, "process {pid} outlived the run");
}

// Only Linux promises this: there oughta is a child subreaper. On macOS a process that leaves its
// group can outlive the run (a known gap); on Windows the Job Object holds it.
#[cfg(target_os = "linux")]
#[test]
fn g07_escaped_descendants_killed_on_linux() {
    // setsid puts sleep in a new session and process group, out of reach of a group kill.
    let body = "    ctx.run_command([\"sh\", \"-c\", \"setsid sleep 300 > /dev/null 2>&1 & echo $! > pid.txt\"])
    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 30000));
    let (code, _, r) = verdict_of(dir.path());
    assert_eq!(code, 0, "{r}");
    let pid = read(dir.path(), "pid.txt").trim().to_string();
    assert!(pid.parse::<u32>().is_ok(), "{pid}");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        !running(&pid),
        "process {pid} left its group and outlived the run"
    );
}

#[test]
fn g10_run_refuses_inside_a_rig_of_the_same_project() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    for cmd in ["run", "drill", "lock"] {
        let out = oughta(dir.path())
            .arg(cmd)
            .env("OUGHTA_IS_RUNNING", dir.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0103"));
    }
    // A load loop is BROKEN.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "load(\"lib/a.star\", \"A\")\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/b.star\", \"B\")\nA = 1\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/b.star",
        "load(\"lib/a.star\", \"A\")\nB = 1\n",
    );
    assert_eq!(common::drift_of(p, "x"), "BROKEN");
}

/// G10 holds in a project whose path isn't valid Unicode, as a Linux folder named in Latin-1
/// is: rigs are told the project's path as it is, not a lossy copy that names no folder. macOS
/// file systems take only Unicode names, so there's no such project there.
#[cfg(not(target_os = "macos"))]
#[test]
fn g10_refused_in_a_project_whose_path_isnt_unicode() {
    #[cfg(windows)]
    let name: std::ffi::OsString =
        std::os::windows::ffi::OsStringExt::from_wide(&[u16::from(b'p'), 0xD800]);
    #[cfg(unix)]
    let name: std::ffi::OsString =
        <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"p\xff").to_os_string();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(name);
    if std::fs::create_dir(&p).is_err() {
        eprintln!("this file system only takes Unicode names; skipped");
        return;
    }
    oughta(&p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    write(
        &p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    // The nested drill must be refused (E0103), whatever its exit code.
    write(
        &p,
        ".oughta/rigs/x/rig.star",
        &probe_rig(
            ", OUGHTA_BIN: str",
            "    r = ctx.run_command([OUGHTA_BIN, \"drill\"])\n    if not r.is_ok:\n        return Verdict.Unknown(r.error.message)\n    if \"E0103\" in r.value.standard_error:\n        return Verdict.Pass\n    return Verdict.Fail(r.value.standard_output + r.value.standard_error)",
            30000,
        ),
    );
    let (code, text) = lock(&p, &["x"]);
    assert_eq!(code, 0, "{text}");
    let out = oughta(&p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_BIN", common::bin())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "PASS", "{v}");
}

#[cfg(unix)]
#[test]
fn g08_interrupt_writes_nothing() {
    let (dir, before) = interrupted_setup();
    let mut child = sleeping_run(dir.path()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(800));
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130));
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}

#[cfg(windows)]
#[test]
fn g08_interrupt_writes_nothing() {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Console::{
        AllocConsole, CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent,
    };
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    // Ctrl-Break goes through a console: without one (as under a service), make one for the run
    // to share. With a console already there, this does nothing.
    unsafe { AllocConsole() };
    let (dir, before) = interrupted_setup();
    let mut child = sleeping_run(dir.path())
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } != 0;
    if !sent {
        let _ = child.kill();
        let _ = child.wait();
    }
    assert!(
        sent,
        "couldn't send Ctrl-Break: {}",
        std::io::Error::last_os_error()
    );
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130));
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}

#[cfg(unix)]
#[test]
fn g08_sigterm_writes_nothing() {
    // SIGTERM, as a CI runner or a supervisor sends it; Ctrl-C is checked by interrupt_message.
    let (dir, before) = interrupted_setup();
    let mut child = sleeping_run(dir.path()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    std::process::Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130));
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}

#[test]
fn g08_interrupt_while_waiting_for_the_project_lock() {
    // A run waiting for the project lock (held here, as `oughta lock` holds it) is interrupted
    // like any other: it stops waiting, writes nothing and exits 130 with E0703.
    let (dir, before) = interrupted_setup();
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(dir.path().join(".oughta/run.lock"))
        .unwrap();
    held.lock().unwrap();
    let mut run = sleeping_run(dir.path());
    run.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        run.creation_flags(CREATE_NEW_PROCESS_GROUP);
        common::ensure_console();
    }
    let mut child = run.spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    assert!(child.try_wait().unwrap().is_none(), "the run didn't wait");
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
        if unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } == 0 {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "couldn't send Ctrl-Break: {}",
                std::io::Error::last_os_error()
            );
        }
    }
    #[cfg(unix)]
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    // Still holding the lock: the run must stop waiting on its own.
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() && started.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    if child.try_wait().unwrap().is_none() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("the run kept waiting for the lock after the interrupt");
    }
    let out = child.wait_with_output().unwrap();
    drop(held);
    assert_eq!(
        out.status.code(),
        Some(130),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "E0703: interrupted; nothing from this run was written\n"
    );
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}
