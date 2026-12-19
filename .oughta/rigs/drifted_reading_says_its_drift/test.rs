use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn drifted_reading_says_its_drift() {
    let dir = project(
        &spec(&[("x", "always"), ("d", "always")], ""),
        &[("x", PASSING_RIG), ("d", DRILL_RIG)],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    locked(p, &[]);
    touch_rig(p, "x");
    touch_rig(p, "d");
    let o = go(p, &["run", "x", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (line, _) = line_of(&o.stdout, "✓", "PASS", "x");
    let detail = line.trim_start_matches("✓ PASS     x").trim();
    let (time, drift) = detail.split_once(" · ").unwrap();
    assert!(
        time.ends_with('s') && time[..time.len() - 1].parse::<f64>().is_ok(),
        "{line}"
    );
    assert_eq!(drift, "drift MODIFIED");
    let (_, v) = json(p, &["run", "x", "--drift", "MODIFIED"]);
    assert_eq!(row(&v, "x")["verdict"], "PASS");
    assert_eq!(row(&v, "x")["passing"], false);
    let o = go(p, &["drill", "d", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (line, _) = line_of(&o.stdout, "✓", "DRILL PASS", "d");
    assert_eq!(line, "✓ DRILL PASS d  drift MODIFIED");
}
