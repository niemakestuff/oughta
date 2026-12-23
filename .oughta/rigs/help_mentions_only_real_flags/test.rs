use crate::common;
use crate::helpers::help::*;
use common::oughta;

/// Every `oughta COMMAND --flag` mentioned in the README and docs exists in the CLI.
#[test]
fn help_mentions_only_real_commands_and_flags() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = tempfile::tempdir().unwrap();
    let mut help: std::collections::HashMap<String, Vec<String>> = Default::default();
    // The commands `oughta help` lists, so a removed command's mentions fail.
    let listing = oughta(dir.path()).arg("help").output().unwrap();
    let mut commands = Vec::new();
    let mut inside = false;
    for line in String::from_utf8(listing.stdout).unwrap().lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == "Commands";
        } else if inside && let Some(rest) = line.trim().strip_prefix("- `") {
            commands.push(rest.split('`').next().unwrap().to_string());
        }
    }
    assert!(commands.len() > 1, "oughta help lists no commands");
    let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
    let mut files = vec![root.join("README.md")];
    let mut stack = vec![root.join("docs")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "md") {
                files.push(p);
            }
        }
    }
    let mut problems = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let mut in_code = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                in_code = !in_code;
                continue;
            }
            // In a code block, a line that starts with `oughta WORD` is a command.
            if in_code
                && let Some(cmd) = line
                    .trim_start()
                    .strip_prefix("oughta ")
                    .and_then(|r| r.split_whitespace().next())
                && cmd.chars().all(|c| c.is_ascii_lowercase())
                && !commands.contains(&cmd)
            {
                problems.push(format!("{}: unknown command `{cmd}`", file.display()));
            }
            let mut rest = line;
            while let Some(at) = rest.find("oughta ") {
                let after = &rest[at + 7..];
                rest = after;
                let words: Vec<&str> = after
                    .split(['`', '"', ')', '|', ';'])
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .collect();
                let Some(cmd) = words.first() else { continue };
                if !cmd.chars().all(|c| c.is_ascii_lowercase()) || cmd.len() < 3 {
                    continue;
                }
                let looks_like_command =
                    words.len() > 1 || line.contains(&format!("`oughta {cmd}"));
                if !commands.contains(cmd) {
                    if looks_like_command && line.contains(&format!("`oughta {cmd}")) {
                        problems.push(format!("{}: unknown command `{cmd}`", file.display()));
                    }
                    continue;
                }
                let flags = help.entry(cmd.to_string()).or_insert_with(|| {
                    let out = oughta(dir.path()).args([cmd, "--help"]).output().unwrap();
                    let mut flags = flags_of(&String::from_utf8_lossy(&out.stdout));
                    flags.extend(["-h", "--help", "-V", "--version"].map(String::from));
                    flags
                });
                for w in &words[1..] {
                    let flag = w
                        .split('=')
                        .next()
                        .unwrap()
                        .trim_end_matches([',', '.', ':']);
                    if flag.starts_with('-') && flag.len() > 1 && !flags.iter().any(|f| f == flag) {
                        problems.push(format!("{}: `oughta {cmd}` has no {flag}", file.display()));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
