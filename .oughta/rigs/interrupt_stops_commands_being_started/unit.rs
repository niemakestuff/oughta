use super::unit_helpers::*;
use super::*;
use std::time::Instant;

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
            "command::interrupt_stops_commands_being_started::start_while_interrupted",
            "--exact",
            "--ignored",
            "--quiet",
            "--test-threads=1",
        ])
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}
