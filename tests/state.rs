//! State and history: what's kept per ought, parallel runs and timing.

mod common;

use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use common::{PASSING_RIG, human, json, lock, oughta, read, write};
use serde_json::Value;

fn json_file(p: &Path, rel: &str) -> Value {
    serde_json::from_str(&read(p, rel)).unwrap()
}

fn history(p: &Path) -> Vec<Value> {
    read(p, ".oughta/rigs/x/state/history.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// A command that sleeps for `secs` seconds, as a Starlark expression.
fn sleep_cmd(secs: &str) -> String {
    if cfg!(windows) {
        // ping, not PowerShell, which can take seconds to start: N echoes take N - 1 seconds.
        format!("[\"ping\", \"-n\", str(int({secs}) + 1), \"127.0.0.1\"]")
    } else {
        format!("[\"sleep\", {secs}]")
    }
}

/// A project with one ought `x` (`when` as given) whose rig is `rig`, locked.
fn one(when: &str, rig: &str) -> tempfile::TempDir {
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

/// The lock entry of `x`: intent, when and rig hash.
fn lock_entry(p: &Path) -> [String; 3] {
    let text = read(p, ".oughta/oughta.lock");
    let field = |key: &str| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix(&format!("{key}: ")))
            .unwrap_or_else(|| panic!("no {key}: {text}"))
            .trim_matches('"')
            .to_string()
    };
    [field("intent_hash"), field("when_hash"), field("rig_hash")]
}

/// The cue fires when `OUGHTA_FIRE` is `yes` and counts its runs in the store; the probe
/// prints and passes when `OUGHTA_V` is `pass`.
const RIG: &str = "def cue(ctx: Context[int], OUGHTA_FIRE: str = \"\") -> bool:\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: Context[int], OUGHTA_V: str = \"pass\") -> Verdict:\n    print(\"looked at the subject\")\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"the subject is wrong\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

fn run_with(p: &Path, fire: &str, verdict: &str) -> i32 {
    oughta(p)
        .arg("run")
        .env("OUGHTA_FIRE", fire)
        .env("OUGHTA_V", verdict)
        .output()
        .unwrap()
        .status
        .code()
        .unwrap()
}

#[test]
fn state_lives_in_its_rig_folder() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let mut files: Vec<String> = std::fs::read_dir(p.join(".oughta/rigs/x/state"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            ".lock",
            "history.jsonl",
            "last.json",
            "last.output",
            "store.json"
        ]
    );
    let mut rig_folder: Vec<String> = std::fs::read_dir(p.join(".oughta/rigs/x"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    rig_folder.sort();
    assert_eq!(rig_folder, ["rig.star", "state"]);
    let mut dot: Vec<String> = std::fs::read_dir(p.join(".oughta"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    dot.sort();
    assert_eq!(
        dot,
        [
            ".gitignore",
            "audits",
            "oughta.lock",
            "rigs",
            "run.lock",
            "shared"
        ]
    );
    // Safe to delete: the ought just has no previous verdict.
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    let (code, s) = json(p, &["status"]);
    assert_eq!(code, 0);
    assert_eq!(s["oughts"][1]["verdict"], Value::Null, "{s}");
    assert_eq!(run_with(p, "no", "pass"), 1);
}

#[test]
fn last_json_records_the_last_reading() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    let keys: Vec<&str> = last
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "verdict",
            "reason",
            "read_at",
            "last_passed_at",
            "last_cue_ms",
            "intent_hash",
            "when_hash",
            "rig_hash"
        ]
    );
    assert_eq!(
        (&last["verdict"], &last["reason"]),
        (&Value::from("PASS"), &Value::from(""))
    );
    let read_at = last["read_at"].as_str().unwrap().to_string();
    assert!(read_at.parse::<jiff::Timestamp>().is_ok(), "{read_at}");
    assert_eq!(last["last_passed_at"], read_at.as_str());
    assert!(last["last_cue_ms"].is_u64(), "{last}");
    let taken_under = ["intent_hash", "when_hash", "rig_hash"].map(|k| last[k].as_str().unwrap());
    assert_eq!(taken_under, lock_entry(p).each_ref().map(|h| h.as_str()));
    assert_eq!(
        read(p, ".oughta/rigs/x/state/last.output"),
        "looked at the subject\n"
    );
    // A failure keeps the time of the last pass.
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    assert_eq!(
        (&last["verdict"], &last["reason"]),
        (&Value::from("FAIL"), &Value::from("the subject is wrong"))
    );
    assert_ne!(last["read_at"], read_at.as_str());
    assert_eq!(last["last_passed_at"], read_at.as_str());
    // Passes under other hashes don't count.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!("{RIG}# a new version\n"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    assert_eq!(last["last_passed_at"], Value::Null, "{last}");
    assert_eq!(last["rig_hash"], lock_entry(p)[2].as_str());
}

#[test]
fn history_records_only_readings() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let lines = history(p);
    assert_eq!(lines.len(), 1);
    let keys: Vec<&str> = lines[0]
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "verdict",
            "reason",
            "cue_ms",
            "probe_ms",
            "read_at",
            "intent_hash",
            "when_hash",
            "rig_hash"
        ]
    );
    assert_eq!(lines[0]["verdict"], "FAIL");
    assert!(
        lines[0]["cue_ms"].is_u64() && lines[0]["probe_ms"].is_u64(),
        "{}",
        lines[0]
    );
    // A cue that says no isn't a reading: no history line, same read_at, but the cue time and
    // the store are kept.
    let path = p.join(".oughta/rigs/x/state/last.json");
    let mut last = json_file(p, ".oughta/rigs/x/state/last.json");
    last["last_cue_ms"] = Value::from(999_999);
    std::fs::write(&path, serde_json::to_string(&last).unwrap()).unwrap();
    let store_before = read(p, ".oughta/rigs/x/state/store.json");
    assert_eq!(run_with(p, "no", "pass"), 1);
    assert_eq!(history(p).len(), 1);
    let after = json_file(p, ".oughta/rigs/x/state/last.json");
    assert_eq!(after["read_at"], last["read_at"]);
    assert_eq!(after["verdict"], "FAIL");
    assert!(after["last_cue_ms"].as_u64().unwrap() < 999_999, "{after}");
    assert_ne!(read(p, ".oughta/rigs/x/state/store.json"), store_before);
    // A reading with --skip-cue has no cue time.
    assert_eq!(human(p, &["run", "--skip-cue"]).0, 0);
    let lines = history(p);
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (&lines[1]["verdict"], &lines[1]["cue_ms"]),
        (&Value::from("PASS"), &Value::Null)
    );
}

#[test]
fn previous_verdict_needs_matching_hashes() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    let verdict = |p: &Path| json(p, &["status"]).1["oughts"][1]["verdict"].clone();
    // What changes: the file, and the text replaced in it.
    let changes = [
        ("intent", "oughts/t.yaml", "X.", "X, reworded."),
        ("when", "oughts/t.yaml", "when asked", "when told"),
        (
            "rig",
            ".oughta/rigs/x/rig.star",
            "def main",
            "# changed\ndef main",
        ),
    ];
    for (what, file, from, to) in changes {
        assert_eq!(human(p, &["run", "--skip-cue"]).0, 0, "{what}");
        assert_eq!(verdict(p), "PASS", "{what}");
        assert_eq!(
            run_with(p, "no", "pass"),
            0,
            "{what}: the PASS counts while skipped"
        );
        write(p, file, &read(p, file).replace(from, to));
        let (code, out) = lock(p, &["x"]);
        assert_eq!(code, 0, "{out}");
        // Locked again, but read under other hashes: no previous verdict.
        assert_eq!(verdict(p), Value::Null, "{what}");
        assert_eq!(run_with(p, "no", "pass"), 1, "{what}");
        let (_, out) = human(p, &["run"]);
        assert!(
            out.contains("no reading under the current rig"),
            "{what}: {out}"
        );
    }
}

#[test]
fn oughts_run_in_parallel() {
    // One ought of 4 seconds per core: all in one round only if every core reads one. With a
    // worker fewer than the cores, one would wait for another, and the run takes 8 seconds.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    assert!(cores >= 2, "one core can't show oughts read in parallel");
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for n in 0..cores {
        spec.push_str(&format!("o{n}:\n  intent: O{n}.\n  when: always\n"));
        write(
            p,
            &format!(".oughta/rigs/o{n}/rig.star"),
            &format!(
                "def probe(ctx: Context) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 60000)\n",
                sleep_cmd("\"4\"")
            ),
        );
    }
    write(p, "oughts/t.yaml", &spec);
    assert_eq!(lock(p, &[]).0, 0);
    let started = Instant::now();
    let (code, v) = json(p, &["run"]);
    let took = started.elapsed().as_secs_f64();
    assert_eq!(code, 0, "{v}");
    assert!(took < 8.0, "took {took}s with {cores} cores");
    let rows = v["oughts"].as_array().unwrap();
    assert_eq!(rows.len(), cores, "{v}");
    for row in rows {
        assert!(row["probe_ms"].as_u64().unwrap() >= 4000, "{row}");
    }
}

#[test]
fn runs_wait_for_lock_and_lock_never_waits() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let run_lock = p.join(".oughta/run.lock");
    // While `oughta lock` holds the project lock, run and drill wait for it.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&run_lock)
        .unwrap();
    for command in ["run", "drill"] {
        held.lock().unwrap();
        let mut child = std::process::Command::new(common::bin())
            .arg(command)
            .current_dir(p)
            .env_remove("OUGHTA_IS_RUNNING")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(2000));
        assert!(child.try_wait().unwrap().is_none(), "{command} waits");
        held.unlock().unwrap();
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "{command} never finished"
            );
            std::thread::sleep(Duration::from_millis(50));
        };
        assert_eq!(status.code(), Some(0), "{command}");
    }
    // While a run holds it, `oughta lock` doesn't wait: it exits 2.
    held.lock_shared().unwrap();
    let started = Instant::now();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("runs in progress; retry when they finish"),
        "{out}"
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    // Runs share it.
    assert_eq!(human(p, &["run"]).0, 0);
    assert_eq!(human(p, &["drill"]).0, 0);
    held.unlock().unwrap();
    assert_eq!(lock(p, &[]).0, 0);
}

#[test]
fn busy_ought_shows_its_last_verdict() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    assert_eq!(human(p, &["run"]).0, 0);
    let path = p.join(".oughta/rigs/x/state/.lock");
    let mut held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .unwrap();
    held.lock().unwrap();
    use std::io::Write;
    held.set_len(0).unwrap();
    held.write_all(b"holder\n").unwrap();
    let readings = history(p).len();
    for command in ["run", "drill"] {
        let started = Instant::now();
        let (code, out) = human(p, &[command]);
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "it doesn't wait"
        );
        assert_eq!(code, 0, "{command}: {out}");
        assert!(
            out.contains("✓ PASS") && out.contains("being read by another run (started "),
            "{command}: {out}"
        );
        let (_, v) = json(p, &[command]);
        assert_eq!(v["oughts"][0]["result"], "busy", "{v}");
    }
    assert_eq!(history(p).len(), readings, "nothing recorded");
    // Without a verdict that counts, it's not passing.
    std::fs::remove_file(p.join(".oughta/rigs/x/state/last.json")).unwrap();
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("being read by another run"), "{out}");
    held.unlock().unwrap();
    drop(held);
    assert_eq!(
        read(p, ".oughta/rigs/x/state/.lock"),
        "holder\n",
        "never truncated by a busy run"
    );
    assert_eq!(human(p, &["run"]).0, 0);
}

#[test]
fn a_crashed_run_leaves_nothing_locked() {
    let rig = format!(
        "def probe(ctx: Context, OUGHTA_SLEEP: str = \"\") -> Verdict:\n    if OUGHTA_SLEEP:\n        ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 120000)\n",
        sleep_cmd("OUGHTA_SLEEP")
    );
    let dir = one("always", &rig);
    let p = dir.path();
    let mut child = std::process::Command::new(common::bin())
        .arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("OUGHTA_SLEEP", "60")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let lock_file = p.join(".oughta/rigs/x/state/.lock");
    let started = Instant::now();
    while !lock_file.exists() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the run never started"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(1000));
    // The run is busy with x: another run sees it.
    let (_, v) = json(p, &["run"]);
    assert_eq!(v["oughts"][0]["result"], "busy", "{v}");
    child.kill().unwrap();
    child.wait().unwrap();
    // The OS released both locks.
    let (code, v) = json(p, &["run"]);
    assert_eq!(
        (code, &v["oughts"][0]["result"]),
        (0, &Value::from("read")),
        "{v}"
    );
    assert_eq!(lock(p, &[]).0, 0);
}

#[test]
fn cue_and_probe_are_timed_separately() {
    let rig = format!(
        "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe, timeout_in_ms = 60000)\n",
        sleep_cmd("\"1\"")
    );
    let dir = one("on every run", &rig);
    let p = dir.path();
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 0, "{v}");
    let row = &v["oughts"][0];
    let (cue_ms, probe_ms) = (
        row["cue_ms"].as_u64().unwrap(),
        row["probe_ms"].as_u64().unwrap(),
    );
    assert!(cue_ms < 1000 && probe_ms >= 1000, "{row}");
    let line = &history(p)[0];
    assert!(line["cue_ms"].as_u64().unwrap() < 1000, "{line}");
    assert!(line["probe_ms"].as_u64().unwrap() >= 1000, "{line}");
    let summary = v["summary"].as_str().unwrap();
    let total: f64 = summary
        .rsplit(" · ")
        .next()
        .and_then(|t| t.strip_suffix("s total"))
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("{summary}"));
    assert!(total >= 1.0, "{summary}");
    // Human output: probe time; the cue time only with --verbose.
    let (_, out) = human(p, &["run"]);
    let first = out.lines().next().unwrap();
    let shown: f64 = first
        .split_whitespace()
        .last()
        .and_then(|w| w.strip_suffix('s'))
        .and_then(|w| w.parse().ok())
        .unwrap_or_else(|| panic!("{out}"));
    assert!(shown >= 1.0, "{out}");
    assert!(!out.contains(" · cue "), "{out}");
    let (_, out) = human(p, &["run", "-v"]);
    assert!(out.contains(" · cue ") && out.contains("ms"), "{out}");
}

#[test]
fn history_stats_per_rig_version() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let line = |rig: &str, ms: Option<u64>, n: u32| {
        format!(
            "{{\"verdict\":\"PASS\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":{},\"read_at\":\"2026-01-01T00:00:{n:02}Z\",\"intent_hash\":\"sha256:i\",\"when_hash\":\"sha256:w\",\"rig_hash\":\"sha256:{rig}\"}}\n",
            ms.map_or("null".to_string(), |m| m.to_string())
        )
    };
    let text = [
        line("aaaa", Some(100), 1),
        line("aaaa", Some(300), 2),
        line("aaaa", None, 3),
        line("aaaa", Some(200), 4),
        line("bbbb", Some(50), 5),
        line("bbbb", Some(70), 6),
    ]
    .concat();
    write(p, ".oughta/rigs/x/state/history.jsonl", &text);
    let stats = |args: &[&str]| -> Vec<(String, u64, u64, u64, u64)> {
        let mut all = vec!["history", "--stats"];
        all.extend(args);
        let (code, v) = json(p, &all);
        assert_eq!(code, 0, "{v}");
        v["stats"][0]["stats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s["rig_hash"].as_str().unwrap().to_string(),
                    s["readings"].as_u64().unwrap(),
                    s["last_probe_ms"].as_u64().unwrap(),
                    s["median_probe_ms"].as_u64().unwrap(),
                    s["max_probe_ms"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(
        stats(&[]),
        [
            ("sha256:aaaa".to_string(), 3, 200, 200, 300),
            ("sha256:bbbb".to_string(), 2, 70, 60, 70),
        ]
    );
    assert_eq!(
        stats(&["-n", "3"]),
        [
            ("sha256:aaaa".to_string(), 1, 200, 200, 200),
            ("sha256:bbbb".to_string(), 2, 70, 60, 70),
        ]
    );
    let (code, out) = human(p, &["history", "--stats"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("rig aaaa · 3 readings · last 0.2s · median 0.2s · max 0.3s"),
        "{out}"
    );
}

#[test]
fn drill_probes_ignore_busy_oughts() {
    let rig = "def judge(n: int) -> Verdict:\n    if n < 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is too big\" % n)\n\n\
def probe(ctx: Context) -> Verdict:\n    return judge(1)\n\n\
def case(ctx: Context, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (50, Verdict.Fail)])\n";
    let dir = one("always", rig);
    let p = dir.path();
    assert_eq!(human(p, &["run"]).0, 0);
    let mut held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.lock"))
        .unwrap();
    held.lock().unwrap();
    use std::io::Write;
    held.set_len(0).unwrap();
    held.write_all(b"holder\n").unwrap();
    // The drill probe runs anyway; a reading doesn't.
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ DRILL PASS"), "{out}");
    assert!(!out.contains("being read by another run"), "{out}");
    let (_, v) = json(p, &["drill"]);
    assert_eq!(v["oughts"][0]["result"], "drilled", "{v}");
    let (_, out) = human(p, &["run"]);
    assert!(out.contains("being read by another run"), "{out}");
    held.unlock().unwrap();
}

#[test]
fn history_cut_line_loses_only_itself() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    // A crash cut the last line short: no newline at the end.
    let rel = ".oughta/rigs/x/state/history.jsonl";
    let text = read(p, rel);
    write(p, rel, &format!("{text}{}", &text[..40]));
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let (code, out) = human(p, &["history"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("skipped unreadable line 2 "), "{out}");
    assert!(out.contains("FAIL"), "{out}");
    let (_, v) = json(p, &["history"]);
    let verdicts: Vec<&str> = v["history"][0]["readings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["verdict"].as_str().unwrap())
        .collect();
    assert_eq!(verdicts, ["PASS", "FAIL"]);
}

#[test]
fn history_stats_shows_any_rig_hash() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    // A hand-edited rig_hash longer than 12 characters, not hex, with a multi-byte character at
    // the cut: it's shortened to its first 12 characters.
    write(
        p,
        ".oughta/rigs/x/state/history.jsonl",
        "{\"verdict\":\"PASS\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":5,\"read_at\":\"2026-01-01T00:00:00Z\",\"intent_hash\":\"sha256:i\",\"when_hash\":\"sha256:w\",\"rig_hash\":\"sha256:aéééééééééééézz\"}\n",
    );
    let (code, out) = human(p, &["history", "--stats"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("rig aééééééééééé · 1 readings"), "{out}");
}

#[test]
fn failed_state_write_keeps_other_readings() {
    let dir = common::project();
    let p = dir.path();
    let names: Vec<String> = (1..=8).map(|n| format!("a{n}")).collect();
    let mut spec = String::from(
        "intent: t
",
    );
    for name in names.iter().chain([&"z".to_string(), &"y".to_string()]) {
        spec.push_str(&format!(
            "{name}:
  intent: {name}.
  when: always
"
        ));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    write(p, "oughts/t.yaml", &spec);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    // z's and y's last.json can't be written: a folder is in the way.
    for name in ["z", "y"] {
        std::fs::create_dir_all(p.join(format!(".oughta/rigs/{name}/state/last.json"))).unwrap();
    }
    // Every time, it names z's last.json, the file it couldn't write of the first such ought in
    // the spec (the root may show canonicalized), whichever order they were written in.
    let path = [".oughta", "rigs", "z", "state", "last.json"].join(std::path::MAIN_SEPARATOR_STR);
    for _ in 0..4 {
        let out = oughta(p).arg("run").output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{err}");
        assert!(err.starts_with("E0104: "), "{err}");
        assert!(
            err.contains(&format!("{}{path}: ", std::path::MAIN_SEPARATOR)),
            "{err}"
        );
    }
    // Every reading that could be written was.
    for name in &names {
        let last = json_file(p, &format!(".oughta/rigs/{name}/state/last.json"));
        assert_eq!(last["verdict"], "PASS", "{name}");
    }
}

#[test]
fn busy_hint_waits_for_the_other_run() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let path = p.join(".oughta/rigs/x/state/.lock");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .unwrap();
    held.lock().unwrap();
    // --skip-cue would only find x busy again: the hint waits for the other run instead.
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains(
            "no reading under the current rig yet: when the other run is done, run: oughta run x\n"
        ),
        "{out}"
    );
    assert!(!out.contains("--skip-cue"), "{out}");
    held.unlock().unwrap();
}
