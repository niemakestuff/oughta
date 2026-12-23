use super::Cli;
use clap::CommandFactory;

/// The commands and flags as declared, hidden ones and aliases included, which `--help` doesn't
/// show: besides -h/--help and -V/--version, exactly the ones the help lists.
#[test]
fn commands_and_flags_declared_are_exactly_these() {
    let mut cli = Cli::command();
    cli.build();
    let flags = |command: &clap::Command| -> Vec<String> {
        let mut found = Vec::new();
        for arg in command.get_arguments() {
            if ["help", "version"].contains(&arg.get_id().as_str()) {
                continue;
            }
            for long in arg
                .get_long()
                .into_iter()
                .chain(arg.get_all_aliases().unwrap_or_default())
            {
                found.push(format!("--{long}"));
            }
            for short in arg
                .get_short()
                .into_iter()
                .chain(arg.get_all_short_aliases().unwrap_or_default())
            {
                found.push(format!("-{short}"));
            }
        }
        found.sort();
        found
    };
    assert_eq!(flags(&cli), Vec::<String>::new(), "oughta");
    let mut names = Vec::new();
    for command in cli.get_subcommands() {
        names.push(command.get_name().to_string());
        names.extend(command.get_all_aliases().map(String::from));
        names.extend(command.get_all_long_flag_aliases().map(String::from));
        names.extend(command.get_all_short_flag_aliases().map(String::from));
        names.extend(command.get_long_flag().map(String::from));
        names.extend(command.get_short_flag().map(String::from));
        let expected: &[&str] = match command.get_name() {
            "init" => &["--agents-md", "--ci-setup"],
            "run" => &["--drift", "--format", "--skip-cue", "--verbose", "-v"],
            "drill" => &["--drift", "--format", "--verbose", "-v"],
            "status" => &["--depth", "--drift", "--format", "--verbose", "-v"],
            "history" => &["--format", "--stats", "-n"],
            _ => &[],
        };
        assert_eq!(flags(command), expected, "oughta {}", command.get_name());
        assert_eq!(
            command.get_subcommands().count(),
            0,
            "oughta {}",
            command.get_name()
        );
    }
    assert_eq!(
        names,
        ["init", "run", "drill", "status", "lock", "history", "help"]
    );
}
