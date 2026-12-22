use crate::common;
use crate::helpers::exit_and_output::*;
use common::{PASSING_RIG, human, lock, write};

#[test]
fn run_output_shows_each_concrete_ought() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\ngroup:\n  intent: G.\n  passes:\n    intent: P.\n    checked: always\n  fails:\n    intent: F.\n    checked: always\nskipped:\n  intent: S.\n  checked: when asked\nstale:\n  intent: St.\n  checked: always\n";
    write(p, "oughts/t.yaml", spec);
    write(p, ".oughta/rigs/passes/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/fails/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"too big\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(p, ".oughta/rigs/skipped/rig.star", SOMETIMES_RIG);
    write(p, ".oughta/rigs/stale/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(human(p, &["run", "skipped", "--skip-cue"]).0, 0);
    write(p, "oughts/t.yaml", &spec.replace("St.", "St, changed."));
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let line = |label: &str, name: &str| -> &str {
        lines
            .iter()
            .find(|l| l.starts_with(label) && l.contains(&format!(" {name} ")))
            .unwrap_or_else(|| panic!("no {label} line for {name}: {out}"))
    };
    let seconds = |l: &str| {
        l.split_whitespace()
            .any(|w| w.ends_with('s') && w[..w.len() - 1].parse::<f64>().is_ok())
    };
    assert!(seconds(line("✓ PASS", "passes")), "{out}");
    assert!(seconds(line("✗ FAIL", "fails")), "{out}");
    assert!(
        out.contains("           too big"),
        "the reason under it: {out}"
    );
    let skipped = line("✓ PASS", "skipped");
    assert!(
        skipped.contains("last reading ") && skipped.contains(" ago · cue skipped"),
        "{out}"
    );
    assert!(
        line("! STALE", "stale").contains("intent changed since lock"),
        "{out}"
    );
    // Abstract oughts aren't listed.
    assert!(
        !lines
            .iter()
            .any(|l| l.contains(" group") || l.contains(" t ")),
        "{out}"
    );
    let summary = lines.last().unwrap();
    assert!(
        summary.starts_with("2 passed, 1 failed, 1 stale · ") && summary.ends_with("s total"),
        "{out}"
    );
}
