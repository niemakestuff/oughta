use crate::common;
use crate::helpers::docs_behaviors::*;
use common::assert_has;

#[test]
fn help_agents_says_what_done_means() {
    let text = help("agents");
    assert_has(
        "oughta help agents",
        &text,
        &[
            "`oughta run` and `oughta drill` exit 0 only if everything that counts is `PASS` or `DRILL PASS`.",
            "Drift, `FAIL`, `ERROR` and `UNKNOWN` all exit 1.",
            "There is no flag that relaxes this.",
            "Exit 0 is the only \"done\".",
            "Never hand-edit the lock or anything under `state/`.",
            "An ought with drift `OK` and verdict `PASS` is a checked fact. Anything else is a claim: verify it before relying on it.",
        ],
    );
}
