use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn nested_functions_of_the_same_name_are_not_recursion() {
    // Two different nested `h`, one calling the other through `b`.
    let rig = "def a() -> int:\n    def h() -> int:\n        return b()\n    return h()\n\ndef b() -> int:\n    def h() -> int:\n        return 1\n    return h()\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"got %d\" % a())\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "got 1".into()));
    // The same nested function on the stack twice is still recursion.
    let rig = "def a(n: int) -> int:\n    def h(m: int) -> int:\n        if m == 0:\n            return 0\n        return a(m - 1)\n    return h(n)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"got %d\" % a(2))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(reason.contains("calls itself"), "{reason}");
}
