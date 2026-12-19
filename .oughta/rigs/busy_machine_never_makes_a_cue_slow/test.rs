use crate::common;
use common::{lock, oughta, setup, sleep_cmd, write};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

/// Pure Starlark that runs until the cue's deadline stops it.
const SPIN: &str = "    n = 0\n    for i in range(1000000000):\n        n += i\n";

/// A command that creates `file` in the project root, as a Starlark list.
fn touch(file: &str) -> String {
    if cfg!(windows) {
        format!("[\"cmd\", \"/c\", \"echo x> {file}\"]")
    } else {
        format!("[\"sh\", \"-c\", \"echo x > {file}\"]")
    }
}

/// `oughta run --format json`: the exit code and the rows by name.
fn run(p: &Path) -> (i32, serde_json::Map<String, Value>) {
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("no json: {}", String::from_utf8_lossy(&out.stderr)));
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    (out.status.code().unwrap_or(-1), rows)
}

#[test]
fn slow_first_cue_runs_again_after_the_rest() {
    // x's cue is slow only while x_marker is missing, and writes its store first. y's probe takes
    // 2 seconds, then creates y_done: x's second try must come after it, and without the store
    // write of the first try.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: hourly\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "def due(ctx: CueContext[str]) -> bool:\n    if ctx.read_file(\"x_marker\").is_ok:\n        return True\n    ctx.write_store(\"first try\")\n    ctx.run_command({})\n{SPIN}    return n > 0\n\ndef probe(ctx: ProbeContext[str]) -> Verdict:\n    if ctx.read_store() != None:\n        return Verdict.Fail(\"the first try's store write was kept\")\n    if not ctx.read_file(\"y_done\").is_ok:\n        return Verdict.Fail(\"the second try ran before y's probe finished\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n",
            touch("x_marker")
        ),
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        &format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({})\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
            sleep_cmd(2),
            touch("y_done")
        ),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let (code, rows) = run(p);
    let x = &rows["x"];
    assert_eq!(
        (x["verdict"].as_str(), x["reason"].as_str()),
        (Some("PASS"), Some("")),
        "{x}"
    );
    assert_eq!(rows["y"]["verdict"], "PASS", "{}", rows["y"]);
    assert_eq!(code, 0);
    // The time shown is the second try's.
    let cue_ms = x["cue_ms"].as_u64().unwrap();
    assert!(cue_ms < 1000, "{x}");
}

#[test]
fn cue_slow_twice_gives_e0420() {
    let dir = setup(
        "hourly",
        &format!(
            "def due(ctx: CueContext) -> bool:\n{SPIN}    return n > 0\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n"
        ),
    );
    let start = Instant::now();
    let (code, rows) = run(dir.path());
    let took = start.elapsed();
    let x = &rows["x"];
    assert_eq!(code, 1, "{x}");
    assert_eq!(x["verdict"], "ERROR", "{x}");
    assert!(
        x["reason"]
            .as_str()
            .unwrap()
            .starts_with("E0420: the cue for x took over 1s"),
        "{x}"
    );
    let cue_ms = x["cue_ms"].as_u64().unwrap();
    assert!((1000..2000).contains(&cue_ms), "{x}");
    assert!(took >= Duration::from_secs(2), "tried once: {took:?}");
}

#[test]
fn fast_cue_runs_once() {
    // The cue is fast the first time and creates a marker; a second try would be slow.
    let dir = setup(
        "hourly",
        &format!(
            "def due(ctx: CueContext) -> bool:\n    if ctx.read_file(\"marker\").is_ok:\n{}        return n > 0\n    ctx.run_command({})\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n",
            SPIN.replace("    ", "        "),
            touch("marker")
        ),
    );
    let (code, rows) = run(dir.path());
    assert_eq!(rows["x"]["verdict"], "PASS", "{}", rows["x"]);
    assert_eq!(code, 0);
}
