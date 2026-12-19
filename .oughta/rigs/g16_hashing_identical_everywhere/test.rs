use crate::common;
use crate::helpers::drift::*;
use common::{PASSING_RIG, lock, read, write};

#[test]
fn g16_hashing_identical_everywhere() {
    let dir = common::project();
    let p = dir.path();
    // A folded intent, with CRLF line endings.
    write(
        p,
        "oughts/g.yaml",
        "intent: x\r\ngolden:\r\n  intent: >\r\n    Golden\r\n    thing.\r\n  when: always\r\n",
    );
    write(p, ".oughta/shared/a/b.star", "B = 1\r\n");
    write(p, ".oughta/rigs/golden/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/golden/lib/z.star", "Z = 'z'\n");
    // Neither counts: an empty folder, and a .gitignore pattern that matches z.star only when
    // matched without regard to case.
    std::fs::create_dir_all(p.join(".oughta/rigs/golden/empty")).unwrap();
    write(p, ".gitignore", ".oughta/rigs/golden/lib/Z.star\n");
    lock(p, &[]);
    assert_eq!(
        rig_hash(p, "golden"),
        "sha256:a9a00ad3025ad97e288f64267ffedf2efe154e053c808de1287fbabc8c6c783c"
    );
    let text = read(p, ".oughta/oughta.lock");
    assert!(
        text.contains("intent_hash: \"sha256:e02d49db68a024f4a4cc6e87abe21256bdc8b560ec788239b9772175d2adca8c\""),
        "{text}"
    );
    assert!(
        text.contains(
            "when_hash: \"sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd\""
        ),
        "{text}"
    );
}
