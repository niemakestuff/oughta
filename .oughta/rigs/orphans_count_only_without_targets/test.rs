use crate::common;
use crate::helpers::exit_and_output::*;
use common::{PASSING_RIG, human, write};

#[test]
fn orphans_count_only_without_targets() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    write(p, ".oughta/rigs/gone/rig.star", PASSING_RIG);
    for command in ["run", "drill"] {
        let (code, out) = human(p, &[command]);
        assert_eq!(code, 1, "{command}: {out}");
        assert!(out.contains("! ORPHAN") && out.contains("gone"), "{out}");
        let (code, out) = human(p, &[command, "x"]);
        assert_eq!(code, 0, "{command} x: {out}");
        assert!(!out.contains("gone"), "{out}");
    }
}
