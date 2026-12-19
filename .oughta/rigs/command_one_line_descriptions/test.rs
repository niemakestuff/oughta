use crate::helpers::run_behaviors::*;

#[test]
fn command_one_line_descriptions() {
    let dir = tempfile::tempdir().unwrap();
    let o = go(dir.path(), &["--help"]);
    assert_eq!(o.code, 0);
    let expected = [
        (
            "init",
            "Set up or update the project: a short questionnaire. Safe to re-run; only asks about what's missing or out of date",
        ),
        ("run", "Run cues; take readings for oughts whose cue fires"),
        (
            "drill",
            "Run each rig's drill probe against mock data instead of the real subject",
        ),
        (
            "status",
            "The ought tree: drift and last verdict of each concrete ought, and the derived verdict of each abstract one; runs nothing",
        ),
        (
            "lock",
            "Make the lock match the spec and rigs, after running each rig's drill cases",
        ),
        ("history", "Past readings"),
        (
            "help",
            "Everything the tool explains about itself: commands, topics and error codes",
        ),
    ];
    for (command, description) in expected {
        assert!(
            o.stdout.lines().any(|l| {
                let l = l.trim();
                l.strip_prefix(command)
                    .is_some_and(|rest| rest.starts_with(' ') && rest.trim() == description)
            }),
            "{command}: {}",
            o.stdout
        );
    }
}
