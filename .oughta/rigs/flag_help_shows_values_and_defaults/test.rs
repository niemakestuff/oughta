use crate::helpers::cli_and_workflows::*;

#[test]
fn flag_help_shows_values_and_defaults() {
    for command in ["run", "drill", "status", "history"] {
        let line = flag_line(command, "--format");
        assert!(
            line.ends_with("[default: human] [possible values: human, json]"),
            "{command}: {line}"
        );
    }
    let line = flag_line("history", "-n");
    assert!(line.contains("[default: 20]"), "{line}");
    let line = flag_line("init", "--agents-md");
    assert!(line.ends_with("[possible values: yes, no]"), "{line}");
    let line = flag_line("init", "--ci-setup");
    assert!(line.ends_with("[possible values: github, none]"), "{line}");
    for command in ["run", "drill"] {
        let line = flag_line(command, "--drift");
        assert!(
            line.contains("Allowed: MISSING, STALE, MODIFIED"),
            "{command}: {line}"
        );
    }
}
