use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn missing_anyway_hint_once() {
    // Two MISSING oughts with a rig folder and one without.
    let dir = project(
        &spec(&[("a", "always"), ("b", "always"), ("c", "always")], ""),
        &[("a", PASSING_RIG), ("b", PASSING_RIG)],
    );
    let p = dir.path();
    let last_two = |text: &str| {
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        assert!(lines.len() >= 2, "{text}");
        (
            lines[lines.len() - 2].clone(),
            lines[lines.len() - 1].clone(),
        )
    };
    for (command, hint) in [
        (
            "run",
            "To run one anyway: oughta run NAME --skip-cue --drift MISSING",
        ),
        (
            "drill",
            "To drill one anyway: oughta drill NAME --drift MISSING, or all of them: oughta drill --drift MISSING",
        ),
    ] {
        let o = go(p, &[command]);
        assert_eq!(o.code, 1, "{}", o.stdout);
        let (summary, last) = last_two(&o.stdout);
        assert!(summary.starts_with("3 missing · "), "{}", o.stdout);
        assert_eq!(last, hint, "{}", o.stdout);
        assert_eq!(o.stdout.matches("anyway").count(), 1, "{}", o.stdout);
        for name in ["a", "b", "c"] {
            let (_, after) = line_of(&o.stdout, "!", "MISSING", name);
            assert!(after[0].trim_start().starts_with("E0201: "), "{}", o.stdout);
        }
    }
    // The whole-set form drills every MISSING ought with a rig folder.
    let o = go(p, &["drill", "--drift", "MISSING"]);
    for name in ["a", "b"] {
        assert!(
            o.stdout
                .lines()
                .any(|l| l.ends_with("drift MISSING") && l.split_whitespace().any(|w| w == name)),
            "{}",
            o.stdout
        );
    }
    // One with a rig folder: its own name.
    std::fs::remove_dir_all(p.join(".oughta/rigs/b")).unwrap();
    for (command, hint) in [
        (
            "run",
            "To run it anyway: oughta run a --skip-cue --drift MISSING",
        ),
        (
            "drill",
            "To drill it anyway: oughta drill a --drift MISSING",
        ),
    ] {
        let o = go(p, &[command]);
        assert_eq!(last_two(&o.stdout).1, hint, "{}", o.stdout);
        assert_eq!(o.stdout.matches("anyway").count(), 1, "{}", o.stdout);
    }
    // None with a rig folder: nothing to read anyway.
    std::fs::remove_dir_all(p.join(".oughta/rigs/a")).unwrap();
    for command in ["run", "drill"] {
        let o = go(p, &[command]);
        assert!(!o.stdout.contains("anyway"), "{}", o.stdout);
        assert!(
            last_two(&o.stdout).1.starts_with("3 missing · "),
            "{}",
            o.stdout
        );
    }
}
