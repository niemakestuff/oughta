use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::assert_has;

#[test]
fn help_triage_explains_what_isnt_a_verdict() {
    let text = help("triage");
    let not = text
        .split("\n## Not a verdict\n")
        .nth(1)
        .and_then(|t| t.split("\n## ").next())
        .expect("help triage has Not a verdict");
    assert_has(
        "help triage's Not a verdict",
        not,
        &[
            "**Drift**",
            "**`no reading under the current rig`**",
            "`oughta run NAME --skip-cue`",
            "**`being read by another run`**",
            "**`DRILL FAIL`**",
        ],
    );
    let table = text
        .split("\n## Deciding who is wrong\n")
        .nth(1)
        .expect("help triage has Deciding who is wrong");
    assert_has(
        "help triage's table",
        table,
        &[
            "| Finding | Action |",
            "| The subject breaks the intent |",
            "| The rig checks less, more or something else than the intent |",
            "| The intent is ambiguous or no longer what the human wants |",
            "| The environment",
        ],
    );
}
