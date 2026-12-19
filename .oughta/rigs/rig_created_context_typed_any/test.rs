use crate::common;
use common::{lock, oughta, write};
use serde_json::Value;

#[test]
fn created_context_is_typed_any() {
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
        "def probe(ctx: ProbeContext[int]) -> Verdict:\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    // A loaded probe typed ProbeContext[int] takes it, and its members aren't checked statically:
    // a misspelled one is a runtime ERROR, not BROKEN.
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    c = ctx.create_context_for_rig(\"x\")\n    v = other(c)\n    if ctx.ought_name == \"never\":\n        return Verdict.Fail(c.no_such_member)\n    return Verdict.Fail(\"other gave %s\" % v.reason)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    write(p, ".oughta/rigs/meta/rig.star", meta);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["reason"], "other gave x fails", "{v}");
}
