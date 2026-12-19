use crate::common;
use crate::helpers::rig::*;
use common::{lock, oughta, unlocked};

#[test]
fn types_are_required() {
    let missing_param = "def judge(n) -> Verdict:\n    return Verdict.Pass\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return judge(1)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    assert_broken("always", missing_param, "rig.star:1");
    assert_broken("always", missing_param, "no type annotation");
    let missing_return = "def judge(n: int):\n    return Verdict.Pass\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return judge(1)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    assert_broken("always", missing_return, "no return type");
    // A type error the static checker sees, though the line never runs.
    let type_error = "def judge(n: int) -> Verdict:\n    return Verdict.Pass\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    if False:\n        return judge(\"one\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    assert_broken("always", type_error, "rig.star:6");
    // Every command that computes drift sees it.
    let dir = unlocked("always", type_error);
    let p = dir.path();
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("BROKEN"), "{out}");
    for cmd in ["run", "drill"] {
        let out = oughta(p).arg(cmd).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{cmd}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("BROKEN"),
            "{cmd}"
        );
    }
}
