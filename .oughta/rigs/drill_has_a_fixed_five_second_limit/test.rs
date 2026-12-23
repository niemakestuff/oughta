use crate::common;
use crate::helpers::exit_and_output::*;
use common::{human, lock, write};
use std::time::Instant;

#[test]
fn drill_has_a_fixed_five_second_limit() {
    // Each case takes 2 seconds: well under the limit, but three of them aren't.
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    ctx.run_command({})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail), (3, Verdict.Fail)])\n",
        sleep_cmd("\"2\"")
    );
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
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
fn drill_limit_ignores_a_shorter_rig_timeout() {
    // The probe may take 300 ms, but the drill cases still get the full 5 seconds: two cases of
    // 1 second each pass.
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Pass

def case(ctx: ProbeContext, param: int) -> Verdict:
    ctx.run_command({})
    if param == 1:
        return Verdict.Pass
    return Verdict.Fail(\"no\")

def main() -> Rig:
    return Rig().probe(probe, timeout_in_ms = 300).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])
",
        sleep_cmd("\"1\"")
    );
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t
x:
  intent: X.
  checked: always
",
    );
    write(p, ".oughta/rigs/x/rig.star", &rig);
    // It exits 1 only because x isn't locked yet.
    let (code, out) = human(p, &["drill", "--drift", "MISSING"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✓ DRILL PASS x"), "{out}");
    assert!(!out.contains("drill timeout"), "{out}");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("drill timeout"), "{out}");
}
