use crate::common;
use crate::helpers::run::*;
use common::{lock, oughta, sleep_cmd, write};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn g03_order_independent_context() {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for n in 0..4 {
        spec.push_str(&format!("o{n}:\n  intent: O{n}.\n  checked: always\n"));
        write(
            p,
            &format!(".oughta/rigs/o{n}/rig.star"),
            &probe_rig(
                "",
                "    return Verdict.Fail(str(ctx.current_time.unix_time_in_ms))",
                3000,
            ),
        );
    }
    write(p, "oughts/t.yaml", &spec);
    lock(p, &[]);
    let (_, rows) = run(p, &[]);
    let times: std::collections::BTreeSet<&str> = rows
        .values()
        .map(|r| r["reason"].as_str().unwrap())
        .collect();
    assert_eq!(times.len(), 1, "{times:?}");
}

#[test]
fn g03_created_contexts_dont_depend_on_order() {
    // a and b each look at the other through create_context_for_rig, then count their own readings
    // in their store and write a marker. The one OUGHTA_FIRST doesn't name waits for the other's
    // marker first, so it looks after the other's reading is done.
    let rig = format!(
        "def probe(ctx: ProbeContext[int], OUGHTA_FIRST: str) -> Verdict:\n    other = \"b\" if ctx.ought_name == \"a\" else \"a\"\n    if OUGHTA_FIRST == other:\n{}        if not ctx.read_file(other + \".done\").is_ok:\n            return Verdict.Unknown(\"the other never finished\")\n        ctx.run_command({})\n    o = ctx.create_context_for_rig(other)\n    p = o.previous_reading\n    seen = \"none\" if p == None else (\"fail\" if p.verdict_kind == Verdict.Fail else \"other\")\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    {}\n    return Verdict.Fail(\"%s %s\" % (seen, o.read_store()))\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 120000)\n",
        wait_for("other + \".done\"", "        "),
        sleep_cmd(1),
        touch_marker()
    );
    // Each order in its own project, with the spec listing the first one first.
    let project = |first: &str, second: &str| {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            &format!(
                "intent: t\n{first}:\n  intent: X.\n  checked: always\n{second}:\n  intent: Y.\n  checked: always\n"
            ),
        );
        write(p, &format!(".oughta/rigs/{first}/rig.star"), &rig);
        write(p, &format!(".oughta/rigs/{second}/rig.star"), &rig);
        assert_eq!(lock(p, &[]).0, 0);
        dir
    };
    let ab = project("a", "b");
    let ba = project("b", "a");
    let go = |p: &Path, first: &str| {
        for marker in ["a.done", "b.done"] {
            let _ = std::fs::remove_file(p.join(marker));
        }
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_FIRST", first)
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        let mut seen = std::collections::BTreeMap::new();
        for row in v["oughts"].as_array().unwrap() {
            seen.insert(
                row["name"].as_str().unwrap().to_string(),
                row["reason"].as_str().unwrap().to_string(),
            );
        }
        seen
    };
    for expected in ["none None", "fail 1", "fail 2"] {
        let one = go(ab.path(), "a");
        let other = go(ba.path(), "b");
        assert_eq!(one, other, "the order changed what the rigs saw");
        assert_eq!(one["a"], expected, "{one:?}");
        assert_eq!(one["b"], expected, "{one:?}");
    }
}

#[test]
fn g03_targeted_run_sees_other_oughts_as_a_full_run_does() {
    // look_x and look_m are read alone, then with everything; x and m aren't targeted.
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for name in ["x", "m", "look_x", "look_m"] {
        spec.push_str(&format!("{name}:\n  intent: {name}.\n  checked: always\n"));
    }
    write(p, "oughts/t.yaml", &spec);
    let (x, look_x) = counting_and_looking("", "x");
    let (_, look_m) = counting_and_looking("", "m");
    write(p, ".oughta/rigs/x/rig.star", &x);
    write(p, ".oughta/rigs/m/rig.star", &x);
    write(p, ".oughta/rigs/look_x/rig.star", &look_x);
    write(p, ".oughta/rigs/look_m/rig.star", &look_m);
    assert_eq!(lock(p, &[]).0, 0);
    write(p, ".oughta/rigs/m/rig.star", &format!("{x}# changed\n"));
    run(p, &[]);
    let seen = |rows: &serde_json::Map<String, Value>| {
        ["look_x", "look_m"].map(|n| {
            (
                rows[n]["verdict"].as_str().unwrap().to_string(),
                rows[n]["reason"].as_str().unwrap().to_string(),
            )
        })
    };
    let targeted = seen(&run(p, &["look_x", "look_m"]).1);
    let full = seen(&run(p, &[]).1);
    assert_eq!(targeted, full, "targets saw other oughts differently");
    // x's previous reading and store from the first run, and m's drift.
    assert_eq!(targeted[0], ("FAIL".into(), "fail 1".into()));
    assert_eq!(targeted[1].0, "ERROR");
    assert!(targeted[1].1.contains("drift MODIFIED"), "{targeted:?}");
    // The full run read x again.
    assert_eq!(run(p, &["look_x"]).1["look_x"]["reason"], "fail 2");
}

#[test]
fn g03_created_context_drift_doesnt_depend_on_the_caller() {
    // slow's rig runs until the 5-second limit, so it's BROKEN. Working that out takes longer
    // than hasty's 1-second limit, but it isn't hasty's work: both see the same, whichever asks
    // first, and whether or not slow is read too.
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from(
        "intent: t
",
    );
    for name in ["slow", "hasty", "patient"] {
        spec.push_str(&format!(
            "{name}:
  intent: {name}.
  checked: always
"
        ));
    }
    write(p, "oughts/t.yaml", &spec);
    let look = "    ctx.create_context_for_rig(\"slow\")
    return Verdict.Pass";
    write(p, ".oughta/rigs/slow/rig.star", &probe_rig("", look, 1000));
    write(p, ".oughta/rigs/hasty/rig.star", &probe_rig("", look, 1000));
    write(
        p,
        ".oughta/rigs/patient/rig.star",
        &probe_rig("", look, 30000),
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:
    n = 0
    for _ in range(100000):
        for _ in range(100000):
            n += 1
    return Rig()
",
    );
    let targets: [&[&str]; 4] = [
        &["hasty", "patient"],
        &["patient", "hasty"],
        &["hasty"],
        &[],
    ];
    for targets in targets {
        let (_, rows) = run(p, targets);
        for name in targets.iter().copied().chain(["hasty"]) {
            assert_eq!(rows[name]["verdict"], "ERROR", "{targets:?}: {rows:?}");
            let reason = rows[name]["reason"].as_str().unwrap();
            assert!(
                reason.contains("`slow` has drift BROKEN"),
                "{targets:?}: {rows:?}"
            );
        }
    }
}

#[test]
fn g03_created_contexts_ignore_concurrent_runs() {
    // look writes look.done, then waits for x.finished before creating a context for x. While it
    // waits, another run reads x.
    let wait = format!(
        "    {}\n{}",
        touch_marker(),
        wait_for("\"x.finished\"", "    ")
    );
    let (x, look) = counting_and_looking(&wait, "x");
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\nlook:\n  intent: Look.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", &x);
    write(p, ".oughta/rigs/look/rig.star", &look);
    assert_eq!(lock(p, &[]).0, 0);
    run(p, &["x"]);
    let looking = {
        let p = p.to_path_buf();
        std::thread::spawn(move || run(&p, &["look"]).1)
    };
    let start = Instant::now();
    while !p.join("look.done").exists() {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "look never started"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    run(p, &["x"]);
    write(p, "x.finished", "");
    let rows = looking.join().unwrap();
    assert_eq!(
        rows["look"]["reason"], "fail 1",
        "x as of the start of the run, not the other run's reading: {rows:?}"
    );
}

#[test]
fn g03_shared_fixture_same_whoever_creates_it() {
    use crate::helpers::shared_fixtures::*;
    // The fixture's command prints FOO, which only `a` declares, and the value holds the run's
    // time: whichever probe asks first, the value is the same, as of the start of the run.
    let printed = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo [%FOO%]\"]"
    } else {
        "[\"sh\", \"-c\", \"echo [${FOO:-%FOO%}]\"]"
    };
    let star = format!(
        "def create_seen(ctx: SharedFixtureContext) -> dict[str, typing.Any]:\n    out = ctx.run_command({printed}).value.standard_output.strip()\n    return {{\"printed\": out, \"time\": ctx.current_time.unix_time_in_ms}}\n\n\
SEEN = SharedFixture(create_seen, timeout_in_ms = 30000)\n"
    );
    let judge = |params: &str| {
        format!(
            "load(\"shared:seen.star\", \"SEEN\")\n\n\
def probe(ctx: ProbeContext{params}) -> Verdict:\n    found = ctx.use_shared_fixture(SEEN)\n    if not found.is_ok:\n        return Verdict.Unknown(found.error.message)\n    if found.value[\"time\"] != ctx.current_time.unix_time_in_ms:\n        return Verdict.Unknown(\"another time\")\n    return Verdict.Fail(found.value[\"printed\"])\n\n\
def main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
        )
    };
    let a = judge(", FOO: str");
    let b = judge("");
    let dir = fixture_project(
        &[("a", &a), ("b", &b)],
        &[(".oughta/shared/seen.star", &star)],
    );
    let p = dir.path();
    let mut seen = std::collections::BTreeSet::new();
    for targets in [vec!["a"], vec!["b"], vec![]] {
        let mut cmd = oughta(p);
        cmd.arg("run").args(&targets).args(["--format", "json"]);
        cmd.env("FOO", "secret");
        let out = cmd.output().unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        for row in v["oughts"].as_array().unwrap() {
            assert_eq!(row["verdict"], "FAIL", "{v}");
            seen.insert(row["reason"].as_str().unwrap().to_string());
        }
    }
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(!seen.iter().any(|s| s.contains("secret")), "{seen:?}");
}
