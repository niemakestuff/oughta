use crate::common;
use crate::helpers::exit_and_output::*;
use common::{human, write};

#[test]
fn other_commands_exit_0_unless_error() {
    let dir = one(
        "always",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    assert_eq!(human(p, &["run"]).0, 1);
    for args in [
        &["status"][..],
        &["status", "x"][..],
        &["history"][..],
        &["history", "--stats"][..],
        &["help"][..],
        &["help", "rig"][..],
        &["init"][..],
    ] {
        let (code, out) = human(p, args);
        assert_eq!(code, 0, "{args:?}: {out}");
    }
    // Errors are 2.
    for args in [
        &["status", "nope"][..],
        &["history", "nope"][..],
        &["help", "nope"][..],
    ] {
        assert_eq!(human(p, args).0, 2, "{args:?}");
    }
    write(
        p,
        ".oughta/oughta.lock",
        "format_version: 999\noughts: {}\n",
    );
    assert_eq!(human(p, &["init"]).0, 2);
}
