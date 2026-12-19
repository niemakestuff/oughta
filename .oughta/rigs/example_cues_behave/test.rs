use crate::common;
use crate::helpers::run::*;
use common::{oughta, read, write};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

#[test]
fn example_cues_across_runs() {
    // The two example cues exactly as `oughta help contract` prints them, each completed with a
    // probe whose verdict the test picks.
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path())
        .args(["help", "contract"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let section = text
        .split("### Example cues\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("an Example cues section");
    let examples: Vec<&str> = section
        .split("```python\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap())
        .collect();
    let example = |name: &str| {
        let cue = examples
            .iter()
            .find(|e| e.starts_with(&format!("# {name}:")))
            .unwrap_or_else(|| panic!("no {name} example in:\n{section}"));
        format!(
            "def probe(ctx: Context, OUGHTA_VERDICT: str) -> Verdict:\n    if OUGHTA_VERDICT == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"failing\")\n\n{cue}"
        )
    };
    // The result of one run with `env`: read or skipped.
    // A busy machine can push a cue's git calls over the 1-second cue limit (E0420; the wip ought
    // busy_machine_never_makes_a_cue_slow). That run is undone (its state files put back) and
    // tried again: what's checked here is what the cue decides, not how fast it is.
    let go = |p: &Path, env: &[(&str, &str)]| {
        let state = p.join(".oughta/rigs/x/state");
        for attempt in 1.. {
            let saved: Vec<(std::path::PathBuf, Vec<u8>)> = std::fs::read_dir(&state)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| (e.path(), std::fs::read(e.path()).unwrap()))
                .collect();
            let mut cmd = oughta(p);
            cmd.args(["run", "--format", "json"]);
            for (k, v) in env {
                cmd.env(k, v);
            }
            let out = cmd.output().unwrap();
            let j: Value = serde_json::from_slice(&out.stdout)
                .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
            let row = &j["oughts"][0];
            let slow_cue = row["reason"]
                .as_str()
                .is_some_and(|r| r.starts_with("E0420:"));
            if slow_cue && attempt < 5 {
                let _ = std::fs::remove_dir_all(&state);
                if !saved.is_empty() {
                    std::fs::create_dir_all(&state).unwrap();
                }
                for (path, bytes) in &saved {
                    std::fs::write(path, bytes).unwrap();
                }
                continue;
            }
            assert_ne!(row["verdict"], "ERROR", "{row}");
            return row["result"].as_str().unwrap().to_string();
        }
        unreachable!()
    };

    // backups_fresh: before 06:00 it skips; then it looks once a day, and keeps looking while the
    // last reading didn't pass. A time zone picks the local hour.
    let tz_for_hour = |hour: i8| {
        let mut now = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::UTC);
        if now.minute() == 59 && now.second() >= 30 {
            // Not across the hour while the runs go on.
            std::thread::sleep(Duration::from_secs(35));
            now = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::UTC);
        }
        let offset = (hour - now.hour() + 36) % 24 - 12;
        // POSIX TZ offsets are west of UTC: UTC-9 is nine hours ahead.
        format!("UTC{:+}", -offset)
    };
    let dir = setup("once a day, in the morning", &example("backups_fresh"));
    let p = dir.path();
    let night = tz_for_hour(3);
    let morning = tz_for_hour(12);
    let run_at = |tz: &str, verdict: &str| go(p, &[("TZ", tz), ("OUGHTA_VERDICT", verdict)]);
    assert_eq!(run_at(&night, "fail"), "skipped", "before 06:00");
    assert_eq!(run_at(&morning, "fail"), "read", "never read");
    assert_eq!(run_at(&morning, "fail"), "read", "the last reading failed");
    assert_eq!(run_at(&morning, "pass"), "read", "the last reading failed");
    assert_eq!(run_at(&morning, "pass"), "skipped", "passed today");
    assert_eq!(run_at(&night, "pass"), "skipped", "before 06:00");
    // The last reading a day earlier: the date changed.
    let last = ".oughta/rigs/x/state/last.json";
    let mut j: Value = serde_json::from_str(&read(p, last)).unwrap();
    let read_at: jiff::Timestamp = j["read_at"].as_str().unwrap().parse().unwrap();
    j["read_at"] = Value::String((read_at - jiff::SignedDuration::from_hours(24)).to_string());
    write(p, last, &j.to_string());
    assert_eq!(run_at(&morning, "pass"), "read", "a new day");

    // only_a_to_b: looks when a commit (or an uncommitted edit) adds an import to src/a, and
    // keeps looking while the last reading didn't pass.
    let dir = setup(
        "every time an import statement is added",
        &example("only_a_to_b"),
    );
    let p = dir.path();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(p)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    let commit = |text: &str| {
        write(p, "src/a", text);
        git(&["add", "-A"]);
        git(&["commit", "-q", "--allow-empty", "-m", "change"]);
    };
    git(&["init", "-q"]);
    commit("first\n");
    let run_with = |verdict: &str| go(p, &[("OUGHTA_VERDICT", verdict)]);
    assert_eq!(run_with("pass"), "read", "never checked");
    assert_eq!(run_with("pass"), "skipped", "nothing changed");
    commit("first\nsecond\n");
    assert_eq!(run_with("pass"), "skipped", "no import added");
    commit("first\nsecond\nimport os\n");
    assert_eq!(run_with("fail"), "read", "an import added");
    assert_eq!(run_with("fail"), "read", "the last reading failed");
    assert_eq!(run_with("pass"), "read", "the last reading failed");
    assert_eq!(run_with("pass"), "skipped", "nothing changed");
    write(p, "src/a", "first\nsecond\nimport os\nfrom x import y\n");
    assert_eq!(run_with("pass"), "read", "an uncommitted import");
}
