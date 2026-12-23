use crate::common;
use common::write;
use std::path::Path;
use std::time::{Duration, Instant};

/// Windows: the scripts that start a process appending a line to beat.txt every second, left
/// running after the command that started it.
fn write_heartbeat(p: &Path) {
    if cfg!(windows) {
        write(
            p,
            "beat.cmd",
            "@echo off\r\n:loop\r\necho x>> beat.txt\r\nping -n 2 127.0.0.1 >nul\r\ngoto loop\r\n",
        );
        write(p, "start.cmd", "@start \"\" /b cmd /c beat.cmd\r\n");
    }
}

/// Whether beat.txt still grows: a heartbeat outlived the command.
fn still_beating(p: &Path) -> bool {
    let size = || std::fs::metadata(p.join("beat.txt")).map_or(0, |m| m.len());
    std::thread::sleep(Duration::from_millis(1500));
    let before = size();
    std::thread::sleep(Duration::from_secs(3));
    size() != before
}

#[test]
fn interrupt_ends_a_stuck_rig() {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    // The probe starts a heartbeat, then makes one long built-in call, which reaches no
    // statement, well within its time limit: only the interrupt can end it.
    let start = if cfg!(windows) {
        "[\"./start.cmd\"]"
    } else {
        "[\"sh\", \"-c\", \"while :; do echo x >> beat.txt; sleep 1; done > /dev/null 2>&1 &\"]"
    };
    let dir = common::unlocked(
        "always",
        &format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({start})\n    for _ in range(2000000000):\n        pass\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000)\n"
        ),
    );
    let p = dir.path();
    write_heartbeat(p);
    let (code, out) = common::lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let mut command = std::process::Command::new(common::bin());
    command
        .arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP);
        common::ensure_console();
    }
    let mut child = command.spawn().unwrap();
    let waited = Instant::now();
    while !p.join("beat.txt").exists() && waited.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(50));
    }
    // Into the long call.
    std::thread::sleep(Duration::from_millis(500));
    let interrupted = Instant::now();
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
        if unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } == 0 {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "could not send Ctrl-Break: {}",
                std::io::Error::last_os_error()
            );
        }
    }
    #[cfg(unix)]
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    let Some(status) = child.wait_timeout(Duration::from_secs(30)).unwrap() else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("oughta run was still running 30 s after the interrupt");
    };
    let took = interrupted.elapsed();
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(status.code(), Some(130), "{stderr}");
    assert_eq!(
        stderr,
        "E0703: interrupted; nothing from this run was written\n"
    );
    // The rig was stuck, not stopped at a statement: the command waited out the 5 seconds.
    assert!(
        took >= Duration::from_secs(4) && took < Duration::from_secs(15),
        "{took:?}"
    );
    assert!(p.join("beat.txt").exists(), "the heartbeat never started");
    assert!(
        !still_beating(p),
        "a process the rig started outlived the run"
    );
    let state = p.join(".oughta/rigs/x/state");
    for file in ["last.json", "last.output", "store.json", "history.jsonl"] {
        assert!(!state.join(file).exists(), "{file} was written");
    }
}
