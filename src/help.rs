//! `oughta help [TOPIC]`: the embedded `docs/`.

use clap::CommandFactory;
use include_dir::{Dir, include_dir};

use crate::cli::Cli;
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

/// E0105 for `topic`, naming the one command, topic or error code it resembles, if exactly one
/// does: the same name in another letter case, with `\` for `/`, `-` for `_` or `.md` added, or
/// a listed name ending in `/TOPIC` that way.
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

/// Every error code that has a help page.
#[cfg(test)]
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
    text.push_str("\n## Topics\n\n");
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
