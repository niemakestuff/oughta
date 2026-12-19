use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, read, unlocked, write};

#[test]
fn rig_each_file_evaluated_once() {
    let dir = unlocked(
        "always",
        "load(\"lib/a.star\", \"A\")\nload(\"lib/b.star\", \"B\")\nload(\"lib/c.star\", \"C\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"%s %s %s\" % (A, B, C))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/c.star\", \"C\")\nA = \"a\" + C\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/b.star",
        "load(\"lib/c.star\", \"C\")\nB = \"b\" + C\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/c.star",
        "print(\"c evaluated\")\nC = \"c\"\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "ac bc c".into()));
    let printed = read(p, ".oughta/rigs/x/state/last.output");
    assert_eq!(printed.matches("c evaluated").count(), 1, "{printed}");
}
