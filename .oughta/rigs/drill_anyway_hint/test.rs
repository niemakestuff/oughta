use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn drill_anyway_hint() {
    let dir = project(
        &spec(&[("s", "always"), ("m", "always"), ("o", "always")], ""),
        &[("s", PASSING_RIG), ("m", PASSING_RIG), ("o", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &["s", "o"]);
    let text = std::fs::read_to_string(p.join("oughts/t.yaml")).unwrap();
    write(p, "oughts/t.yaml", &text.replace("s.\n", "s, changed.\n"));
    touch_rig(p, "o");
    let o = go(p, &["drill"]);
    assert_eq!(o.code, 1);
    for (name, drift) in [("s", "STALE"), ("m", "MISSING"), ("o", "MODIFIED")] {
        let (_, after) = line_of(&o.stdout, "!", drift, name);
        assert_eq!(
            after[1],
            format!("           To drill it anyway: oughta drill {name} --drift {drift}"),
            "{}",
            o.stdout
        );
    }
    assert!(!o.stdout.contains("--skip-cue"), "{}", o.stdout);
}
