use crate::common;
use crate::helpers::rig::*;
use common::{lock, unlocked, write};

#[test]
fn load_paths_start_from_folder_roots() {
    let rig = "load(\"lib/a.star\", \"A\")\nload(\"shared:util/s.star\", \"S\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(A + \" \" + S)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = unlocked("always", rig);
    let p = dir.path();
    // From lib/a.star, "lib/b.star" still starts at the rig folder's root.
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/b.star\", \"B\")\nA = \"a\" + B\n",
    );
    write(p, ".oughta/rigs/x/lib/b.star", "B = \"b\"\n");
    // In shared/, a plain relative load starts at .oughta/shared/.
    write(
        p,
        ".oughta/shared/util/s.star",
        "load(\"t.star\", \"T\")\nS = \"s\" + T\n",
    );
    write(p, ".oughta/shared/t.star", "T = \"t\"\n");
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "ab st".into()));
    // `..` and absolute paths never leave the folder.
    for path in ["../y/h.star", "shared:../rigs/x/lib/b.star", "/tmp/h.star"] {
        let bad = format!(
            "load(\"{path}\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        );
        assert_broken("always", &bad, "without `..` or absolute paths");
    }
}
