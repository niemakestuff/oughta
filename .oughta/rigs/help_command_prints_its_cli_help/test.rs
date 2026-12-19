use crate::common;
use crate::helpers::docs_behaviors::*;
use common::output;

#[test]
fn help_command_prints_its_cli_help() {
    let dir = tempfile::tempdir().unwrap();
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let (_, short, _) = output(dir.path(), &[command, "--help"]);
        let text = help(command);
        let block = text
            .strip_prefix(&format!("# oughta {command}\n\n```\n"))
            .and_then(|t| t.strip_suffix("```\n"))
            .unwrap_or_else(|| panic!("oughta help {command}:\n{text}"));
        // The description, the usage as `oughta COMMAND`, and every option with its text.
        assert_eq!(block.lines().next(), short.lines().next(), "{command}");
        assert!(
            block.contains(&format!("\nUsage: oughta {command}")),
            "{block}"
        );
        for line in short.lines().filter(|l| l.trim_start().starts_with('-')) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let flags: Vec<&str> = words
                .iter()
                .take_while(|w| w.starts_with('-') || w.starts_with('<'))
                .copied()
                .collect();
            if flags.contains(&"--version") {
                continue;
            }
            let description = words[flags.len()..].join(" ");
            let description = description.split(" [").next().unwrap();
            assert!(
                block.contains(&format!("{}\n", flags.join(" "))),
                "{command}: {line}\n{block}"
            );
            assert!(block.contains(description), "{command}: {line}\n{block}");
        }
    }
}
