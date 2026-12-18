//! `oughta drill`, the drill gate of `oughta lock` (G25), meta-oughts and misuse (G24).

mod common;

use common::{lock, oughta, read, write};
use serde_json::Value;

const SPEC: &str = "intent: t\nx:\n  intent: X.\n  when: always\n";

/// A rig whose real probe and drill probe share `judge`; `cases` as Starlark.
fn drill_rig(cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
def probe(ctx: Context) -> Verdict:\n    return judge(3)\n\n\
def case(ctx: Context, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

fn project_with(rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    write(dir.path(), "oughts/t.yaml", SPEC);
    write(dir.path(), ".oughta/rigs/x/rig.star", rig);
    dir
}

fn drill(p: &std::path::Path, args: &[&str]) -> (i32, String) {
    let out = oughta(p).arg("drill").args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn drill_runs_cases_and_records_nothing() {
    let dir = project_with(&drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"));
    let p = dir.path();
    let (code, out) = drill(p, &["--drift", "MISSING"]);
    assert_eq!(code, 1, "drift still counts: {out}");
    assert!(out.contains("DRILL PASS"), "{out}");
    assert_eq!(lock(p, &["x"]).0, 0);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!p.join(".oughta/rigs/x/state").exists());

    // Each case is called once, in turn, with its input, and a kind that differs is a mismatch.
    let rig = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: Context, param: int) -> Verdict:\n    print(\"case %d\" % param)\n    if param > 10:\n        return Verdict.Fail(\"big\")\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)])\n";
    let dir = project_with(rig);
    let p = dir.path();
    let out = oughta(p)
        .args(["drill", "--drift", "MISSING", "--format", "json"])
        .output()
        .unwrap();
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    let row = &doc["oughts"][0];
    assert_eq!(row["drill"], "DRILL FAIL", "{row}");
    assert_eq!(row["output"], "case 3\ncase 42\ncase 5\n", "{row}");
    let mismatches: Vec<(i64, &str, &str)> = row["mismatches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["case"].as_i64().unwrap(),
                m["expected"].as_str().unwrap(),
                m["got"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(mismatches, [(2, "PASS", "FAIL"), (3, "FAIL", "PASS")]);
}

#[test]
fn g25_drill_cases_gate_locking() {
    let dir = project_with(&drill_rig(
        "[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]",
    ));
    let p = dir.path();
    let (code, out) = drill(p, &["--drift", "MISSING"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("DRILL FAIL") && out.contains("case 2: expected Pass, got Fail"),
        "{out}"
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("✗ not locked: x — drill case 2 expected Pass, got Fail"),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("x:"));
    // Fixed cases: locked. A drill probe that errors is refused too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    let erroring = drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]")
        .replace("return judge(param)", "fail(\"broken logic\")");
    write(p, ".oughta/rigs/x/rig.star", &erroring);
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(out.contains("broken logic"), "{out}");
}

const AT_LEAST_ONE_EACH: &str =
    "drill cases need at least one case expecting Verdict.Pass and one expecting Verdict.Fail";

#[test]
fn invalid_drill_cases_are_broken() {
    for (cases, why) in [
        ("[(3, Verdict.Pass)]", AT_LEAST_ONE_EACH),
        ("[(42, Verdict.Fail)]", AT_LEAST_ONE_EACH),
        (
            "[(\"3\", Verdict.Pass), (42, Verdict.Fail)]",
            "doesn't match",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Fail(\"x\"))]",
            "expected must be",
        ),
        ("[(3, Verdict.Pass), 42]", "pair"),
    ] {
        let dir = project_with(&drill_rig(cases));
        let s = common::status_json(dir.path());
        assert_eq!(s["x"]["drift"], "BROKEN", "{cases}");
        let human = oughta(dir.path()).arg("status").output().unwrap();
        assert!(
            String::from_utf8_lossy(&human.stdout).contains(why),
            "{cases}"
        );
    }
    let no_param =
        drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]").replace("param: int", "n: int");
    let dir = project_with(&no_param);
    assert_eq!(common::drift_of(dir.path(), "x"), "BROKEN");
    // Structured input: a record, checked against param's type like any other input.
    let record_rig = |cases: &str| {
        format!(
            "Pair = record(a = int, b = int)\n\n\
def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: Context, param: Pair) -> Verdict:\n    if param.a + param.b <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"over 10\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
        )
    };
    let dir = project_with(&record_rig(
        "[(Pair(a = 1, b = 2), Verdict.Pass), (Pair(a = 9, b = 9), Verdict.Fail)]",
    ));
    assert_eq!(common::drift_of(dir.path(), "x"), "MISSING");
    let (code, out) = drill(dir.path(), &["--drift", "MISSING"]);
    assert!(out.contains("DRILL PASS"), "{code} {out}");
    let dir = project_with(&record_rig(
        "[(Pair(a = 1, b = 2), Verdict.Pass), ({\"a\": 9, \"b\": 9}, Verdict.Fail)]",
    ));
    assert_eq!(common::drift_of(dir.path(), "x"), "BROKEN");
    let human = oughta(dir.path()).arg("status").output().unwrap();
    let human = String::from_utf8_lossy(&human.stdout);
    assert!(human.contains("doesn't match"), "{human}");
}

#[test]
fn drill_falls_back_to_the_real_probe() {
    let rig = "def probe(ctx: Context) -> Verdict:\n    print(\"looked\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = project_with(rig);
    let p = dir.path();
    lock(p, &["x"]);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("PASS") && !out.contains("DRILL PASS"), "{out}");
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
    // A fallback that hits the drill limit is ERROR (drill timeout) and not recorded.
    let slow = "def probe(ctx: Context) -> Verdict:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000)\n";
    write(p, ".oughta/rigs/x/rig.star", slow);
    lock(p, &["x"]);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("(drill timeout)"), "{out}");
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
}

#[test]
fn drill_fallback_keeps_the_probe_timeout() {
    // The probe's own 300 ms limit holds under drill's 5 seconds, as it does under run.
    let slow = "def probe(ctx: Context) -> Verdict:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 300)\n";
    let dir = project_with(slow);
    let p = dir.path();
    assert_eq!(lock(p, &["x"]).0, 0);
    let started = std::time::Instant::now();
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("ERROR") && out.contains("(timeout)") && !out.contains("drill timeout"),
        "{out}"
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(4),
        "{out}"
    );
    // Recorded like the same reading of run.
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    assert_eq!(history.lines().count(), 1, "{history}");
    assert!(history.contains("ERROR"), "{history}");
}

#[test]
fn drill_probes_see_no_store_or_previous_reading() {
    // The probe keeps 7; each drill case looks for state, then writes 99.
    let rig = "def probe(ctx: Context[int]) -> Verdict:
    n = ctx.read_store()
    ctx.write_store(7)
    if n == None or n == 7:
        return Verdict.Pass
    return Verdict.Fail(\"read %d\" % n)

def case(ctx: Context[int], param: int) -> Verdict:
    saw = ctx.read_store() != None or ctx.previous_reading != None
    ctx.write_store(99)
    if not saw and param == 1:
        return Verdict.Pass
    return Verdict.Fail(\"saw state\")

def main() -> Rig:
    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail), (1, Verdict.Pass)])
";
    let dir = project_with(rig);
    let p = dir.path();
    assert_eq!(lock(p, &["x"]).0, 0);
    oughta(p).arg("run").assert().success();
    let store = ".oughta/rigs/x/state/store.json";
    assert!(read(p, store).contains('7'));
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    // The drill's writes are discarded: the next reading reads 7.
    assert!(!read(p, store).contains("99"), "{}", read(p, store));
    oughta(p).arg("run").assert().success();
    // Lock's drill cases too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{rig}# edited
"
        ),
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    let kept = read(p, store);
    assert!(kept.contains('7') && !kept.contains("99"), "{kept}");
}

#[test]
fn meta_ought_calls_another_rig_on_a_copy() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    r = ctx.read_file(\"subject.txt\")\n    if r.is_ok and r.value.strip() == \"good\":\n        return Verdict.Pass\n    return Verdict.Fail(\"subject is bad\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(p, "subject.txt", "good\n");
    let mutated = tempfile::tempdir().unwrap();
    std::fs::write(mutated.path().join("subject.txt"), "bad\n").unwrap();
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: Context, OUGHTA_COPY: str) -> Verdict:\n    v = other(ctx.create_ctx_for_rig(\"x\", subject_root = OUGHTA_COPY))\n    if v.kind == Verdict.Fail:\n        return Verdict.Pass\n    return Verdict.Fail(\"x's probe didn't catch the mutation\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n".to_string();
    write(p, ".oughta/rigs/meta/rig.star", &meta);
    assert_eq!(lock(p, &[]).0, 0);
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_COPY", mutated.path())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "PASS", "{v}");
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing recorded for x"
    );
    // Editing the loaded rig makes the loading rig MODIFIED too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!("{}# edit\n", read(p, ".oughta/rigs/x/rig.star")),
    );
    assert_eq!(common::drift_of(p, "meta"), "MODIFIED");
    // A drifted target gives ERROR naming its drift.
    lock(p, &["meta"]);
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_COPY", mutated.path())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "ERROR");
    assert!(
        v["oughts"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("MODIFIED"),
        "{v}"
    );
    // Loading a name that isn't a concrete ought is BROKEN.
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &meta.replace("rig:x", "rig:t"),
    );
    assert_eq!(common::drift_of(p, "meta"), "BROKEN");
}

#[test]
fn lock_refuses_while_runs_are_in_progress() {
    let dir = project_with(&drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"));
    let p = dir.path();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock_shared().unwrap();
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 2);
    assert!(out.contains("E0701"), "{out}");
    drop(held);
    assert_eq!(lock(p, &["x"]).0, 0);
}

#[test]
fn g24_misuse_never_breaks_the_tool() {
    let dir = project_with(&drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"));
    let p = dir.path();
    assert_eq!(lock(p, &["x"]).0, 0);
    // No override flags exist.
    for args in [
        ["lock", "--force"],
        ["run", "--lenient"],
        ["drill", "--no-verify"],
    ] {
        let out = oughta(p).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
    // Hand-editing a rig: visible drift that fails every run.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]").replace("10", "100"),
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("MODIFIED"));
    // Setting a failing ought aside is visible: wip is announced as deactivated.
    write(
        p,
        "oughts/t.yaml",
        &SPEC.replace("when: always", "when: always\n  wip: true"),
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1), "still locked WIP counts");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0);
    assert!(out.contains("Deactivated"), "{out}");
    // Hand-edited garbage in the spec or lock is a parse error naming the file, never a crash.
    write(
        p,
        ".oughta/oughta.lock",
        "version: 1\noughts:\n  x: [1, 2]\n",
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    write(p, ".oughta/oughta.lock", "version: 1\noughts: {}\n");
    write(p, "oughts/t.yaml", "intent: t\nx: [1\n");
    let out = oughta(p).arg("status").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("oughts/t.yaml"));
    // A freshly cloned project (no state) only lacks previous verdicts.
    write(p, "oughts/t.yaml", SPEC);
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"),
    );
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").assert().success();
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    oughta(p).arg("run").assert().success();
}
