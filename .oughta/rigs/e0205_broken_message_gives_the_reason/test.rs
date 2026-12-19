use crate::helpers::drift_behaviors::*;

#[test]
fn e0205_broken_message_gives_the_reason() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    let text = run_text(p);
    assert!(
        text.contains("E0205: one is BROKEN: it's locked, but its rig folder .oughta/rigs/one/ is missing. Fix .oughta/rigs/one/, then run: oughta lock one"),
        "{text}"
    );
}
