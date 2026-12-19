use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn main_builds_the_rig() {
    assert_broken("always", PASS_PROBE, "no main()");
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> int:\n    return 1\n"),
        "must return a Rig",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main(n: int) -> Rig:\n    return Rig().set_probe(probe)\n"),
        "main()",
    );
    // A repeated method, with its location.
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_probe(probe)\n"
        ),
        "called twice",
    );
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_probe(probe)\n"
        ),
        "rig.star:5",
    );
    // A multi-line chain in parentheses is fine.
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return (\n        Rig()\n        .set_probe(probe)\n    )\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}
