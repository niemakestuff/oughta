//! `oughta help [TOPIC]`: the embedded `docs/`, and `oughta help search TERM` across them.

use clap::CommandFactory;
use include_dir::{Dir, include_dir};

use crate::cli::{Cli, HelpArgs};
use crate::error::{Error, Result};

pub static DOCS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/docs");

/// The text `oughta help [TOPIC]` prints.
pub fn help(topic: Option<&str>) -> Result<String> {
    let Some(topic) = topic else {
        return Ok(index());
    };
    // Built, as for `oughta COMMAND --help`: settings such as the propagated `--version` reach
    // the subcommands only then.
    let mut command = Cli::command();
    command.build();
    if let Some(sub) = command.get_subcommands().find(|c| c.get_name() == topic) {
        let mut sub = sub.clone().bin_name(format!("oughta {topic}"));
        return Ok(format!(
            "# oughta {topic}\n\n```\n{}```\n",
            sub.render_long_help()
        ));
    }
    // Only listed topics: a path such as `errors/E0105` or `guide\glossary` isn't one.
    let path = if is_error_code(topic) {
        format!("errors/{}.md", topic.to_uppercase())
    } else if topics().iter().any(|t| t == topic) {
        format!("{topic}.md")
    } else {
        return Err(unknown(topic, &command));
    };
    match DOCS.get_file(&path).and_then(|f| f.contents_utf8()) {
        Some(text) => Ok(text.to_string()),
        None => Err(unknown(topic, &command)),
    }
}

/// Exits with a usage error when `oughta help` got a term after a topic other than `search`;
/// clap itself requires one after `search`.
pub fn check_arguments(args: &HelpArgs) {
    if args.term.is_empty() || args.topic.as_deref() == Some("search") {
        return;
    }
    let mut command = Cli::command();
    command.build();
    let help = command
        .find_subcommand_mut("help")
        .expect("help is a command");
    help.error(
        clap::error::ErrorKind::UnknownArgument,
        format!(
            "unexpected argument '{}' found: only `oughta help search` takes a TERM",
            args.term[0]
        ),
    )
    .exit()
}

/// The text `oughta help search TERM` prints: each page `oughta help` prints (commands, topics,
/// error codes, in its index's order) that has `term` in any letter case, with each line that has
/// it and the line's number. A line that is only a code fence is no match.
pub fn search(term: &str) -> String {
    let wanted = term.to_lowercase();
    let mut text = format!("# oughta help search {term}\n");
    let mut names: Vec<String> = Cli::command()
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .collect();
    names.extend(topics());
    names.extend(error_codes());
    let mut found_any = false;
    for name in names {
        let Ok(page) = help(Some(&name)) else {
            continue;
        };
        let lines: String = page
            .lines()
            .enumerate()
            // A code fence names a language, not what the page says about it.
            .filter(|(_, line)| {
                line.to_lowercase().contains(&wanted) && !line.trim().starts_with("```")
            })
            .map(|(n, line)| format!("- {}: {}\n", n + 1, line.trim()))
            .collect();
        if !lines.is_empty() {
            found_any = true;
            text.push_str(&format!("\n## `{name}`\n\n{lines}"));
        }
    }
    if !found_any {
        text.push_str(&format!("\nNo page of `oughta help` has `{term}`.\n"));
    }
    text
}

/// E0105 for `topic`, naming the one command, topic or error code it resembles, if exactly one
/// does: the same name in another letter case, with `\` for `/`, `-` for `_` or `.md` added, or
/// a listed name ending in `/TOPIC` that way, or `TOPIC` ending in `/NAME`.
fn unknown(topic: &str, command: &clap::Command) -> Error {
    let alike = |s: &str| {
        let s = s.to_lowercase().replace('\\', "/").replace('-', "_");
        s.strip_suffix(".md").map(str::to_string).unwrap_or(s)
    };
    let typed = alike(topic);
    let mut names: Vec<String> = command
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .chain(topics())
        .collect();
    if let Some(last) = typed.rsplit('/').next()
        && is_error_code(last)
        && DOCS
            .get_file(format!("errors/{}.md", last.to_uppercase()))
            .is_some()
    {
        names.push(last.to_uppercase());
    }
    let mut meant = names.into_iter().filter(|n| {
        let n = alike(n);
        n == typed || n.ends_with(&format!("/{typed}")) || typed.ends_with(&format!("/{n}"))
    });
    let one = meant.next().filter(|_| meant.next().is_none());
    Error::UnknownTopic(topic.to_string(), one)
}

fn is_error_code(topic: &str) -> bool {
    topic
        .strip_prefix(['E', 'e'])
        .is_some_and(|digits| digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// Every topic name: each Markdown file under `docs/` except error pages, by path.
pub fn topics() -> Vec<String> {
    let mut names = Vec::new();
    collect(&DOCS, &mut names);
    names.sort();
    names
}

fn collect(dir: &Dir<'static>, names: &mut Vec<String>) {
    for file in dir.files() {
        let path = file.path().to_string_lossy().replace('\\', "/");
        if let Some(name) = path.strip_suffix(".md")
            && !name.starts_with("errors/")
        {
            names.push(name.to_string());
        }
    }
    for sub in dir.dirs() {
        collect(sub, names);
    }
}

/// Every error code that has a help page, sorted.
pub fn error_codes() -> Vec<String> {
    let mut codes: Vec<String> = DOCS
        .get_dir("errors")
        .map(|d| {
            d.files()
                .filter_map(|f| f.path().file_stem())
                .map(|s| s.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    codes.sort();
    codes
}

fn index() -> String {
    let mut text = String::from(
        "# oughta help\n\nRun `oughta help TOPIC` for any of these. Agents: start with `oughta help agents`.\n\n## Commands\n\n",
    );
    for sub in Cli::command().get_subcommands() {
        let about = sub.get_about().map(|a| a.to_string()).unwrap_or_default();
        let about = about.lines().next().unwrap_or("");
        text.push_str(&format!("- `{}`: {about}\n", sub.get_name()));
    }
    text.push_str(
        "\n## Topics\n\nTo find a word or phrase in every command, topic and error code, run `oughta help search TERM`.\n\n",
    );
    for topic in topics() {
        let title = DOCS
            .get_file(format!("{topic}.md"))
            .and_then(|f| f.contents_utf8())
            .and_then(|t| t.lines().next())
            .map(|l| l.trim_start_matches('#').trim().to_string())
            .unwrap_or_default();
        text.push_str(&format!("- `{topic}`: {title}\n"));
    }
    text.push_str(
        "\n## Error codes\n\nEvery error starts with a code, for example `E0203`. `oughta help E0203` explains it.\n\n## Feedback\n\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n",
    );
    text
}
