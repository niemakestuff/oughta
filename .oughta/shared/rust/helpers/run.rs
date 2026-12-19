//! Helpers of the native tests from tests/run.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{lock, oughta, read, sleep_cmd, write};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

/// A project with one ought `x` (`when` as given) whose rig is `rig`, locked.
pub(crate) fn setup(when: &str, rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        &format!("intent: t\nx:\n  intent: X.\n  when: {when}\n"),
    );
    write(p, ".oughta/rigs/x/rig.star", rig);
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// A rig whose probe has `body` (indented by four spaces already) and `timeout_in_ms`.
pub(crate) fn probe_rig(params: &str, body: &str, timeout_ms: u64) -> String {
    format!(
        "def probe(ctx: ProbeContext{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = {timeout_ms})\n"
    )
}

/// `oughta run ARGS --format json`: exit code and the rows by name.
pub(crate) fn run(p: &Path, args: &[&str]) -> (i32, serde_json::Map<String, Value>) {
    let out = oughta(p)
        .arg("run")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let code = out.status.code().unwrap_or(-1);
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    (code, rows)
}

pub(crate) fn verdict_of(p: &Path) -> (i32, String, String) {
    let (code, rows) = run(p, &[]);
    let x = &rows["x"];
    (
        code,
        x["verdict"].as_str().unwrap_or("").to_string(),
        x["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// A probe's command output and print() over 1 MiB keep their last 1 MiB, under a first line
/// saying how much was dropped.
pub(crate) fn assert_output_keeps_the_last_mib() {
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

/// `[oughta: N earlier bytes dropped]`, N a number.
pub(crate) fn assert_dropped_marker(line: &str) {
    let n = line
        .strip_prefix("[oughta: ")
        .and_then(|l| l.strip_suffix(" earlier bytes dropped]"))
        .unwrap_or_else(|| panic!("{line}"));
    assert!(n.parse::<u64>().is_ok_and(|n| n > 0), "{line}");
}

/// Whether process `pid` is running (a zombie is dead too).
#[cfg(target_os = "linux")]
pub(crate) fn running(pid: &str) -> bool {
    let out = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", pid])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&out.stdout);
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

/// A Starlark call that appends a line to `path` (relative to the project root).
pub(crate) fn touch(path: &str) -> String {
    if cfg!(windows) {
        let path = path.replace('/', "\\\\");
        format!("ctx.run_command([\"cmd\", \"/c\", \"echo x>> {path}\"])")
    } else {
        format!("ctx.run_command([\"sh\", \"-c\", \"echo x >> {path}\"])")
    }
}

pub(crate) const COUNTER_CUE: &str = "def cue(ctx: CueContext[int]) -> bool:\n    n = ctx.read_store()\n    ctx.write_store((n or 0) + 1)\n    return n == None or n % 2 == 0\n";

pub(crate) trait SpawnHandle {
    fn spawn_handle(self) -> std::thread::JoinHandle<i32>;
}

impl SpawnHandle for &mut assert_cmd::Command {
    fn spawn_handle(self) -> std::thread::JoinHandle<i32> {
        let mut cmd = std::mem::replace(self, assert_cmd::Command::new("true"));
        std::thread::spawn(move || cmd.output().unwrap().status.code().unwrap())
    }
}

/// Starlark, indented by `indent`, that waits up to a minute for the file `name` (an expression)
/// to exist, checking every second.
pub(crate) fn wait_for(name: &str, indent: &str) -> String {
    format!(
        "{indent}for i in range(60):\n{indent}    if ctx.read_file({name}).is_ok:\n{indent}        break\n{indent}    ctx.run_command({})\n",
        sleep_cmd(1)
    )
}

/// x counts its readings in its store and fails; `look`'s probe, after `wait` (Starlark,
/// indented), reports what a context created for `other` saw: `fail N` after x's N-th reading.
pub(crate) fn counting_and_looking(wait: &str, other: &str) -> (String, String) {
    let x = probe_rig(
        "[int]",
        "    ctx.write_store((ctx.read_store() or 0) + 1)\n    return Verdict.Fail(\"x fails\")",
        30000,
    );
    let look = probe_rig(
        "",
        &format!(
            "{wait}    o = ctx.create_context_for_rig(\"{other}\")\n    p = o.previous_reading\n    seen = \"none\" if p == None else (\"fail\" if p.verdict_kind == Verdict.Fail else \"other\")\n    return Verdict.Fail(\"%s %s\" % (seen, o.read_store()))"
        ),
        120000,
    );
    (x, look)
}

/// Starlark that writes the marker file `NAME.done` for the ought it runs for.
pub(crate) fn touch_marker() -> String {
    "ctx.run_command([\"git\", \"config\", \"--file\", ctx.ought_name + \".done\", \"a.b\", \"c\"])"
        .to_string()
}

/// A locked project whose ought x was read once, with a cue and a probe that write the store and
/// a probe that sleeps for 30 seconds when OUGHTA_SLEEP is yes; and its state files after that
/// reading.
pub(crate) fn interrupted_setup() -> (tempfile::TempDir, Vec<Option<String>>) {
    let rig = format!(
        "def cue(ctx: CueContext[int]) -> bool:\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    return True\n\ndef probe(ctx: ProbeContext[int], OUGHTA_SLEEP: str = \"no\") -> Verdict:\n    ctx.write_store((ctx.read_store() or 0) + 10)\n    if OUGHTA_SLEEP == \"yes\":\n        ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe, timeout_in_ms = 60000)\n",
        sleep_cmd(30)
    );
    let dir = setup("every run", &rig);
    assert_eq!(run(dir.path(), &[]).0, 0);
    let state = state_files(dir.path());
    assert!(state.iter().all(Option::is_some), "{state:?}");
    (dir, state)
}

/// x's last.json, last.output, store.json and history.jsonl, where they exist.
pub(crate) fn state_files(p: &Path) -> Vec<Option<String>> {
    ["last.json", "last.output", "store.json", "history.jsonl"]
        .iter()
        .map(|f| std::fs::read_to_string(p.join(".oughta/rigs/x/state").join(f)).ok())
        .collect()
}

/// `oughta run` in `p`, with x's probe sleeping, as a child to interrupt.
pub(crate) fn sleeping_run(p: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(common::bin());
    cmd.arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("OUGHTA_SLEEP", "yes");
    cmd
}
