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
        "intent: t\nx:\n  intent: X.\n  checked: always\nmeta:\n  intent: M.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: ProbeContext[int]) -> Verdict:\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    // A loaded probe typed ProbeContext[int] takes it, and its members aren't checked statically:
    // a misspelled one is a runtime ERROR, not BROKEN.
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    c = ctx.create_context_for_rig(\"x\")\n    v = other(c)\n    if ctx.ought_name == \"never\":\n        return Verdict.Fail(c.no_such_member)\n    return Verdict.Fail(\"other gave %s\" % v.reason)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    write(p, ".oughta/rigs/meta/rig.star", meta);
    // Reached when the rig runs, the misspelled member is ERROR, naming it.
    write(
        p,
        "oughts/u.yaml",
        "intent: u\nreached:\n  intent: R.\n  checked: always\n",
    );
    let reached = "def probe(ctx: ProbeContext) -> Verdict:\n    c = ctx.create_context_for_rig(\"x\")\n    return Verdict.Fail(c.no_such_member)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    write(p, ".oughta/rigs/reached/rig.star", reached);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let row = |name: &str| {
        let out = oughta(p)
            .args(["run", name, "--format", "json"])
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        v["oughts"][0].clone()
    };
    let meta = row("meta");
    assert_eq!(meta["reason"], "other gave x fails", "{meta}");
    let reached = row("reached");
    assert_eq!(reached["verdict"], "ERROR", "{reached}");
    assert!(
        reached["reason"]
            .as_str()
            .is_some_and(|r| r.contains("no_such_member")),
        "{reached}"
    );
}
