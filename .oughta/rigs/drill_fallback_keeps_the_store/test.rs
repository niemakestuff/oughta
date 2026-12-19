use crate::helpers::design_and_mechanisms::*;

#[test]
fn drill_fallback_keeps_the_store() {
    // No drill probe: oughta drill takes a real reading, which sees and keeps state.
    // It passes when OUGHTA_V is pass, and fails with what it saw otherwise.
    let rig = probe_rig(
        "[int], OUGHTA_V: str = \"fail\"",
        "    before = ctx.read_store()\n    ctx.write_store((before or 0) + 1)\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"%s %s\" % (before, ctx.previous_reading != None))",
    );
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    assert_eq!(verdict(p, "x", &["drill"], &[]).1, "None False");
    assert_eq!(verdict(p, "x", &["drill"], &[]).1, "1 True");
    // A PASS keeps its write too.
    assert_eq!(
        verdict(p, "x", &["drill"], &[("OUGHTA_V", "pass")]).0,
        "PASS"
    );
    assert_eq!(verdict(p, "x", &["drill"], &[]).1, "3 True");
    // A run sees what the drill fallback kept.
    assert_eq!(verdict(p, "x", &["run"], &[]).1, "4 True");
}
