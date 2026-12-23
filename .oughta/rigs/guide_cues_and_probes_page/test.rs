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
            ".drill_probe(",
            "The cue keeps firing while the last verdict isn't `PASS`",
            "A reading gives `PASS`, `FAIL`, `UNKNOWN` or `ERROR`.",
            "A drill gives `DRILL PASS`, `DRILL FAIL`, or `ERROR`",
        ],
    );
}

/// The guide's rig, with a probe that reads the humidity from `HUMIDITY` instead of a sensor hub,
/// does what the page says: its cue looks on the first run, skips for 15 minutes after a `PASS`,
/// and keeps looking while the last verdict isn't `PASS`.
#[test]
fn guide_cues_and_probes_page_example_cue() {
    use crate::helpers::rig_behaviors::{rig_examples, run_row};
    let examples = rig_examples("guide/cues-and-probes");
    assert_eq!(examples.len(), 1);
    let (head, rest) = examples[0].split_once("def measure(").unwrap();
    let (_, tail) = rest.split_once("def measure_case(").unwrap();
    let rig = format!(
        "{head}def measure(ctx: ProbeContext, HUMIDITY: str) -> Verdict:\n    return judge(int(HUMIDITY))\n\ndef measure_case({tail}"
    );
    let dir = common::project();
    let p = dir.path();
    let name = "greenhouse_humidity";
    common::write(
        p,
        "oughts/greenhouse.yaml",
        "intent: The greenhouse.\n\ngreenhouse_humidity:\n  intent: Greenhouse humidity is between 60% and 80%.\n  checked: every 15 minutes\n",
    );
    common::write(p, &format!(".oughta/rigs/{name}/rig.star"), &rig);
    let (code, out) = common::lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    // Whether the probe ran (`read`) or the cue skipped it (`skipped`), and the verdict.
    let reading = |humidity: &str| {
        let (_, row) = run_row(p, name, &[name], &[("HUMIDITY", humidity)]);
        let text = |key: &str| row[key].as_str().unwrap_or("").to_string();
        (text("result"), text("verdict"))
    };
    let seen = |result: &str, verdict: &str| (result.to_string(), verdict.to_string());
    // The last reading, moved back by more than 15 minutes.
    let age = || {
        let last = p.join(format!(".oughta/rigs/{name}/state/last.json"));
        let mut json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&last).unwrap()).unwrap();
        json["read_at"] = "2000-01-01T00:00:00Z".into();
        std::fs::write(&last, json.to_string()).unwrap();
    };
    // Never read: it looks.
    assert_eq!(reading("70"), seen("read", "PASS"));
    // Right after a PASS: it skips, whatever the humidity is now.
    assert_eq!(reading("50"), seen("skipped", "PASS"));
    // A PASS more than 15 minutes old: it looks.
    age();
    assert_eq!(reading("50"), seen("read", "FAIL"));
    // Right after a FAIL: it looks again.
    assert_eq!(reading("50"), seen("read", "FAIL"));
    assert_eq!(reading("70"), seen("read", "PASS"));
    assert_eq!(reading("70"), seen("skipped", "PASS"));
}
