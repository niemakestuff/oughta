use crate::common;
use crate::helpers::workflow::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn lock_summary_rig_only_changes() {
    let dir = locked_project();
    let p = dir.path();
    for name in ["one", "two"] {
        write(
            p,
            &format!(".oughta/rigs/{name}/rig.star"),
            &format!("{PASSING_RIG}# edited\n"),
        );
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with("\nNo requirement changes to relay to the human.\nRig changed, intent unchanged: one, two. Check that each rig still checks its whole intent.\n"),
        "{out}"
    );
}
