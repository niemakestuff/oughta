use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::assert_has;

#[test]
fn help_triage_lists_error_causes() {
    let text = help("triage");
    let error = text
        .split("**`ERROR`**")
        .nth(1)
        .and_then(|t| t.split("\n## ").next())
        .expect("help triage explains ERROR");
    assert_has(
        "help triage's ERROR",
        error,
        &[
            "A runtime error or `fail()` in the rig",
            "Reading `.value` of an `Err` result, or `.error` of an `Ok`",
            "cues have 1 second, probes their `timeout_in_ms` (default 60000), drills 5 seconds per ought",
            "A required environment variable that isn't set",
            "`boundary modified during the run`",
        ],
    );
}
