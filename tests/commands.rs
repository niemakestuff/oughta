//! The commands, their flags and their targets.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;

use common::{PASSING_RIG, human, json, lock, names, oughta, read, write};
use serde_json::Value;

#[test]
fn targets_select_oughts_by_name() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app/arch.yaml",
        "intent: a\nlayers:\n  intent: l\n  one:\n    intent: One.\n    when: always\n  two:\n    intent: Two.\n    when: always\nthree:\n  intent: Three.\n  when: always\n",
    );
    write(
        p,
        "oughts/app/behavior.yaml",
        "intent: b\nfour:\n  intent: Four.\n  when: always\n",
    );
    write(
        p,
        "oughts/other.yaml",
        "intent: o\nfive:\n  intent: Five.\n  when: always\n",
    );
    for name in ["one", "two", "three", "four", "five"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    for (targets, expected) in [
        (&["one"][..], &["one"][..]),
        (&["layers"][..], &["one", "two"][..]),
        (&["arch"][..], &["one", "two", "three"][..]),
        (&["app"][..], &["one", "two", "three", "four"][..]),
        (&["layers", "five"][..], &["one", "two", "five"][..]),
        (&[][..], &["one", "two", "three", "four", "five"][..]),
    ] {
        for command in ["run", "drill"] {
            let mut args = vec![command];
            args.extend(targets);
            let (code, v) = json(p, &args);
            assert_eq!(code, 0, "{args:?}: {v}");
            assert_eq!(names(&v), expected, "{args:?}");
        }
        // status: the concrete oughts it shows.
        let (code, v) = json(p, &[&["status"], targets].concat());
        assert_eq!(code, 0, "status {targets:?}: {v}");
        let shown: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["kind"] == "concrete")
            .map(|o| o["name"].as_str().unwrap())
            .collect();
        assert_eq!(shown, expected, "status {targets:?}");
        // history: the oughts it lists.
        let (code, v) = json(p, &[&["history"], targets].concat());
        assert_eq!(code, 0, "history {targets:?}: {v}");
        let listed: Vec<&str> = v["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["name"].as_str().unwrap())
            .collect();
        assert_eq!(listed, expected, "history {targets:?}");
        // lock: with every rig edited, the oughts it locks.
        for name in ["one", "two", "three", "four", "five"] {
            let rig = format!(".oughta/rigs/{name}/rig.star");
            write(p, &rig, &format!("{}# {targets:?}\n", read(p, &rig)));
        }
        let (code, out) = lock(p, targets);
        assert_eq!(code, 0, "lock {targets:?}: {out}");
        let locked: Vec<&str> = out
            .lines()
            .filter_map(|l| l.strip_prefix("✓ locked: "))
            .collect();
        assert_eq!(locked, expected, "lock {targets:?}");
        assert_eq!(lock(p, &[]).0, 0);
    }
}

#[test]
fn skip_cue_runs_probes_directly() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: never, unless asked\ny:\n  intent: Y.\n  when: on request\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def cue(ctx: Context) -> bool:\n    return False\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "def cue(ctx: Context) -> bool:\n    fail(\"the cue ran\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["oughts"][0]["result"], "skipped", "{v}");
    assert_eq!(v["oughts"][1]["verdict"], "ERROR", "{v}");
    let (code, v) = json(p, &["run", "--skip-cue"]);
    assert_eq!(code, 0, "{v}");
    for row in v["oughts"].as_array().unwrap() {
        assert_eq!(
            (&row["result"], &row["verdict"], &row["cue_ms"]),
            (&Value::from("read"), &Value::from("PASS"), &Value::Null),
            "{v}"
        );
    }
}

#[test]
fn drift_flag_reads_only_runnable_statuses() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\nok:\n  intent: Ok.\n  when: always\nstale:\n  intent: Stale.\n  when: always\nmodified:\n  intent: Modified.\n  when: always\n";
    write(p, "oughts/t.yaml", spec);
    for name in ["ok", "stale", "modified"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/t.yaml",
        &(spec.replace("Stale.", "Stale, changed.")
            + "missing:\n  intent: Missing.\n  when: always\nnorig:\n  intent: No rig.\n  when: always\n"),
    );
    write(p, ".oughta/rigs/missing/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/modified/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let read_ones = |v: &Value| -> Vec<String> {
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["result"] == "read")
            .map(|r| r["name"].as_str().unwrap().to_string())
            .collect()
    };
    for command in ["run", "drill"] {
        let (code, v) = json(p, &[command]);
        assert_eq!((code, read_ones(&v)), (1, vec!["ok".to_string()]), "{v}");
        for (drift, also) in [
            ("STALE", &["stale"][..]),
            ("MODIFIED", &["modified"][..]),
            ("MISSING", &["missing"][..]),
            ("stale,modified", &["stale", "modified"][..]),
        ] {
            let (code, v) = json(p, &[command, "--drift", drift]);
            let mut expected = vec!["ok".to_string()];
            expected.extend(also.iter().map(|s| s.to_string()));
            // Drift still counts as not passing.
            assert_eq!(
                (code, read_ones(&v)),
                (1, expected),
                "{command} {drift}: {v}"
            );
        }
        // Selected, but with no rig folder: says what to build.
        let (_, out) = human(p, &[command, "norig", "--drift", "MISSING"]);
        assert!(out.contains("Build .oughta/rigs/norig/rig.star"), "{out}");
        for drift in [
            "WIP",
            "BROKEN",
            "ORPHAN",
            "missing,orphan",
            "OK",
            "ok,stale",
        ] {
            let (code, out) = human(p, &[command, "--drift", drift]);
            assert_eq!(code, 2, "{command} --drift {drift}: {out}");
            assert!(out.starts_with("E0106"), "{out}");
        }
    }
}

#[test]
fn verbose_shows_output_and_cue_times() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: on every run\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    print(\"the probe looked\")\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    print(\"the drill probe looked at %d\" % param)\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"not 1\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    let cue_time = |out: &str| {
        out.split(" · cue ").nth(1).is_some_and(|rest| {
            rest.trim_start_matches(|c: char| c.is_ascii_digit())
                .starts_with("ms")
        })
    };
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        !out.contains("the probe looked") && !cue_time(&out),
        "{out}"
    );
    for flag in ["-v", "--verbose"] {
        let (code, out) = human(p, &["run", flag]);
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("the probe looked") && cue_time(&out), "{out}");
    }
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("DRILL PASS") && !out.contains("looked"),
        "{out}"
    );
    for flag in ["-v", "--verbose"] {
        let (code, out) = human(p, &["drill", flag]);
        assert_eq!(code, 0, "{out}");
        assert!(
            out.contains("the drill probe looked at 1")
                && out.contains("the drill probe looked at 2"),
            "{out}"
        );
    }
}

#[test]
fn status_shows_drift_and_last_verdicts_and_runs_nothing() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\nx:\n  intent: X.\n  when: always\n";
    write(p, "oughts/t.yaml", spec);
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"too big\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let (code, s) = json(p, &["status"]);
    assert_eq!(code, 0);
    assert_eq!(
        (&s["oughts"][1]["drift"], &s["oughts"][1]["verdict"]),
        (&Value::from("MISSING"), &Value::Null),
        "{s}"
    );
    assert_eq!(lock(p, &[]).0, 0);
    let (code, out) = human(p, &["status"]);
    assert_eq!(code, 0);
    assert!(out.contains("not read yet"), "{out}");
    // Nothing ran: no cue, no probe, no state.
    assert!(!p.join(".oughta/rigs/x/state").exists());
    assert_eq!(human(p, &["run"]).0, 1);
    let (code, out) = human(p, &["status"]);
    assert_eq!(code, 0, "status exits 0 even when an ought fails");
    assert!(out.contains("✗ FAIL") && out.contains(" ago"), "{out}");
    let (_, s) = json(p, &["status"]);
    assert_eq!(s["oughts"][1]["verdict"], "FAIL", "{s}");
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    human(p, &["status"]);
    assert_eq!(read(p, ".oughta/rigs/x/state/history.jsonl"), history);
    // A drifted ought shows its drift instead of a verdict that no longer counts.
    write(p, "oughts/t.yaml", &spec.replace("X.", "X, changed."));
    let (_, out) = human(p, &["status"]);
    assert!(
        out.contains("! STALE") && out.contains("intent changed since lock"),
        "{out}"
    );
    let (_, s) = json(p, &["status"]);
    assert_eq!(s["oughts"][1]["verdict"], Value::Null, "{s}");
    // An ought whose cue leaves a file behind: status never calls it, run does.
    write(
        p,
        "oughts/t.yaml",
        &format!("{spec}y:\n  intent: Y.\n  when: every hour\n"),
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "def cue(ctx: Context[str]) -> bool:\n    ctx.run_command([\"git\", \"config\", \"--file\", \"cue_ran.cfg\", \"a.b\", \"c\"])\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    for args in [
        &["status"][..],
        &["status", "-v"],
        &["status", "--format", "json"],
    ] {
        assert_eq!(human(p, args).0, 0, "{args:?}");
    }
    assert!(!p.join("cue_ran.cfg").exists(), "status called a cue");
    assert!(!p.join(".oughta/rigs/y/state").exists(), "status read y");
    assert_eq!(human(p, &["run", "y"]).0, 0);
    assert!(p.join("cue_ran.cfg").exists(), "the cue leaves a file");
}

#[test]
fn lock_handles_loaded_rigs_first() {
    // `meta` comes first in the spec; its drill cases use the rig it loads, `x`.
    let make = || {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            "intent: t\nmeta:\n  intent: M.\n  when: always\nx:\n  intent: X.\n  when: always\n",
        );
        write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
        write(
            p,
            ".oughta/rigs/meta/rig.star",
            "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: Context) -> Verdict:\n    return other(ctx.create_ctx_for_rig(\"x\"))\n\ndef case(ctx: Context, param: int) -> Verdict:\n    v = other(ctx.create_ctx_for_rig(\"x\"))\n    if param == 1:\n        return v\n    return Verdict.Fail(\"case %d\" % param)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        );
        dir
    };
    let dir = make();
    let p = dir.path();
    // Alone, meta can't be locked: the rig it uses isn't locked yet.
    let (code, out) = lock(p, &["meta"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("drift MISSING"), "{out}");
    for targets in [&[][..], &["meta", "x"][..], &["t"][..]] {
        let dir = make();
        let p = dir.path();
        let (code, out) = lock(p, targets);
        assert_eq!(code, 0, "{targets:?}: {out}");
        let x = out.find("✓ locked: x").expect("x locked");
        let meta = out.find("✓ locked: meta").expect("meta locked");
        assert!(x < meta, "{out}");
        assert_eq!(
            oughta(p).arg("run").output().unwrap().status.code(),
            Some(0)
        );
    }
}

#[test]
fn lock_locks_what_it_can() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nbroken:\n  intent: B.\n  when: always\ngood:\n  intent: G.\n  when: always\nnorig:\n  intent: N.\n  when: always\n",
    );
    write(p, ".oughta/rigs/good/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/broken/rig.star", "def main(:\n");
    for targets in [&[][..], &["broken", "good", "norig"][..]] {
        let (code, out) = lock(p, targets);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("✗ not locked: broken — BROKEN"), "{out}");
        assert!(
            out.contains("✗ not locked: norig — no rig yet: build .oughta/rigs/norig/rig.star"),
            "{out}"
        );
        let lock_text = read(p, ".oughta/oughta.lock");
        assert!(lock_text.contains("good:"), "{lock_text}");
        assert!(
            !lock_text.contains("broken:") && !lock_text.contains("norig:"),
            "{lock_text}"
        );
    }
    let (code, out) = lock(p, &["good"]);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn history_lists_recent_readings() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/y/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    // 25 readings each: x's reasons are "reading N", y's "y reading N".
    for (name, prefix) in [("x", ""), ("y", "y ")] {
        let mut lines = String::new();
        for n in 1..=25 {
            lines.push_str(&format!(
                "{{\"verdict\":\"FAIL\",\"reason\":\"{prefix}reading {n}\",\"cue_ms\":null,\"probe_ms\":{n},\"read_at\":\"2026-01-01T00:00:{n:02}Z\",\"intent_hash\":\"sha256:i\",\"when_hash\":\"sha256:w\",\"rig_hash\":\"sha256:r\"}}\n"
            ));
        }
        write(
            p,
            &format!(".oughta/rigs/{name}/state/history.jsonl"),
            &lines,
        );
    }
    let reasons = |v: &Value, at: usize| -> Vec<String> {
        v["history"][at]["readings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["reason"].as_str().unwrap().to_string())
            .collect()
    };
    let (code, v) = json(p, &["history"]);
    assert_eq!(code, 0);
    // The default is the last 20 of each ought, not 20 in all.
    for (at, prefix) in [(0, ""), (1, "y ")] {
        let all = reasons(&v, at);
        assert_eq!(all.len(), 20, "the default is 20 per ought: {all:?}");
        assert_eq!(
            (all[0].clone(), all[19].clone()),
            (format!("{prefix}reading 6"), format!("{prefix}reading 25"))
        );
    }
    let (_, v) = json(p, &["history", "x", "-n", "3"]);
    assert_eq!(reasons(&v, 0), ["reading 23", "reading 24", "reading 25"]);
    // Human output: newest first, 20 per ought by default.
    let (code, out) = human(p, &["history"]);
    assert_eq!(code, 0);
    for prefix in ["", "y "] {
        let shown: Vec<&str> = out
            .lines()
            .map(str::trim)
            .filter(|l| {
                l.strip_prefix(prefix)
                    .is_some_and(|r| r.starts_with("reading "))
            })
            .collect();
        let expected: Vec<String> = (6..=25)
            .rev()
            .map(|n| format!("{prefix}reading {n}"))
            .collect();
        assert_eq!(shown, expected, "{out}");
    }
    let (code, out) = human(p, &["history", "x", "-n", "3"]);
    assert_eq!(code, 0);
    let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("{s} missing: {out}"));
    assert!(at("reading 25") < at("reading 24") && at("reading 24") < at("reading 23"));
    assert!(!out.contains("reading 22"), "{out}");
}

#[test]
fn help_and_version_flags_work_everywhere() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        for flag in ["-h", "--help"] {
            let (code, out) = human(p, &[command, flag]);
            assert_eq!(code, 0, "{command} {flag}: {out}");
            assert!(out.contains("Usage: oughta"), "{command} {flag}: {out}");
        }
    }
    for flag in ["--version", "-V"] {
        let (code, out) = human(p, &[flag]);
        assert_eq!(code, 0);
        assert_eq!(out, format!("oughta {}\n", env!("CARGO_PKG_VERSION")));
    }
    assert!(!p.join(".oughta").exists(), "nothing created");
}
