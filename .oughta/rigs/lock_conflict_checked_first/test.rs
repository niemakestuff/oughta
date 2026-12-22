use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn lock_conflict_checked_first() {
    let dir = locked_project();
    let p = dir.path();
    for text in [
        "format_version: 9\n<<<<<<< ours\nnew: 1\n=======\nnew: 2\n>>>>>>> theirs\n",
        "format_version: [\n<<<<<<< ours\n",
    ] {
        write(p, ".oughta/oughta.lock", text);
        let (code, _, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{text}");
        assert!(err.starts_with("E0501:"), "{text}: {err}");
    }
}
