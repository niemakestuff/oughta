use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn lock_summary_order() {
    let names = ["zeta", "alpha", "mid", "beta"];
    let dir = locked(&[
        ("zeta", "Z."),
        ("alpha", "A."),
        ("mid", "M."),
        ("beta", "B."),
    ]);
    let p = dir.path();
    // Edit the prose of two, the rigs of two others, and add two.
    let mut spec = String::from("intent: Top.\n");
    for (name, intent) in [
        ("zeta", "Z2."),
        ("alpha", "A2."),
        ("mid", "M."),
        ("beta", "B."),
        ("new_z", "NZ."),
        ("new_a", "NA."),
    ] {
        spec.push_str(&format!("{name}:\n  intent: {intent}\n  checked: always\n"));
    }
    write(p, "oughts/top.yaml", &spec);
    // new_z and mid load the rig after them, which lock handles first: spec order still holds.
    let loads = |other: &str| format!("load(\"rig:{other}\", other = \"probe\")\n{PASSING_RIG}");
    write(p, ".oughta/rigs/new_z/rig.star", &loads("new_a"));
    write(p, ".oughta/rigs/new_a/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/mid/rig.star", &loads("beta"));
    write(
        p,
        ".oughta/rigs/beta/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let summary = out.split_once("\n\n").unwrap().1;
    assert_eq!(
        summary,
        "Requirement changes to relay to the human, in plain words:\n  Added:\n    new_z: NZ. (checked: always)\n    new_a: NA. (checked: always)\n  Changed:\n    zeta: Z2. (checked: always)\n    alpha: A2. (checked: always)\nRig changed, intent unchanged: mid, beta. Check that each rig still checks its whole intent.\nIntent or checked changed, rig unchanged: zeta, alpha\n"
    );
    // Removed: in name order, whatever the spec order was.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nnew_a:\n  intent: NA.\n  checked: always\n",
    );
    for name in names {
        std::fs::remove_dir_all(p.join(format!(".oughta/rigs/{name}"))).unwrap();
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with("  Removed:\n    alpha\n    beta\n    mid\n    new_z\n    zeta\n"),
        "{out}"
    );
}
