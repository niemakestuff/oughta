use crate::common;
use crate::helpers::run_behaviors::*;
use common::oughta;

#[test]
fn cue_skip_counts_for_boundary_changes() {
    // The cue changes the spec, then says not now; the probe would pass.
    let rig = "def cue(ctx: CueContext, OUGHTA_FIRE: str = \"\") -> bool:\n    if OUGHTA_FIRE != \"yes\":\n        ctx.run_command([\"git\", \"config\", \"--file\", \"oughts/touched.txt\", \"a.b\", \"c\"])\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n";
    let dir = project(&spec(&[("x", "sometimes")], ""), &[("x", rig)]);
    let p = dir.path();
    locked(p, &["x"]);
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_FIRE", "yes")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let last = std::fs::read_to_string(p.join(".oughta/rigs/x/state/last.json")).unwrap();
    let (code, v) = json(p, &["run"]);
    let x = row(&v, "x");
    assert_eq!(
        (code, x["verdict"].as_str(), x["reason"].as_str()),
        (1, Some("ERROR"), Some("boundary modified during the run")),
        "{x}"
    );
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/rigs/x/state/last.json")).unwrap(),
        last,
        "nothing recorded"
    );
}
