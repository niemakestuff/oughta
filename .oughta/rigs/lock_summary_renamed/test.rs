use crate::common;
use common::{PASSING_RIG, lock, write};

const RELAY: &str = "Requirement changes to relay to the human, in plain words:\n";

#[test]
fn lock_summary_renamed() {
    let dir = common::project();
    let p = dir.path();
    let spec = |names: [&str; 4]| {
        format!(
            "intent: Top.\n{}:\n  intent: First thing.\n  checked: always\n{}:\n  intent: Second thing.\n  checked: always\n{}:\n  intent: Third thing.\n  checked: always\n{}:\n  intent: Fourth thing.\n  checked: always\n  wip: false\n",
            names[0], names[1], names[2], names[3]
        )
    };
    write(p, "oughts/top.yaml", &spec(["one", "two", "three", "four"]));
    for n in ["one", "two", "three", "four"] {
        write(p, &format!(".oughta/rigs/{n}/rig.star"), PASSING_RIG);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    // `one` and `three` renamed with their rig folders, `two` removed, `five` added, `four` made
    // WIP: the renames are listed between Deactivated and Removed, in spec order of the new names.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nthird:\n  intent: Third thing.\n  checked: always\nfirst:\n  intent: First thing.\n  checked: always\nfive:\n  intent: Fifth thing.\n  checked: always\nfour:\n  intent: Fourth thing.\n  checked: always\n  wip: true\n",
    );
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/first")).unwrap();
    std::fs::rename(p.join(".oughta/rigs/three"), p.join(".oughta/rigs/third")).unwrap();
    write(p, ".oughta/rigs/five/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with(&format!(
            "{RELAY}  Added:\n    five: Fifth thing. (checked: always)\n  Deactivated (marked WIP, no longer checked):\n    four: Fourth thing. (checked: always)\n  Renamed:\n    three to third\n    one to first\n  Removed:\n    two\n"
        )),
        "{out}"
    );
    // A rename alone is still listed.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nthird:\n  intent: Third thing.\n  checked: always\nfirst:\n  intent: First thing.\n  checked: always\nfifth:\n  intent: Fifth thing.\n  checked: always\nfour:\n  intent: Fourth thing.\n  checked: always\n  wip: true\n",
    );
    std::fs::rename(p.join(".oughta/rigs/five"), p.join(".oughta/rigs/fifth")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with(&format!("{RELAY}  Renamed:\n    five to fifth\n")),
        "{out}"
    );
    // Two removed entries with the same intent and checked: neither is paired.
    let dir = common::project();
    let p = dir.path();
    let same = |a: &str, b: &str| {
        format!(
            "intent: Top.\n{a}:\n  intent: Same thing.\n  checked: always\n{b}:\n  intent: Same thing.\n  checked: always\n"
        )
    };
    write(p, "oughts/top.yaml", &same("one", "two"));
    for n in ["one", "two"] {
        write(p, &format!(".oughta/rigs/{n}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: Same thing.\n  checked: always\n",
    );
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/uno")).unwrap();
    std::fs::remove_dir_all(p.join(".oughta/rigs/two")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with(&format!(
            "{RELAY}  Added:\n    uno: Same thing. (checked: always)\n  Removed:\n    one\n    two\n"
        )),
        "{out}"
    );
    // Two added oughts with the same intent and checked as one removed entry: neither is paired.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: Same thing.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    write(p, "oughts/top.yaml", &same("uno", "dos"));
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/uno")).unwrap();
    write(p, ".oughta/rigs/dos/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with(&format!(
            "{RELAY}  Added:\n    uno: Same thing. (checked: always)\n    dos: Same thing. (checked: always)\n  Removed:\n    one\n"
        )),
        "{out}"
    );
}
