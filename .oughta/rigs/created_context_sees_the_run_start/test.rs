use crate::common;
use crate::helpers::design_and_mechanisms::*;

#[test]
fn created_context_sees_the_run_start() {
    // x counts its readings in its store, passes only when OUGHTA_X is pass, and writes the
    // marker x.done as it ends. meta waits for that marker (and a second more) before it looks,
    // so x's reading of the same run is over by then.
    let sleep = common::sleep_cmd(1);
    let x = "def probe(ctx: ProbeContext[int], OUGHTA_X: str) -> Verdict:\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    ctx.run_command([\"git\", \"config\", \"--file\", \"x.done\", \"a.b\", \"c\"])\n    if OUGHTA_X == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let meta = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    for i in range(60):\n        if ctx.read_file(\"x.done\").is_ok:\n            break\n        ctx.run_command({sleep})\n    if not ctx.read_file(\"x.done\").is_ok:\n        return Verdict.Unknown(\"x never finished\")\n    ctx.run_command({sleep})\n    c = ctx.create_context_for_rig(\"x\")\n    p = c.previous_reading\n    seen = \"none\"\n    if p != None and p.verdict_kind == Verdict.Pass:\n        seen = \"pass\"\n    elif p != None:\n        seen = \"not pass\"\n    return Verdict.Fail(\"%s %s\" % (seen, c.read_store()))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 120000)\n"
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
