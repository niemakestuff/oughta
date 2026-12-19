use crate::common;
use crate::helpers::drift_behaviors::*;
use common::write;

#[test]
fn e0203_stale_says_what_to_rebuild() {
    let dir = hourly_project();
    let p = dir.path();
    for ((spec, what), rebuild) in
        stale_specs()
            .into_iter()
            .zip(["the probe", "the cue", "the probe and the cue"])
    {
        write(p, "oughts/top.yaml", &spec);
        let text = run_text(p);
        let want = format!(
            "E0203: one is STALE: its {what} changed since it was locked. Rebuild {rebuild}, then run: oughta lock one"
        );
        assert!(text.contains(&want), "{want}\n{text}");
    }
}
