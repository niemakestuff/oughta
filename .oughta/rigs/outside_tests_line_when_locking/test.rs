use crate::common;
use crate::helpers::run_behaviors::*;
use common::{lock, write};

const NOTE: &str = "note: the probe ran tests outside the rig folder (`test-rotate-backups.sh`), which can be weakened without drift: check the behavior in the rig, or move the tests into the rig folder (`oughta help rig`); an ought about the test suite itself can ignore this";

#[test]
fn outside_tests_line_when_locking() {
    let runs =
        rig("    ctx.run_command([\"sh\", \"test-rotate-backups.sh\"])\n    return Verdict.Pass");
    let dir = project(
        &spec(&[("runs", "always"), ("other", "always")], ""),
        &[("runs", &runs), ("other", common::PASSING_RIG)],
    );
    let p = dir.path();
    write(p, "test-rotate-backups.sh", "exit 0\n");

    // Read before locking: the line under its ✓ locked line, none under the other's.
    let o = go(p, &["run", "--skip-cue", "--drift", "MISSING"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines.iter().position(|l| *l == "✓ locked: runs").unwrap();
    assert_eq!(lines[at + 1], format!("  {NOTE}"), "{out}");
    assert_eq!(out.matches("note: ").count(), 1, "{out}");
    assert!(lines.contains(&"✓ locked: other"), "{out}");

    // Locked again under other hashes, never read under them: no line.
    write(
        p,
        ".oughta/rigs/runs/rig.star",
        &format!("{runs}# changed\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ locked: runs"), "{out}");
    assert!(!out.contains("note: "), "{out}");

    // Nothing locked now: no line, though its last reading ran one.
    let o = go(p, &["run"]);
    assert_eq!(o.code, 0, "{}", o.stdout);
    assert!(o.stdout.contains(NOTE), "{}", o.stdout);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("note: "), "{out}");
}
