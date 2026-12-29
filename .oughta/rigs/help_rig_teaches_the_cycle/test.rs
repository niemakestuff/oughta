use crate::helpers::agents::*;

#[test]
fn help_rig_teaches_the_cycle() {
    let text = help("rig");
    assert_in_order(
        "rig",
        &text,
        &[
            "oughta status --drift MISSING,STALE,MODIFIED,BROKEN --format json",
            "drill probe",
            "DRILL PASS",
            "oughta drill NAME --drift MISSING",
            "It should `FAIL`",
            "oughta run NAME --skip-cue --drift MISSING -v",
            "oughta lock NAME",
            "oughta run NAME",
        ],
    );
    assert_teaches(
        "rig",
        &text,
        &[
            "What the tool enforces",
            "refuses on any mismatch",
            "`MODIFIED`",
            "`STALE`",
            "Writing rigs in Starlark",
            "Linux, macOS and Windows",
            "while the last verdict isn't `PASS`",
            "The hashing boundary",
            "is protected only when pinned in a file inside them",
        ],
    );
}
