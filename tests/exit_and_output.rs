//! Exit codes and output of `oughta` itself, and `oughta drill`.

mod common;

use std::time::Instant;

use common::{PASSING_RIG, human, json, lock, read, write};

/// A command that sleeps for `secs` seconds, as a Starlark list.
fn sleep_cmd(secs: &str) -> String {
    if cfg!(windows) {
        // ping, not PowerShell, which can take seconds to start: N echoes take N - 1 seconds.
        format!("[\"ping\", \"-n\", str(int({secs}) + 1), \"127.0.0.1\"]")
    } else {
        format!("[\"sleep\", {secs}]")
    }
}

/// A rig whose cue fires only when `OUGHTA_FIRE` is `yes`, and whose probe passes.
const SOMETIMES_RIG: &str = "def cue(ctx: Context, OUGHTA_FIRE: str = \"\") -> bool:\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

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

#[test]
fn skipped_without_a_reading_fails() {
    let dir = one("when asked", SOMETIMES_RIG);
    let p = dir.path();
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("no reading under the current rig: oughta run x --skip-cue"),
        "{out}"
    );
    let (_, v) = json(p, &["run"]);
    assert_eq!(v["oughts"][0]["passing"], false, "{v}");
    assert_eq!(human(p, &["run", "--skip-cue"]).0, 0);
    // Skipped now, with a PASS that counts.
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("cue skipped"), "{out}");
    // Without state there's no previous verdict again.
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    assert_eq!(human(p, &["run"]).0, 1);
}

#[test]
fn orphans_count_only_without_targets() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    write(p, ".oughta/rigs/gone/rig.star", PASSING_RIG);
    for command in ["run", "drill"] {
        let (code, out) = human(p, &[command]);
        assert_eq!(code, 1, "{command}: {out}");
        assert!(out.contains("! ORPHAN") && out.contains("gone"), "{out}");
        let (code, out) = human(p, &[command, "x"]);
        assert_eq!(code, 0, "{command} x: {out}");
        assert!(!out.contains("gone"), "{out}");
    }
}

#[test]
fn errors_exit_2() {
    // No project root.
    let empty = tempfile::tempdir().unwrap();
    for command in ["run", "drill", "status", "lock", "history"] {
        assert_eq!(human(empty.path(), &[command]).0, 2, "{command}");
    }
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    // Usage errors.
    for args in [
        &["frobnicate"][..],
        &["run", "--format", "xml"][..],
        &["history", "-n", "many"][..],
        &["status", "--depth", "-1"][..],
        &["run", "--drift", "SOMETIMES"][..],
    ] {
        assert_eq!(human(p, args).0, 2, "{args:?}");
    }
    // Spec errors.
    let spec = read(p, "oughts/t.yaml");
    for bad in [
        "intent: [unclosed\n",
        "intent: t\nx:\n  intent: X.\n  when: always\n  wehn: always\n",
    ] {
        write(p, "oughts/t.yaml", bad);
        for command in ["run", "drill", "status", "lock", "history"] {
            assert_eq!(human(p, &[command]).0, 2, "{command} with {bad:?}");
        }
    }
    write(p, "oughts/t.yaml", &spec);
    // Lock errors.
    let good_lock = read(p, ".oughta/oughta.lock");
    write(p, ".oughta/oughta.lock", "<<<<<<< HEAD\nversion: 1\n");
    for command in ["run", "drill", "status", "lock", "history"] {
        assert_eq!(human(p, &[command]).0, 2, "{command} with a damaged lock");
    }
    write(p, ".oughta/oughta.lock", &good_lock);
    assert_eq!(human(p, &["run"]).0, 0);
}

#[test]
fn other_commands_exit_0_unless_error() {
    let dir = one(
        "always",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    assert_eq!(human(p, &["run"]).0, 1);
    for args in [
        &["status"][..],
        &["status", "x"][..],
        &["history"][..],
        &["history", "--stats"][..],
        &["help"][..],
        &["help", "rig"][..],
        &["init"][..],
    ] {
        let (code, out) = human(p, args);
        assert_eq!(code, 0, "{args:?}: {out}");
    }
    // Errors are 2.
    for args in [
        &["status", "nope"][..],
        &["history", "nope"][..],
        &["help", "nope"][..],
    ] {
        assert_eq!(human(p, args).0, 2, "{args:?}");
    }
    write(p, ".oughta/oughta.lock", "version: 999\noughts: {}\n");
    assert_eq!(human(p, &["init"]).0, 2);
}

#[test]
fn run_output_shows_each_concrete_ought() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\ngroup:\n  intent: G.\n  passes:\n    intent: P.\n    when: always\n  fails:\n    intent: F.\n    when: always\nskipped:\n  intent: S.\n  when: when asked\nstale:\n  intent: St.\n  when: always\n";
    write(p, "oughts/t.yaml", spec);
    write(p, ".oughta/rigs/passes/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/fails/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"too big\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(p, ".oughta/rigs/skipped/rig.star", SOMETIMES_RIG);
    write(p, ".oughta/rigs/stale/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(human(p, &["run", "skipped", "--skip-cue"]).0, 0);
    write(p, "oughts/t.yaml", &spec.replace("St.", "St, changed."));
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let line = |label: &str, name: &str| -> &str {
        lines
            .iter()
            .find(|l| l.starts_with(label) && l.contains(&format!(" {name} ")))
            .unwrap_or_else(|| panic!("no {label} line for {name}: {out}"))
    };
    let seconds = |l: &str| {
        l.split_whitespace()
            .any(|w| w.ends_with('s') && w[..w.len() - 1].parse::<f64>().is_ok())
    };
    assert!(seconds(line("✓ PASS", "passes")), "{out}");
    assert!(seconds(line("✗ FAIL", "fails")), "{out}");
    assert!(
        out.contains("           too big"),
        "the reason under it: {out}"
    );
    let skipped = line("✓ PASS", "skipped");
    assert!(
        skipped.contains("last reading ") && skipped.contains(" ago · cue skipped"),
        "{out}"
    );
    assert!(
        line("! STALE", "stale").contains("intent changed since lock"),
        "{out}"
    );
    // Abstract oughts aren't listed.
    assert!(
        !lines
            .iter()
            .any(|l| l.contains(" group") || l.contains(" t ")),
        "{out}"
    );
    let summary = lines.last().unwrap();
    assert!(
        summary.starts_with("2 passed, 1 failed, 1 stale · ") && summary.ends_with("s total"),
        "{out}"
    );
}

#[test]
fn reports_come_in_spec_order() {
    let dir = common::project();
    let p = dir.path();
    let slow = |secs: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n",
            sleep_cmd(&format!("\"{secs}\""))
        )
    };
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nz_slow:\n  intent: Z.\n  when: always\na_fast:\n  intent: A.\n  when: always\nm_mid:\n  intent: M.\n  when: always\n",
    );
    write(p, ".oughta/rigs/z_slow/rig.star", &slow("2"));
    write(p, ".oughta/rigs/a_fast/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/m_mid/rig.star", &slow("1"));
    assert_eq!(lock(p, &[]).0, 0);
    // drill reads rigs without a drill probe too, so they finish in the same order as for run.
    for command in ["run", "drill"] {
        let (code, v) = json(p, &[command]);
        assert_eq!(code, 0, "{command}: {v}");
        let names: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["z_slow", "a_fast", "m_mid"], "{command}");
        let (_, out) = human(p, &[command]);
        let z = out.find("z_slow").unwrap();
        let a = out.find("a_fast").unwrap();
        let m = out.find("m_mid").unwrap();
        assert!(z < a && a < m, "{command}: {out}");
    }
}

#[test]
fn status_shows_the_tree() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app/arch.yaml",
        "intent: a\nlayers:\n  intent: l\n  fails:\n    intent: F.\n    when: always\npasses:\n  intent: P.\n  when: always\n",
    );
    write(
        p,
        "oughts/infra.yaml",
        "intent: i\nalso_passes:\n  intent: A.\n  when: always\n",
    );
    write(p, ".oughta/rigs/passes/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/also_passes/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/fails/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    human(p, &["run"]);
    write(p, ".oughta/rigs/gone/rig.star", PASSING_RIG);
    let (code, out) = human(p, &["status"]);
    assert_eq!(code, 0, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let expected = [
        ("✗ FAIL", "app"),
        ("✗ FAIL", "  arch"),
        ("✗ FAIL", "    layers"),
        ("✗ FAIL", "      fails"),
        ("✓ PASS", "    passes"),
        ("✓ PASS", "infra"),
        ("✓ PASS", "  also_passes"),
        ("! ORPHAN", "gone"),
    ];
    assert_eq!(lines.len(), expected.len(), "{out}");
    for (line, (label, name)) in lines.iter().zip(expected) {
        assert!(
            line.starts_with(label),
            "{line:?} should start with {label}: {out}"
        );
        // The symbol, a space, the label padded to 8, a space, then the indented name.
        let shown: String = line.chars().skip(11).collect();
        assert!(
            shown.starts_with(&format!("{name} ")) || shown == name,
            "{line:?} should show {name:?}: {out}"
        );
    }
}

#[test]
fn drill_reports_mismatched_cases() {
    let rig = "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\ndef probe(ctx: Context) -> Verdict:\n    return judge(3)\n\ndef case(ctx: Context, param: int) -> Verdict:\n    return judge(param)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = CASES)\n";
    let dir = one(
        "always",
        &format!("CASES = [(3, Verdict.Pass), (42, Verdict.Fail)]\n{rig}"),
    );
    let p = dir.path();
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ DRILL PASS x"), "{out}");
    let (_, v) = json(p, &["drill"]);
    assert_eq!(v["oughts"][0]["drill"], "DRILL PASS", "{v}");
    assert!(
        v["oughts"][0].get("verdict").is_none(),
        "never a verdict: {v}"
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!("CASES = [(42, Verdict.Pass), (3, Verdict.Pass), (5, Verdict.Fail)]\n{rig}"),
    );
    let (code, out) = human(p, &["drill", "--drift", "MODIFIED"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ DRILL FAIL x"), "{out}");
    assert!(
        out.contains("case 1: expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(out.contains("case 3: expected Fail, got Pass"), "{out}");
    assert!(!out.contains("case 2"), "{out}");
    let (_, v) = json(p, &["drill", "--drift", "MODIFIED"]);
    let row = &v["oughts"][0];
    assert_eq!(row["drill"], "DRILL FAIL", "{v}");
    assert!(row.get("verdict").is_none(), "never a verdict: {v}");
    let cases: Vec<i64> = row["mismatches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["case"].as_i64().unwrap())
        .collect();
    assert_eq!(cases, [1, 3]);
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing recorded"
    );
}

#[test]
fn drill_has_a_fixed_five_second_limit() {
    // Each case takes 2 seconds: well under the limit, but three of them aren't.
    let rig = format!(
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    ctx.run_command({})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail), (3, Verdict.Fail)])\n",
        sleep_cmd("\"2\"")
    );
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", &rig);
    let started = Instant::now();
    let (code, out) = human(p, &["drill", "--drift", "MISSING"]);
    let took = started.elapsed().as_secs_f64();
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("(drill timeout)"), "{out}");
    assert!((4.5..30.0).contains(&took), "stopped at the limit: {took}s");
    // `lock` runs the drill cases under the same limit.
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("drill timeout"), "{out}");
}

#[test]
fn drill_never_runs_cues() {
    let cue = "def cue(ctx: Context) -> bool:\n    fail(\"the cue ran\")\n\n";
    let dir = one(
        "on request",
        &format!(
            "{cue}def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        ),
    );
    let p = dir.path();
    // The real run calls the cue, and it fails.
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1);
    assert!(out.contains("the cue ran"), "{out}");
    // The drill fallback takes a real reading without it.
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("✓ PASS") && !out.contains("the cue ran"),
        "{out}"
    );
    // And so does a drill probe.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{cue}def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
    );
    let (code, out) = human(p, &["drill", "--drift", "MODIFIED"]);
    assert_eq!(code, 1, "drift counts: {out}");
    assert!(
        out.contains("DRILL PASS") && !out.contains("the cue ran"),
        "{out}"
    );
}

#[test]
fn orphans_listed_last() {
    let dir = common::project();
    let p = dir.path();
    // m_gone is an orphan by its lock entry alone; the folder orphans are made out of order, and
    // all are named to sort before the spec's ought.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nm_gone:\n  intent: M.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/m_gone/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    std::fs::remove_dir_all(p.join(".oughta/rigs/m_gone")).unwrap();
    write(p, ".oughta/rigs/w_gone/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/a_gone/rig.star", PASSING_RIG);
    for command in ["run", "drill"] {
        let (_, v) = json(p, &[command]);
        let names: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["x", "a_gone", "m_gone", "w_gone"], "{command}: {v}");
        let (_, out) = human(p, &[command]);
        let at = |name: &str| out.find(&format!(" {name}")).unwrap();
        assert!(
            at("x") < at("a_gone") && at("a_gone") < at("m_gone") && at("m_gone") < at("w_gone"),
            "{out}"
        );
        // Not listed when targets are given.
        let (_, v) = json(p, &[command, "x"]);
        assert_eq!(v["oughts"].as_array().unwrap().len(), 1, "{command} x: {v}");
    }
}
