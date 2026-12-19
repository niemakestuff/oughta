use crate::common;
use crate::helpers::help::*;
use common::oughta;

#[test]
fn commands_and_flags_are_exactly_these() {
    let dir = tempfile::tempdir().unwrap();
    let listing = oughta(dir.path()).arg("help").output().unwrap();
    assert!(listing.status.success());
    let listing = String::from_utf8(listing.stdout).unwrap();
    let mut commands = Vec::new();
    let mut inside = false;
    for line in listing.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == "Commands";
        } else if inside && let Some(rest) = line.trim().strip_prefix("- `") {
            commands.push(rest.split('`').next().unwrap().to_string());
        }
    }
    assert_eq!(
        commands,
        ["init", "run", "drill", "status", "lock", "history", "help"]
    );
    let expected: [(&str, &[&str]); 8] = [
        ("", &[]),
        ("init", &["--agents-md", "--ci-setup"]),
        (
            "run",
            &["--drift", "--format", "--skip-cue", "--verbose", "-v"],
        ),
        ("drill", &["--drift", "--format", "--verbose", "-v"]),
        (
            "status",
            &["--depth", "--drift", "--format", "--verbose", "-v"],
        ),
        ("lock", &[]),
        ("history", &["--format", "--stats", "-n"]),
        ("help", &[]),
    ];
    for (command, flags) in expected {
        let out = oughta(dir.path())
            .args([command, "--help"].into_iter().filter(|a| !a.is_empty()))
            .output()
            .unwrap();
        assert!(out.status.success(), "oughta {command} --help");
        let mut want: Vec<String> = flags.iter().map(|f| f.to_string()).collect();
        want.sort();
        assert_eq!(
            flags_of(&String::from_utf8(out.stdout).unwrap()),
            want,
            "oughta {command}"
        );
    }
    let version = oughta(dir.path()).arg("--version").output().unwrap();
    assert!(
        String::from_utf8(version.stdout)
            .unwrap()
            .starts_with("oughta ")
    );
}
