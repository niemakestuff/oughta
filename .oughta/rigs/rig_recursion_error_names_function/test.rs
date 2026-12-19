use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, setup, unlocked, write};

#[test]
fn rig_recursion_error_names_function() {
    // Calling itself directly.
    let rig = "def down(n: int) -> int:\n    if n == 0:\n        return 0\n    return down(n - 1)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    down(3)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(
        reason.contains(
            "`down` calls itself; Starlark has no recursion, so use a `for` loop over a finite range"
        ),
        "{reason}"
    );
    // Calling itself through another function is recursion too.
    let rig = "def a(n: int) -> int:\n    if n == 0:\n        return 0\n    return b(n)\n\ndef b(n: int) -> int:\n    return a(n - 1)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    a(3)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(
        reason.contains(
            "`a` calls itself; Starlark has no recursion, so use a `for` loop over a finite range"
        ),
        "{reason}"
    );
    // Functions of the same name in different files are different functions.
    let dir = unlocked(
        "always",
        "load(\"lib/h.star\", lib_helper = \"helper\")\n\ndef helper() -> str:\n    return lib_helper()\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(helper())\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/h.star",
        "def helper() -> str:\n    return \"from lib\"\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "from lib".into()));
}
