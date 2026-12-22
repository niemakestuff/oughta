use crate::common::{json, lock, sleep_cmd, status_text, unlocked, write};
use crate::helpers::shared_fixtures::*;

/// `.oughta/shared/count.star`: `COUNTED`, whose value holds the run's time, counted in
/// `count.txt` each time it's created.
fn count_star() -> String {
    format!(
        "def create_count(ctx: SharedFixtureContext) -> dict[str, int]:\n    done = ctx.run_command({})\n    if not done.is_ok or done.value.exit_code != 0:\n        fail(\"couldn't count\")\n    return {{\"time\": ctx.current_time.unix_time_in_ms}}\n\n\
COUNTED = SharedFixture(create_count, timeout_in_ms = 30000)\n",
        append_cmd()
    )
}

const SAME_TIME: &str = "Verdict.Pass if value[\"time\"] == ctx.current_time.unix_time_in_ms else Verdict.Fail(\"value %r\" % value)";

#[test]
fn shared_fixture_created_once_per_run() {
    let counted = fixture_rig("count.star", "COUNTED", SAME_TIME, 30000);
    // The value is frozen: changing it is an error.
    let changed = fixture_rig(
        "count.star",
        "COUNTED",
        "Verdict.Pass if value.update({\"time\": 0}) == None else Verdict.Fail(\"changed\")",
        30000,
    );
    // A context made with create_context_for_rig uses the run's fixtures too.
    let through_a = "load(\"rig:a\", a_probe = \"probe\")\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return a_probe(ctx.create_context_for_rig(\"a\"))\n\n\
def main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n";
    let rigs: Vec<(&str, &str)> = vec![
        ("a", &counted),
        ("b", &counted),
        ("c", &counted),
        ("d", &counted),
        ("e", &counted),
        ("f", &changed),
        ("y", through_a),
    ];
    let star = count_star();
    let dir = fixture_project(&rigs, &[(".oughta/shared/count.star", &star)]);
    let p = dir.path();
    assert_eq!(created(p), 0, "locking creates no fixture");
    for run in 1..=2 {
        let (code, found) = readings(p, &[]);
        assert_eq!(code, 1, "{found:?}");
        for name in ["a", "b", "c", "d", "e", "y"] {
            assert_eq!(found[name].0, "PASS", "{name}: {found:?}");
        }
        assert_eq!(found["f"].0, "ERROR", "{found:?}");
        assert!(
            found["f"].1.to_lowercase().contains("immutable")
                || found["f"].1.to_lowercase().contains("frozen"),
            "{found:?}"
        );
        // Created once per run, whoever asks first.
        assert_eq!(created(p), run, "{found:?}");
    }
}

#[test]
fn shared_fixture_error_same_for_every_probe() {
    let star = format!(
        "def create_failing(ctx: SharedFixtureContext) -> str:\n    ctx.run_command({})\n    fail(\"the site is down\")\n    return \"\"\n\n\
FAILING = SharedFixture(create_failing, timeout_in_ms = 30000)\n\n\
def create_pair(ctx: SharedFixtureContext) -> dict[str, typing.Any]:\n    return {{\"pair\": (1, 2)}}\n\n\
NOT_JSON = SharedFixture(create_pair, timeout_in_ms = 30000)\n",
        append_cmd()
    );
    let failing = fixture_rig("errors.star", "FAILING", "Verdict.Pass", 30000);
    let not_json = fixture_rig("errors.star", "NOT_JSON", "Verdict.Pass", 30000);
    let rigs: Vec<(&str, &str)> = vec![
        ("a", &failing),
        ("b", &failing),
        ("c", &failing),
        ("d", &not_json),
        ("e", &not_json),
    ];
    let dir = fixture_project(&rigs, &[(".oughta/shared/errors.star", &star)]);
    let p = dir.path();
    let (code, found) = readings(p, &[]);
    assert_eq!(code, 1);
    for name in ["a", "b", "c"] {
        assert_eq!(found[name].0, "UNKNOWN", "{found:?}");
        assert!(found[name].1.starts_with("Failed: "), "{found:?}");
        assert!(found[name].1.contains("the site is down"), "{found:?}");
        assert_eq!(found[name].1, found["a"].1, "{found:?}");
    }
    for name in ["d", "e"] {
        assert_eq!(found[name].0, "UNKNOWN", "{found:?}");
        assert!(found[name].1.starts_with("Failed: "), "{found:?}");
        assert!(found[name].1.contains("JSON"), "{found:?}");
        assert_eq!(found[name].1, found["d"].1, "{found:?}");
    }
    assert_eq!(created(p), 1, "{found:?}");
}

#[test]
fn shared_fixture_timeouts() {
    // The same function, declared twice: two fixtures, one with too little time.
    let star = format!(
        "def create_slowly(ctx: SharedFixtureContext) -> int:\n    ctx.run_command({})\n    ctx.run_command({})\n    return 1\n\n\
TOO_SLOW = SharedFixture(create_slowly, timeout_in_ms = 1000)\n\n\
SLOW = SharedFixture(create_slowly, timeout_in_ms = 30000)\n",
        sleep_cmd(3),
        append_cmd()
    );
    let too_slow = fixture_rig("slow.star", "TOO_SLOW", "Verdict.Pass", 30000);
    // A probe's own limit holds while it waits; the fixture is still created for the others.
    let impatient = fixture_rig("slow.star", "SLOW", "Verdict.Pass", 1000);
    let patient = fixture_rig(
        "slow.star",
        "SLOW",
        "Verdict.Pass if value == 1 else Verdict.Fail(\"value %r\" % value)",
        30000,
    );
    let rigs: Vec<(&str, &str)> = vec![
        ("a", &too_slow),
        ("b", &too_slow),
        ("c", &impatient),
        ("d", &patient),
    ];
    let dir = fixture_project(&rigs, &[(".oughta/shared/slow.star", &star)]);
    let p = dir.path();
    let (code, found) = readings(p, &[]);
    assert_eq!(code, 1);
    for name in ["a", "b"] {
        assert_eq!(found[name].0, "UNKNOWN", "{found:?}");
        assert!(found[name].1.starts_with("TimedOut: "), "{found:?}");
        assert!(found[name].1.contains("TOO_SLOW"), "{found:?}");
    }
    assert_eq!(found["a"].1, found["b"].1);
    assert_eq!(found["c"], ("ERROR".into(), "timeout".into()), "{found:?}");
    assert_eq!(found["d"].0, "PASS", "{found:?}");
    assert_eq!(created(p), 1, "{found:?}");
}

#[test]
fn shared_fixture_misuse_broken() {
    let fixture = "def create_value(ctx: SharedFixtureContext) -> int:\n    return 1\n\nVALUE = SharedFixture(create_value, timeout_in_ms = 1000)\n";
    let probe = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n";
    let uses = "load(\"shared:f.star\", \"VALUE\")\n\n";
    for (checked, shared, rig, why) in [
        // Declared in a rig.
        (
            "always",
            "",
            format!("{fixture}\n{probe}def main() -> Rig:\n    return Rig().probe(probe)\n"),
            "SharedFixture is declared only in .oughta/shared/",
        ),
        // Used by a cue.
        (
            "daily",
            fixture,
            format!(
                "{uses}def cue(ctx: CueContext) -> bool:\n    return ctx.use_shared_fixture(VALUE).is_ok\n\n{probe}def main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
            ),
            "use_shared_fixture",
        ),
        // Given something else.
        (
            "always",
            fixture,
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass if ctx.use_shared_fixture(\"VALUE\").is_ok else Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n".to_string(),
            "Expected type `SharedFixture` but got `str`",
        ),
        // A creating function that reads what a SharedFixtureContext doesn't have.
        (
            "always",
            "def create_value(ctx: SharedFixtureContext) -> str:\n    return ctx.ought_name\n\nVALUE = SharedFixture(create_value, timeout_in_ms = 1000)\n",
            format!("{uses}{probe}def main() -> Rig:\n    return Rig().probe(probe)\n"),
            "ought_name",
        ),
        // A creating function typed as a probe.
        (
            "always",
            "def create_value(ctx: ProbeContext) -> int:\n    return 1\n\nVALUE = SharedFixture(create_value, timeout_in_ms = 1000)\n",
            format!("{uses}{probe}def main() -> Rig:\n    return Rig().probe(probe)\n"),
            "SharedFixtureContext",
        ),
        // No time limit.
        (
            "always",
            "def create_value(ctx: SharedFixtureContext) -> int:\n    return 1\n\nVALUE = SharedFixture(create_value)\n",
            format!("{uses}{probe}def main() -> Rig:\n    return Rig().probe(probe)\n"),
            "timeout_in_ms",
        ),
    ] {
        let dir = unlocked(checked, &rig);
        let p = dir.path();
        if !shared.is_empty() {
            write(p, ".oughta/shared/f.star", shared);
        }
        let text = status_text(p);
        assert!(
            text.contains("BROKEN") && text.contains(why),
            "expected BROKEN with `{why}` for:\n{shared}\n{rig}\n{text}"
        );
    }
}

#[test]
fn shared_fixture_never_run_by_drills() {
    let star = count_star();
    // A drill probe gets its input only through `param`.
    let drilled = "load(\"shared:count.star\", \"COUNTED\")\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    return Verdict.Pass if ctx.use_shared_fixture(COUNTED).is_ok and param > 0 else Verdict.Fail(\"no\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (0, Verdict.Fail)])\n";
    let counted = fixture_rig("count.star", "COUNTED", SAME_TIME, 30000);
    let dir = crate::common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\n\nx:\n  intent: X.\n  checked: always\n\nz:\n  intent: Z.\n  checked: always\n",
    );
    write(p, ".oughta/shared/count.star", &star);
    write(p, ".oughta/rigs/x/rig.star", drilled);
    write(p, ".oughta/rigs/z/rig.star", &counted);
    let (code, out) = lock(p, &[]);
    assert_ne!(code, 0, "{out}");
    assert!(out.contains("use_shared_fixture"), "{out}");
    // Without a drill probe, `oughta drill` runs the real probe, still without fixtures.
    let (code, v) = json(p, &["drill", "z"]);
    assert_eq!(code, 1, "{v}");
    let row = &v["oughts"][0];
    assert_eq!(row["verdict"], "ERROR", "{v}");
    assert!(
        row["reason"]
            .as_str()
            .unwrap()
            .contains("use_shared_fixture"),
        "{v}"
    );
    assert_eq!(created(p), 0);
}
