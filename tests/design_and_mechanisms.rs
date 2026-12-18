//! What the guarantees page, the design notes, the guides and the cookbook say oughta does, each
//! shown directly: the state a reading sees and keeps, what status and history leave alone, the
//! time zone, the rig API's size, one behavior everywhere, and the cookbook recipes' real probes.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use common::{lock, oughta, read, root, rust_files, write};
use serde_json::Value;

/// A fresh project with the oughts `(name, when)` under the abstract `t`, each with its rig.
fn project(oughts: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for (name, when, rig) in oughts {
        spec.push_str(&format!("{name}:\n  intent: {name}.\n  when: {when}\n"));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), rig);
    }
    write(p, "oughts/t.yaml", &spec);
    dir
}

/// The same, locked.
fn locked(oughts: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let dir = project(oughts);
    let (code, out) = lock(dir.path(), &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// `oughta ARGS --format json` with `env`: the exit code and the rows by name.
fn rows(p: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, serde_json::Map<String, Value>) {
    let mut cmd = oughta(p);
    cmd.args(args).args(["--format", "json"]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut map = serde_json::Map::new();
    for row in v["oughts"].as_array().unwrap() {
        map.insert(row["name"].as_str().unwrap().to_string(), row.clone());
    }
    (out.status.code().unwrap(), map)
}

/// The verdict and reason of `name` in one `oughta ARGS --format json`.
fn verdict(p: &Path, name: &str, args: &[&str], env: &[(&str, &str)]) -> (String, String) {
    let (_, rows) = rows(p, args, env);
    let row = &rows[name];
    (
        row["verdict"].as_str().unwrap_or("").to_string(),
        row["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// A rig for `when: always` whose probe is `body` under `def probe(ctx: Context{store})`.
fn probe_rig(store: &str, body: &str) -> String {
    format!(
        "def probe(ctx: Context{store}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// A command that sleeps for 30 seconds, as a Starlark list.
fn sleep_30() -> &'static str {
    if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Seconds 30\"]"
    } else {
        "[\"sleep\", \"30\"]"
    }
}

// ---------------------------------------------------------------------------------------------
// Guarantees: what a reading sees and keeps

#[test]
fn created_context_sees_the_run_start() {
    // x counts its readings in its store, passes only when OUGHTA_X is pass, and writes the
    // marker x.done as it ends. meta waits for that marker (and a second more) before it looks,
    // so x's reading of the same run is over by then.
    let sleep = common::sleep_cmd(1);
    let x = "def probe(ctx: Context[int], OUGHTA_X: str) -> Verdict:\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    ctx.run_command([\"git\", \"config\", \"--file\", \"x.done\", \"a.b\", \"c\"])\n    if OUGHTA_X == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let meta = format!(
        "def probe(ctx: Context) -> Verdict:\n    for i in range(60):\n        if ctx.read_file(\"x.done\").is_ok:\n            break\n        ctx.run_command({sleep})\n    if not ctx.read_file(\"x.done\").is_ok:\n        return Verdict.Unknown(\"x never finished\")\n    ctx.run_command({sleep})\n    c = ctx.create_ctx_for_rig(\"x\")\n    p = c.previous_reading\n    seen = \"none\"\n    if p != None and p.verdict_kind == Verdict.Pass:\n        seen = \"pass\"\n    elif p != None:\n        seen = \"not pass\"\n    return Verdict.Fail(\"%s %s\" % (seen, c.read_store()))\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 120000)\n"
    );
    // x comes first, so with a single worker it is read before meta.
    let dir = locked(&[("x", "always", x), ("meta", "always", &meta)]);
    let p = dir.path();
    let go = |x: &str| {
        let _ = std::fs::remove_file(p.join("x.done"));
        verdict(p, "meta", &["run"], &[("OUGHTA_X", x)]).1
    };
    // Both are read in every run; meta sees x as it was when the run started.
    assert_eq!(go("fail"), "none None");
    assert_eq!(
        go("pass"),
        "not pass 1",
        "the FAIL and store of the run before, not this run's PASS"
    );
    assert_eq!(go("pass"), "pass 2");
}

#[test]
fn cue_and_probe_share_the_store() {
    let rig = "def cue(ctx: Context[list[str]]) -> bool:\n    ctx.write_store((ctx.read_store() or []) + [\"cue\"])\n    return True\n\n\
def probe(ctx: Context[list[str]], OUGHTA_V: str) -> Verdict:\n    seen = \",\".join(ctx.read_store() or [])\n    ctx.write_store((ctx.read_store() or []) + [\"probe\"])\n    if OUGHTA_V == \"unknown\":\n        return Verdict.Unknown(seen)\n    return Verdict.Fail(seen)\n\n\
def main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    let dir = locked(&[("x", "every run", rig)]);
    let p = dir.path();
    let store = || read(p, ".oughta/rigs/x/state/store.json");
    // The probe reads what the cue wrote in the same reading.
    assert_eq!(verdict(p, "x", &["run"], &[("OUGHTA_V", "fail")]).1, "cue");
    // The copy is saved as a whole after the probe.
    let saved: Value = serde_json::from_str(&store()).unwrap();
    assert_eq!(saved["value"], serde_json::json!(["cue", "probe"]));
    // On UNKNOWN, neither the cue's nor the probe's write is kept.
    assert_eq!(
        verdict(p, "x", &["run"], &[("OUGHTA_V", "unknown")]).1,
        "cue,probe,cue"
    );
    let kept: Value = serde_json::from_str(&store()).unwrap();
    assert_eq!(kept["value"], serde_json::json!(["cue", "probe"]));
}

#[test]
fn drill_fallback_keeps_the_store() {
    // No drill probe: oughta drill takes a real reading, which sees and keeps state.
    // It passes when OUGHTA_V is pass, and fails with what it saw otherwise.
    let rig = probe_rig(
        "[int], OUGHTA_V: str = \"fail\"",
        "    before = ctx.read_store()\n    ctx.write_store((before or 0) + 1)\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"%s %s\" % (before, ctx.previous_reading != None))",
    );
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    assert_eq!(verdict(p, "x", &["drill"], &[]).1, "None False");
    assert_eq!(verdict(p, "x", &["drill"], &[]).1, "1 True");
    // A PASS keeps its write too.
    assert_eq!(
        verdict(p, "x", &["drill"], &[("OUGHTA_V", "pass")]).0,
        "PASS"
    );
    assert_eq!(verdict(p, "x", &["drill"], &[]).1, "3 True");
    // A run sees what the drill fallback kept.
    assert_eq!(verdict(p, "x", &["run"], &[]).1, "4 True");
}

#[test]
fn state_written_atomically() {
    // Every reading prints and stores something new, so an overwritten file shows.
    let dir = locked(&[(
        "x",
        "always",
        &probe_rig(
            "[int]",
            "    print(str(ctx.current_time.unix_time_in_ms))\n    ctx.write_store(ctx.current_time.unix_time_in_ms)\n    return Verdict.Pass",
        ),
    )]);
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    let state = p.join(".oughta/rigs/x/state");
    let mut names: Vec<String> = std::fs::read_dir(&state)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            ".lock",
            "history.jsonl",
            "last.json",
            "last.output",
            "store.json"
        ],
        "no temporary file is left"
    );
    // Each file is written as FILE.tmp, then renamed: when that can't be written, the run fails
    // with E0104 and the old FILE stays whole.
    for file in ["last.json", "last.output", "store.json"] {
        let before = read(p, &format!(".oughta/rigs/x/state/{file}"));
        let tmp = state.join(format!("{file}.tmp"));
        std::fs::create_dir(&tmp).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let out = oughta(p).arg("run").output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{file}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.starts_with("E0104") && err.contains(&format!("{file}.tmp")),
            "{file}: {err}"
        );
        assert_eq!(
            read(p, &format!(".oughta/rigs/x/state/{file}")),
            before,
            "{file}"
        );
        std::fs::remove_dir(&tmp).unwrap();
    }
}

#[test]
fn failed_rename_exits_2_naming_the_file() {
    let dir = locked(&[("x", "always", &probe_rig("", "    return Verdict.Pass"))]);
    let p = dir.path();
    // A non-empty folder where last.json goes can't be replaced by a file, on any system.
    let target = p.join(".oughta/rigs/x/state/last.json");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("inside"), "x").unwrap();
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.starts_with("E0104: ") && err.contains("last.json: ") && !err.contains("last.json.tmp"),
        "{err}"
    );
    assert!(target.join("inside").exists(), "last.json stays as it was");
    assert!(!p.join(".oughta/rigs/x/state/last.json.tmp").exists());
}

#[test]
fn unread_ought_makes_parents_unknown() {
    let pass = probe_rig("", "    return Verdict.Pass");
    let fail = probe_rig("", "    return Verdict.Fail(\"no\")");
    let dir = locked(&[("a", "always", &pass), ("b", "always", &pass)]);
    let p = dir.path();
    oughta(p).args(["run", "a"]).assert().success();
    // b is OK but never read: t is UNKNOWN, never PASS.
    let s = common::status_json(p);
    assert_eq!(
        (&s["b"]["drift"], &s["b"]["verdict"]),
        (&"OK".into(), &Value::Null)
    );
    assert_eq!(s["t"]["verdict"], "UNKNOWN");
    let human = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(
        text.lines().next().unwrap().starts_with("? UNKNOWN  t"),
        "{text}"
    );
    // A worse sibling still wins.
    write(p, ".oughta/rigs/a/rig.star", &fail);
    lock(p, &[]);
    oughta(p).args(["run", "a"]).assert().code(1);
    assert_eq!(common::status_json(p)["t"]["verdict"], "FAIL");
    // Once every one is read and passes, t passes.
    write(p, ".oughta/rigs/a/rig.star", &pass);
    lock(p, &[]);
    oughta(p).arg("run").assert().success();
    assert_eq!(common::status_json(p)["t"]["verdict"], "PASS");
}

// ---------------------------------------------------------------------------------------------
// Meta-oughts: read-only commands take no locks

#[test]
fn status_and_history_take_no_locks() {
    let dir = locked(&[("x", "always", &probe_rig("", "    return Verdict.Pass"))]);
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    // Hold the project lock as oughta lock does, and x's ought lock as a run reading it does.
    let run_lock = std::fs::File::options()
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    run_lock.lock().unwrap();
    let ought_lock = std::fs::File::options()
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.lock"))
        .unwrap();
    ought_lock.lock().unwrap();
    let held = oughta(p).arg("lock").output().unwrap();
    assert!(
        String::from_utf8_lossy(&held.stderr).starts_with("E0701"),
        "the project lock is held"
    );
    for args in [
        &["status"][..],
        &["status", "--format", "json"],
        &["status", "x", "-v"],
        &["history"],
        &["history", "--format", "json"],
        &["history", "--stats"],
    ] {
        let out = oughta(p)
            .args(args)
            .timeout(Duration::from_secs(30))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?} waited or failed");
        assert!(!out.stdout.is_empty(), "{args:?}");
    }
    drop((run_lock, ought_lock));
}

// ---------------------------------------------------------------------------------------------
// Cookbook: what recipes rely on

#[test]
fn current_time_follows_tz() {
    let rig = probe_rig(
        "",
        "    t = ctx.current_time\n    return Verdict.Fail(\"%d %d %s\" % (t.unix_time_in_ms, t.hour_of_day, t.date_iso))",
    );
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    for (tz, offset_h) in [("UTC", 0), ("Asia/Tokyo", 9), ("UTC-9", 9), ("UTC+5", -5)] {
        let reason = verdict(p, "x", &["run"], &[("TZ", tz)]).1;
        let parts: Vec<&str> = reason.split(' ').collect();
        let ms: i64 = parts[0].parse().unwrap();
        let local = jiff::Timestamp::from_millisecond(ms).unwrap()
            + jiff::SignedDuration::from_hours(offset_h);
        let utc = local.to_zoned_datetime(jiff::tz::TimeZone::UTC);
        assert_eq!(
            (parts[1], parts[2]),
            (
                utc.hour().to_string().as_str(),
                utc.date().to_string().as_str()
            ),
            "TZ={tz}"
        );
    }
}

#[test]
fn json_decode_invalid_is_error() {
    let rig = probe_rig(
        "",
        "    v = json.decode(\"<html>503 Service Unavailable</html>\")\n    return Verdict.Fail(\"decoded %s\" % v)",
    );
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    let (code, rows) = rows(p, &["run"], &[]);
    assert_eq!(code, 1);
    assert_eq!(rows["x"]["verdict"], "ERROR", "{}", rows["x"]);
    let reason = rows["x"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("rig.star:2") && !reason.contains("decoded"),
        "{reason}"
    );
}

#[test]
fn run_command_as_verdict_timeout_is_unknown() {
    let rig = probe_rig(
        "",
        &format!(
            "    return ctx.run_command_as_verdict({}, timeout_in_ms = 500)",
            sleep_30()
        ),
    );
    let dir = locked(&[("x", "always", &rig)]);
    let started = std::time::Instant::now();
    let (v, reason) = verdict(dir.path(), "x", &["run"], &[]);
    assert_eq!(v, "UNKNOWN", "{reason}");
    let program = if cfg!(windows) { "powershell" } else { "sleep" };
    assert_eq!(reason, format!("`{program}` didn't finish within 500 ms"));
    assert!(started.elapsed() < Duration::from_secs(20));
}

/// Copies `from` into `to`, leaving out build output (`target/`).
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if entry.file_name() != "target" {
                copy_dir(&entry.path(), &dest);
            }
        } else {
            std::fs::copy(entry.path(), &dest).unwrap();
        }
    }
}

/// A fresh copy of the cookbook recipe `name`.
fn recipe(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join(name);
    copy_dir(&root().join("examples/cookbook").join(name), &to);
    (dir, to)
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Makes `dir` a git repository with everything in it committed.
fn commit_all(dir: &Path) {
    git(dir, &["init", "-q"]);
    git(dir, &["config", "core.autocrlf", "false"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "recipe"]);
}

/// `oughta run ARGS` in a recipe: (exit code, stdout).
fn run_recipe(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(dir).arg("run").args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn cookbook_real_probes_pass() {
    // invoking: `oughta run` reads README.md.
    let (_d, r) = recipe("invoking");
    let (code, out) = run_recipe(&r, &[]);
    assert_eq!(code, 0, "{out}");
    // The cues of manual_check and meta_ought call git, which can take over their 1s limit on
    // a loaded machine; this checks the probes.
    // manual_check: passes on a committed checkout, and fails as its page shows once the code
    // changes in a later commit.
    let (_d, r) = recipe("manual_check");
    commit_all(&r);
    let (code, out) = run_recipe(&r, &["--skip-cue", "-v"]);
    assert_eq!(code, 0, "{out}");
    let steps = r.join("src/onboarding/steps.txt");
    let text = std::fs::read_to_string(&steps).unwrap();
    std::fs::write(&steps, text + "a new step\n").unwrap();
    git(&r, &["commit", "-q", "-a", "-m", "change the flow"]);
    let (code, out) = run_recipe(&r, &["--skip-cue", "-v"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("src/onboarding changed after Ana Silva signed off on 2026-12-01: a person needs to review it again"),
        "{out}"
    );
    // meta_ought: the target passes, and its probe fails on the mutated copy.
    let (_d, r) = recipe("meta_ought");
    commit_all(&r);
    let (code, out) = run_recipe(&r, &["--skip-cue", "-v"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ PASS     debug_check_can_fail"), "{out}");
    // native_tests and rust_code: cargo builds and runs the tests.
    let (_d, r) = recipe("native_tests");
    let (code, out) = run_recipe(&r, &["-v"]);
    assert_eq!(code, 0, "{out}");
    let (_d, r) = recipe("rust_code");
    let (code, out) = run_recipe(&r, &["refund_window", "--skip-cue", "-v"]);
    assert_eq!(code, 0, "{out}");
}

// ---------------------------------------------------------------------------------------------
// Working with agents: what isn't hashed

#[test]
fn audit_logs_and_state_not_in_rig_hash() {
    let dir = locked(&[(
        "x",
        "always",
        &probe_rig("[int]", "    ctx.write_store(1)\n    return Verdict.Pass"),
    )]);
    let p = dir.path();
    let before = read(p, ".oughta/oughta.lock");
    // Readings write state/, and audit logs come and go.
    oughta(p).arg("run").assert().success();
    for name in ["20261102T031500Z-m81q.yaml", "20261217T084700Z-k3f9.yaml"] {
        std::fs::copy(
            root().join("tests/fixtures/audits").join(name),
            p.join(".oughta/audits").join(name),
        )
        .unwrap();
    }
    write(p, ".oughta/rigs/x/state/notes.txt", "scratch\n");
    assert_eq!(common::drift_of(p, "x"), "OK");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("Nothing to lock"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    // Deleting them changes nothing either.
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    std::fs::remove_file(p.join(".oughta/audits/20261217T084700Z-k3f9.yaml")).unwrap();
    assert_eq!(common::drift_of(p, "x"), "OK");
    oughta(p).arg("run").assert().success();
}

// ---------------------------------------------------------------------------------------------
// Principles: one behavior everywhere

/// `(file, line)` of every line in src/ containing one of `needles`, file relative to src/.
fn src_lines(needles: &[&str]) -> Vec<(String, String)> {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    files.sort();
    let mut found = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root().join("src"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        for line in std::fs::read_to_string(&f).unwrap().lines() {
            if needles.iter().any(|n| line.contains(n)) {
                found.push((rel.clone(), line.trim().to_string()));
            }
        }
    }
    found
}

#[test]
fn no_ci_mode() {
    // src/ reads OUGHTA_IS_RUNNING, the variables a rig declares, and the ones it passes on to
    // commands: nothing that could tell CI from a laptop.
    let reads = src_lines(&["env::var", "var_os(", "vars_os("]);
    let files: Vec<&str> = reads.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(
        files,
        ["command.rs", "project.rs", "rig/mod.rs"],
        "{reads:?}"
    );
    assert!(reads[1].1.contains("IS_RUNNING_VAR"), "{reads:?}");
    assert!(reads[2].1.contains("std::env::var(name)"), "{reads:?}");
    // And CI variables change nothing.
    let rig = probe_rig("", "    return Verdict.Fail(\"same\")");
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    let plain = verdict(p, "x", &["run"], &[]);
    let (code, rows) = rows(
        p,
        &["run"],
        &[
            ("CI", "true"),
            ("GITHUB_ACTIONS", "true"),
            ("TF_BUILD", "True"),
        ],
    );
    assert_eq!(code, 1);
    assert_eq!(
        (
            rows["x"]["verdict"].as_str().unwrap(),
            rows["x"]["reason"].as_str().unwrap()
        ),
        (plain.0.as_str(), plain.1.as_str())
    );
}

#[test]
fn one_warning() {
    let warnings = src_lines(&["\"warning"]);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].0, "state.rs");
    assert!(
        warnings[0].1.contains("skipped unreadable line"),
        "{warnings:?}"
    );
    // Outside tests and comments, src/ writes to its own standard error in three places: the error
    // printer in main.rs (an interrupt, any other error) and that warning. "warning" appears in
    // no other line, in any case.
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    files.sort();
    let mut writes = Vec::new();
    let mut mentions = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root().join("src"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
        let code = text.split("#[cfg(test)]\nmod tests").next().unwrap();
        for line in code.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            if ["eprint", "stderr()", "Stderr"]
                .iter()
                .any(|s| line.contains(s))
            {
                writes.push(format!("{rel}: {line}"));
            }
            if line.to_lowercase().contains("warning") {
                mentions.push(format!("{rel}: {line}"));
            }
        }
    }
    assert_eq!(
        writes,
        [
            "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", error::Error::Interrupted);",
            "main.rs: let _ = writeln!(anstream::stderr(), \"{error}\");",
            "state.rs: Err(_) => eprintln!(",
        ],
    );
    assert_eq!(mentions.len(), 1, "{mentions:?}");
    assert!(
        mentions[0].starts_with("state.rs: \"warning: skipped unreadable line"),
        "{mentions:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// The previous build tests the next

fn release_tags() -> Vec<String> {
    let out = Command::new("git")
        .args(["tag", "--list", "v*"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn ci_self_hosting_stage() {
    let ci = std::fs::read_to_string(root().join(".github/workflows/ci.yml"))
        .unwrap()
        .replace("\r\n", "\n");
    // The lines that run oughta on its own oughts: drill tool, run tool and run canary.
    let oughta_steps: Vec<&str> = ci
        .lines()
        .map(str::trim)
        .filter(|l| {
            ["drill tool", "run tool", "run canary"]
                .iter()
                .any(|s| l.contains(s))
        })
        .filter(|l| !l.starts_with("- name:"))
        .collect();
    assert_eq!(oughta_steps.len(), 3, "{oughta_steps:?}");
    if release_tags().is_empty() {
        // Stage 1: the build under test reads its own oughts.
        for step in &oughta_steps {
            assert!(step.contains("cargo run -q -- "), "{step}");
        }
        assert!(!ci.contains("cargo install --git"));
    } else {
        // Stage 2: a release build, installed outside the project, reads them.
        assert!(
            ci.contains("cargo install --git")
                && ci.contains("--tag v")
                && ci.contains("--locked --root"),
            "{ci}"
        );
        for step in &oughta_steps {
            assert!(!step.contains("cargo run"), "{step}");
        }
    }
}
