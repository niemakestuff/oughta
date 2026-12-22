// Only the Windows half of g08_interrupt_while_waiting_for_the_run_guard uses it.
#[cfg(windows)]
use crate::common;
use crate::helpers::run::*;
use std::time::{Duration, Instant};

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
fn g08_interrupt_while_waiting_for_the_run_guard() {
    // A run waiting for the run guard (held here, as `oughta lock` holds it) is interrupted
    // like any other: it stops waiting, writes nothing and exits 130 with E0703.
    let (dir, before) = interrupted_setup();
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(dir.path().join(".oughta/run.guard"))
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
    // Still holding the run guard: the run must stop waiting on its own.
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() && started.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    if child.try_wait().unwrap().is_none() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("the run kept waiting for the run guard after the interrupt");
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
