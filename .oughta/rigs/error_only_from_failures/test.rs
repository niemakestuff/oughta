use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn error_comes_only_from_failures() {
    // ERROR can't be returned or made.
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Error"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Error(\"x\")"),
        "can't be called",
    );
    // A wrongly typed value the static check can't see is ERROR when it's returned.
    let dir = setup("always", &probe_rig("", "    return json.decode(\"1\")"));
    assert_eq!(verdict(dir.path(), &[]).0, "ERROR");
    // fail() is ERROR, with its message.
    let dir = setup("always", &probe_rig("", "    fail(\"boom\")"));
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(reason.contains("boom"), "{reason}");
}
