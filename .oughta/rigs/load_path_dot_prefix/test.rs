use crate::common;
use crate::helpers::rig_checks::*;
use common::{lock, unlocked, write};

#[test]
fn load_path_dot_prefix() {
    // lib.star prints once: both paths name the same file, loaded once.
    let dir = unlocked(
        "always",
        "load(\"./lib.star\", \"H\")\nload(\"lib.star\", \"K\")\nload(\"shared:./s.star\", \"S\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"%d %d %d\" % (H, K, S))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib.star",
        "print(\"lib loaded\")\nH = 1\nK = 2\n",
    );
    write(p, ".oughta/shared/s.star", "S = 3\n");
    assert_eq!(lock(p, &["x"]).0, 0);
    let r = row(p, &[], &[]);
    assert_eq!(r["reason"], "1 2 3", "{r}");
    assert_eq!(r["output"], "lib loaded\n", "{r}");
}
