use crate::common;
use common::{PASSING_RIG, human, lock, write};

#[test]
fn status_shows_the_tree() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app/arch.yaml",
        "intent: a\nlayers:\n  intent: l\n  fails:\n    intent: F.\n    checked: always\npasses:\n  intent: P.\n  checked: always\n",
    );
    write(
        p,
        "oughts/infra.yaml",
        "intent: i\nalso_passes:\n  intent: A.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/passes/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/also_passes/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/fails/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    human(p, &["run"]);
    write(p, ".oughta/rigs/gone/rig.star", PASSING_RIG);
    let (code, out) = human(p, &["status"]);
    assert_eq!(code, 0, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let expected = [
        ("✗ FAIL", "app"),
        ("✗ FAIL", "  arch"),
        ("✗ FAIL", "    layers"),
        ("✗ FAIL", "      fails"),
        ("✓ PASS", "    passes"),
        ("✓ PASS", "infra"),
        ("✓ PASS", "  also_passes"),
        ("! ORPHAN", "gone"),
    ];
    assert_eq!(lines.len(), expected.len(), "{out}");
    for (line, (label, name)) in lines.iter().zip(expected) {
        assert!(
            line.starts_with(label),
            "{line:?} should start with {label}: {out}"
        );
        // The symbol, a space, the label padded to 8, a space, then the indented name.
        let shown: String = line.chars().skip(11).collect();
        assert!(
            shown.starts_with(&format!("{name} ")) || shown == name,
            "{line:?} should show {name:?}: {out}"
        );
    }
}
