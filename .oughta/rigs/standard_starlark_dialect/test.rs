use crate::common;
use crate::helpers::rig::*;
use common::{oughta, setup};

#[test]
fn standard_starlark_dialect() {
    let wrap = |body: &str| probe_rig("", body);
    assert_broken(
        "always",
        &wrap("    n = 0\n    while n < 3:\n        n += 1\n    return Verdict.Pass"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &wrap("    n = 1\n    return Verdict.Fail(f\"{n}\")"),
        "rig.star:3: f-strings aren't available in rigs; use `%` or `.format()`",
    );
    assert_broken(
        "always",
        &wrap("    try:\n        n = 1\n    except:\n        n = 2\n    return Verdict.Pass"),
        "BROKEN",
    );
    // Recursion is stopped when it happens.
    let recursive = "def down(n: int) -> int:\n    if n == 0:\n        return 0\n    return down(n - 1)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    down(3)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", recursive);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(reason.contains("`down` calls itself"), "{reason}");
    // `oughta help rig` tells agents, who write Python by habit.
    let out = oughta(dir.path()).args(["help", "rig"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    for rule in [
        "No `while`",
        "no recursion",
        "no `try`/`except`",
        "no f-strings",
    ] {
        assert!(text.contains(rule), "help rig lacks {rule}");
    }
}
