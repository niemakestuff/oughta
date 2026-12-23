use crate::common;
use crate::helpers::rig_runtime::*;
use common::write;

#[test]
fn rig_typecheck_memory_bounded() {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", ENDLESS_TYPECHECK);
    let mut child = std::process::Command::new(common::bin())
        .args(["lock", "x"])
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Without the guard oughta would use memory until the machine runs out: stop it here.
    let Some(status) = child
        .wait_timeout(std::time::Duration::from_secs(30))
        .unwrap()
    else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("oughta lock was still running after 30 s");
    };
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("E0421"), "{stderr}");
    assert!(stderr.contains("`x`"), "names the ought: {stderr}");
    assert!(
        !p.join(".oughta/oughta.lock").exists(),
        "nothing is written"
    );
}

/// A probe that starts a heartbeat (`HEARTBEAT`), then makes one long built-in call, which
/// reaches no statement, with `timeout_in_ms` as given.
fn stuck_rig(timeout_ms: u64) -> String {
    let start = if cfg!(windows) {
        "[\"./start.cmd\"]"
    } else {
        "[\"sh\", \"-c\", \"while :; do echo x >> beat.txt; sleep 1; done > /dev/null 2>&1 &\"]"
    };
    format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({start})\n    for _ in range(2000000000):\n        pass\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = {timeout_ms})\n"
    )
}

/// Windows: the scripts that start a process appending a line to beat.txt every second, left
/// running after the command that started it.
fn write_heartbeat(p: &std::path::Path) {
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
fn still_beating(p: &std::path::Path) -> bool {
    let size = || std::fs::metadata(p.join("beat.txt")).map_or(0, |m| m.len());
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let before = size();
    std::thread::sleep(std::time::Duration::from_secs(3));
    size() != before
}

/// `oughta run` in `p`, stopped by the test after 60 seconds: its exit code and standard error.
fn run_stopped(p: &std::path::Path) -> (Option<i32>, String) {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    let mut child = std::process::Command::new(common::bin())
        .args(["run", "--format", "json"])
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let Some(status) = child
        .wait_timeout(std::time::Duration::from_secs(60))
        .unwrap()
    else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("oughta run was still running after 60 s");
    };
    let out = child.wait_with_output().unwrap();
    (
        status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The state files of `oughts` that exist: readings, stores and history.
fn readings(p: &std::path::Path, oughts: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for ought in oughts {
        for file in ["last.json", "last.output", "store.json", "history.jsonl"] {
            let path = format!(".oughta/rigs/{ought}/state/{file}");
            if p.join(&path).exists() {
                found.push(path);
            }
        }
    }
    found
}

#[test]
fn rig_stuck_in_a_reading_stops_the_run() {
    // One long built-in call while the probe runs, with another ought that passes: E0421 names
    // the stuck one, the heartbeat its rig started is killed, and neither ought gets a reading.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\na:\n  intent: A.\n  checked: always\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/a/rig.star", common::PASSING_RIG);
    write(p, ".oughta/rigs/x/rig.star", &stuck_rig(3000));
    write_heartbeat(p);
    let (code, out) = common::lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let (code, stderr) = run_stopped(p);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(stderr.contains("E0421: `x`: its rig"), "{stderr}");
    assert!(p.join("beat.txt").exists(), "the heartbeat never started");
    assert!(
        !still_beating(p),
        "a process the rig started outlived the run"
    );
    assert_eq!(readings(p, &["a", "x"]), Vec::<String>::new());
}

#[test]
fn shared_fixture_stuck_stops_the_run() {
    // A shared fixture's function stuck the same way: E0421 names the fixture, with `oughta lock`
    // as the fix.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/shared/stuck.star",
        "def create(ctx: SharedFixtureContext) -> int:\n    for _ in range(2000000000):\n        pass\n    return 1\n\nSTUCK = SharedFixture(create, timeout_in_ms = 300)\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "load(\"shared:stuck.star\", \"STUCK\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    ctx.use_shared_fixture(STUCK)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 60000)\n",
    );
    let (code, out) = common::lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let (code, stderr) = run_stopped(p);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(stderr.contains("E0421: the shared fixture"), "{stderr}");
    assert!(stderr.contains("STUCK"), "names the fixture: {stderr}");
    assert!(stderr.trim_end().ends_with("run `oughta lock`"), "{stderr}");
    assert_eq!(readings(p, &["x"]), Vec::<String>::new());
}
