use crate::common;
use crate::helpers::rig_runtime::*;
use common::{lock, unlocked};

#[test]
fn lock_names_first_mismatch() {
    let dir = unlocked(
        "always",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]"),
    );
    let (code, out) = lock(dir.path(), &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("drill case 2 expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(!out.contains("case 3"), "{out}");
}
