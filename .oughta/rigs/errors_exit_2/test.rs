use crate::common;
use crate::helpers::exit_and_output::*;
use common::{PASSING_RIG, human, read, write};

#[test]
fn errors_exit_2() {
    // No project root.
    let empty = tempfile::tempdir().unwrap();
    for command in ["run", "drill", "status", "lock", "history"] {
        assert_eq!(human(empty.path(), &[command]).0, 2, "{command}");
    }
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    // Usage errors.
    for args in [
        &["frobnicate"][..],
        &["run", "--format", "xml"][..],
        &["history", "-n", "many"][..],
        &["status", "--depth", "-1"][..],
        &["run", "--drift", "SOMETIMES"][..],
    ] {
        assert_eq!(human(p, args).0, 2, "{args:?}");
    }
    // Spec errors.
    let spec = read(p, "oughts/t.yaml");
    for bad in [
        "intent: [unclosed\n",
        "intent: t\nx:\n  intent: X.\n  checked: always\n  chekced: always\n",
    ] {
        write(p, "oughts/t.yaml", bad);
        for command in ["run", "drill", "status", "lock", "history"] {
            assert_eq!(human(p, &[command]).0, 2, "{command} with {bad:?}");
        }
    }
    write(p, "oughts/t.yaml", &spec);
    // Lock errors.
    let good_lock = read(p, ".oughta/oughta.lock");
    write(
        p,
        ".oughta/oughta.lock",
        "<<<<<<< HEAD\nformat_version: 2\n",
    );
    for command in ["run", "drill", "status", "lock", "history"] {
        assert_eq!(human(p, &[command]).0, 2, "{command} with a damaged lock");
    }
    write(p, ".oughta/oughta.lock", &good_lock);
    assert_eq!(human(p, &["run"]).0, 0);
}
