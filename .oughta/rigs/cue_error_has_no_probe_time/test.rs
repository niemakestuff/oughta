use crate::helpers::run_behaviors::*;

#[test]
fn cue_error_has_no_probe_time() {
    let rig = "def cue(ctx: CueContext) -> bool:\n    fail(\"cue broke\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n";
    let dir = project(&spec(&[("n", "when asked")], ""), &[("n", rig)]);
    let p = dir.path();
    locked(p, &[]);
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(n["verdict"], "ERROR", "{n}");
    assert!(n["probe_ms"].is_null() && n["cue_ms"].is_u64(), "{n}");
    let out = go(p, &["run"]).stdout;
    let (line, _) = line_of(&out, "✗", "ERROR", "n");
    assert_eq!(line, "✗ ERROR    n", "{out}");
}
