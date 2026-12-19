use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::output;

#[test]
fn commands_listed_in_workflow_order() {
    let dir = tempfile::tempdir().unwrap();
    let (_, long, _) = output(dir.path(), &["--help"]);
    let listed: Vec<&str> = long
        .split("Commands:\n")
        .nth(1)
        .unwrap()
        .lines()
        .take_while(|l| !l.is_empty())
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(listed, COMMANDS, "oughta --help");
    let index = help_index();
    let indexed: Vec<&str> = index
        .split("## Commands\n\n")
        .nth(1)
        .unwrap()
        .lines()
        .take_while(|l| l.starts_with("- `"))
        .map(|l| l[3..].split('`').next().unwrap())
        .collect();
    assert_eq!(indexed, COMMANDS, "oughta help");
}
