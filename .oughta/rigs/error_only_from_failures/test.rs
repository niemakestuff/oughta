use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn error_comes_only_from_failures() {
    // ERROR can't be returned or made.
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Error"),
        "but got `Verdict.Error`",
    );
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Error(\"x\")"),
        "can't be called",
    );
    // Each failure of the rig itself is ERROR, saying which.
    let touch = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo x> oughts\\\\touched.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo x > oughts/touched.txt\"]"
    };
    let spin =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    for (rig, why) in [
        // A wrongly typed value the static check can't see, when it's returned.
        (probe_rig("", "    return json.decode(\"1\")"), "Verdict"),
        (probe_rig("", "    fail(\"boom\")"), "boom"),
        (
            probe_rig("", "    n = [1][2]\n    return Verdict.Pass"),
            "out of bound",
        ),
        (
            probe_rig("", spin).replace("timeout_in_ms = 30000", "timeout_in_ms = 300"),
            "timeout",
        ),
        (
            probe_rig(
                "",
                &format!("    ctx.run_command({touch})\n    return Verdict.Pass"),
            ),
            "boundary modified during the run",
        ),
    ] {
        let dir = setup("always", &rig);
        let (v, reason) = verdict(dir.path(), &[]);
        assert_eq!(v, "ERROR", "{rig}\n{reason}");
        assert!(
            reason.contains(why),
            "expected `{why}` for:\n{rig}\n{reason}"
        );
    }
}
