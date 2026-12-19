use crate::common;
use crate::helpers::state::*;
use common::{human, json};

#[test]
fn cue_and_probe_are_timed_separately() {
    let rig = format!(
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe, timeout_in_ms = 60000)\n",
        sleep_cmd("\"1\"")
    );
    let dir = one("on every run", &rig);
    let p = dir.path();
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 0, "{v}");
    let row = &v["oughts"][0];
    let (cue_ms, probe_ms) = (
        row["cue_ms"].as_u64().unwrap(),
        row["probe_ms"].as_u64().unwrap(),
    );
    assert!(cue_ms < 1000 && probe_ms >= 1000, "{row}");
    let line = &history(p)[0];
    assert!(line["cue_ms"].as_u64().unwrap() < 1000, "{line}");
    assert!(line["probe_ms"].as_u64().unwrap() >= 1000, "{line}");
    let summary = v["summary"].as_str().unwrap();
    let total: f64 = summary
        .rsplit(" · ")
        .next()
        .and_then(|t| t.strip_suffix("s total"))
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("{summary}"));
    assert!(total >= 1.0, "{summary}");
    // Human output: probe time; the cue time only with --verbose.
    let (_, out) = human(p, &["run"]);
    let first = out.lines().next().unwrap();
    let shown: f64 = first
        .split_whitespace()
        .last()
        .and_then(|w| w.strip_suffix('s'))
        .and_then(|w| w.parse().ok())
        .unwrap_or_else(|| panic!("{out}"));
    assert!(shown >= 1.0, "{out}");
    assert!(!out.contains(" · cue "), "{out}");
    let (_, out) = human(p, &["run", "-v"]);
    assert!(out.contains(" · cue ") && out.contains("ms"), "{out}");
}
