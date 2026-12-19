use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn guide_cues_and_probes_page() {
    let text = help("guide/cues-and-probes");
    assert_has(
        "guide/cues-and-probes",
        &text,
        &[
            "- **Cue:**",
            "Fixed 1-second timeout.",
            "- **Probe:**",
            "Timeout `timeout_in_ms`, default 60000.",
            "- **Drill probe:**",
            "def main() -> Rig:",
            ".set_drill_probe(",
            "The cue keeps firing while the last verdict isn't `PASS`",
            "A reading gives `PASS`, `FAIL`, `UNKNOWN` or `ERROR`.",
            "A drill gives `DRILL PASS`, `DRILL FAIL`, or `ERROR`",
        ],
    );
}
