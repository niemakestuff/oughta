//! Helpers of the native tests from tests/drift_behaviors.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, drift_of, lock, oughta, read, sleep_cmd, status_json, write};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, Instant};

pub(crate) const SPEC: &str = "intent: Top.\none:\n  intent: First thing.\n  checked: always\ntwo:\n  intent: Second thing.\n  checked: always\n";

/// A project with `SPEC` (one and two), both with passing rigs, locked.
pub(crate) fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

pub(crate) const CUE_RIG: &str = "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

/// `SPEC` with `one` looked at hourly.
pub(crate) fn hourly_spec() -> String {
    SPEC.replacen("checked: always", "checked: hourly", 1)
}

/// The three ways `one` of `hourly_spec()` can go STALE, with what changed.
pub(crate) fn stale_specs() -> [(String, &'static str); 3] {
    let intent = hourly_spec().replace("First thing.", "First thing, changed.");
    [
        (intent.clone(), "intent"),
        (
            hourly_spec().replace("checked: hourly", "checked: every two hours"),
            "checked",
        ),
        (
            intent.replace("checked: hourly", "checked: every two hours"),
            "intent and checked",
        ),
    ]
}

/// `hourly_spec()` with a cue rig for `one`, locked.
pub(crate) fn hourly_project() -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", &hourly_spec());
    write(p, ".oughta/rigs/one/rig.star", CUE_RIG);
    write(p, ".oughta/rigs/two/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// A project with one ought `x` (`checked: always`) whose rig is `rig`, not locked.
pub(crate) fn project_x(rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    write(
        dir.path(),
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(dir.path(), ".oughta/rigs/x/rig.star", rig);
    dir
}

/// `oughta ARGS`: exit code, stdout and stderr.
pub(crate) fn cmd(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// `oughta run ARGS --format json`: the rows by name.
pub(crate) fn run_rows(p: &Path, args: &[&str]) -> serde_json::Map<String, Value> {
    let (_, out, err) = cmd(p, &[&["run"], args, &["--format", "json"]].concat());
    let v: Value = serde_json::from_str(&out).unwrap_or_else(|_| panic!("no json: {out}{err}"));
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    rows
}

/// `oughta run` as text.
pub(crate) fn run_text(p: &Path) -> String {
    cmd(p, &["run"]).1
}

/// The `oughta status` line of `name`.
pub(crate) fn status_line(p: &Path, args: &[&str], name: &str) -> String {
    let (code, out, err) = cmd(p, &[&["status"], args].concat());
    assert_eq!(code, 0, "{err}");
    out.lines()
        .find(|l| l.split_whitespace().any(|w| w == name))
        .unwrap_or_else(|| panic!("{name} missing:\n{out}"))
        .trim_end()
        .to_string()
}

pub(crate) fn spec_with(from: &str, to: &str) -> String {
    let s = SPEC.replacen(from, to, 1);
    assert_ne!(s, SPEC, "{from} not in the spec");
    s
}

/// A rig whose real probe and drill probe share `judge`; `cases` as Starlark.
pub(crate) fn drill_rig(cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return judge(3)\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

/// A rig whose drill probe runs `command` (a Starlark list); case 1 passes, case 2 fails.
pub(crate) fn drill_command_rig(command: &str) -> String {
    format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    ctx.run_command({command})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"two\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
    )
}

/// Every file under `root` with its bytes and modification time.
pub(crate) fn snapshot(root: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    let mut all = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap() {
            let path = e.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let meta = std::fs::metadata(&path).unwrap();
                all.push((
                    path.display().to_string(),
                    std::fs::read(&path).unwrap(),
                    meta.modified().unwrap(),
                ));
            }
        }
    }
    all.sort();
    all
}

/// Starts `oughta lock` on a rig whose drill case sleeps, interrupts it, and returns its exit
/// code and stderr, or `None` if it couldn't be interrupted here.
#[cfg(unix)]
pub(crate) fn interrupted_lock(p: &Path) -> Option<(i32, String)> {
    let child = std::process::Command::new(common::bin())
        .arg("lock")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    let out = child.wait_with_output().unwrap();
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[cfg(windows)]
pub(crate) fn interrupted_lock(p: &Path) -> Option<(i32, String)> {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    // Ctrl-Break goes through a console: without one (as under a service or a CI runner), make
    // one for the lock to share.
    common::ensure_console();
    let mut child = std::process::Command::new(common::bin())
        .arg("lock")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stderr(std::process::Stdio::piped())
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } != 0;
    if !sent {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let out = child.wait_with_output().unwrap();
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// A history line for `x` as JSON text.
pub(crate) fn hline(
    verdict: &str,
    reason: &str,
    probe_ms: Option<u64>,
    rig: &str,
    read_at: &str,
) -> String {
    json!({
        "verdict": verdict, "reason": reason, "cue_ms": null, "probe_ms": probe_ms,
        "read_at": read_at, "intent_hash": "sha256:i", "checked_hash": "sha256:w",
        "rig_hash": rig,
    })
    .to_string()
        + "\n"
}

pub(crate) fn with_history(lines: &[String]) -> tempfile::TempDir {
    let dir = project_x(PASSING_RIG);
    write(
        dir.path(),
        ".oughta/rigs/x/state/history.jsonl",
        &lines.concat(),
    );
    dir
}
