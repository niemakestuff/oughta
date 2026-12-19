use crate::helpers::run_behaviors::*;

#[test]
fn cue_error_is_error_reading() {
    let dir = project(
        &spec(&[("x", "on request"), ("y", "on request")], ""),
        &[
            (
                "x",
                "def cue(ctx: CueContext) -> bool:\n    fail(\"cue broke\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"probe ran\")\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
            ),
            (
                "y",
                "def cue(ctx: CueContext) -> bool:\n    return [True][3]\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"probe ran\")\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
            ),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 1);
    for (name, why) in [("x", "cue broke"), ("y", "out of bound")] {
        let r = row(&v, name);
        assert_eq!(r["verdict"], "ERROR", "{r}");
        let reason = r["reason"].as_str().unwrap();
        assert!(reason.contains(why) && !reason.contains("probe ran"), "{r}");
        assert!(r["probe_ms"].is_null(), "the probe didn't run: {r}");
    }
}
