use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn no_anyway_hint_for_broken() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    locked(p, &[]);
    write(p, ".oughta/rigs/x/rig.star", "def main(\n");
    for command in ["run", "drill"] {
        let o = go(p, &[command]);
        assert_eq!(o.code, 1);
        let (_, after) = line_of(&o.stdout, "!", "BROKEN", "x");
        assert!(
            after[0].starts_with("           E0205: x is BROKEN: ")
                && after[0].ends_with("Fix .oughta/rigs/x/, then run: oughta lock x"),
            "{}",
            o.stdout
        );
        assert!(!o.stdout.contains("anyway"), "{command}: {}", o.stdout);
    }
}
