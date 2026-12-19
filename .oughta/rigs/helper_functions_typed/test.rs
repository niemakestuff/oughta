use crate::common;
use crate::helpers::rig_runtime::*;
use common::{drift_of, oughta, unlocked, write};

#[test]
fn helper_functions_typed() {
    // A function nested in another one.
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext) -> Verdict:\n    def inner(n) -> int:\n        return n\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
        "parameter `n` of `inner` has no type annotation",
    );
    // A function in a shared file.
    let dir = unlocked(
        "always",
        "load(\"shared:h.star\", \"helper\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/shared/h.star",
        "def helper(n: int):\n    return n\n",
    );
    let out = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(".oughta/shared/h.star:1: `helper` has no return type"),
        "{text}"
    );
}
