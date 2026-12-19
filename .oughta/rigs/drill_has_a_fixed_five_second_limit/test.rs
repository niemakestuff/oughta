use crate::common;
use crate::helpers::exit_and_output::*;
use common::{human, lock, write};
use std::time::Instant;

#[test]
fn drill_has_a_fixed_five_second_limit() {
    // Each case takes 2 seconds: well under the limit, but three of them aren't.
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    ctx.run_command({})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 600000).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail), (3, Verdict.Fail)])\n",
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
