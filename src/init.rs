//! `oughta init`: structure, re-run rules, questions.

use std::io::{IsTerminal, Write};
use std::path::Path;

use crate::cli::{CiSetup, InitArgs, YesNo};
use crate::error::{Error, Result};
use crate::project::{self, Project};

pub const GITIGNORE_LINES: [&str; 2] = ["rigs/*/state/", "run.lock"];

pub fn init(args: &InitArgs, out: &mut dyn Write) -> Result<()> {
    let cwd = std::env::current_dir().map_err(|e| Error::io(".", e))?;
    let cwd = project::canonical(&cwd);
    project::refuse_if_nested_at(&cwd, "init")?;
    let interactive = asks(
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
    );

    let creating = !cwd.join(".oughta").is_dir();
    if creating && let Some(parent_root) = cwd.parent().and_then(project::find_root) {
        let shown = relative_display(&parent_root, &cwd);
        if !interactive {
            return Err(Error::InitNested(shown));
        }
        let question = format!(
            "already inside the oughta project at `{shown}`; create a separate project here?"
        );
        if !ask_yes_no(&question, NESTED_DEFAULT, out)? {
            say(out, "Nothing created.")?;
            return Ok(());
        }
    }

    let project = Project { root: cwd };
    create_structure(&project, out)?;
    check_lock(&project)?;
    questions(&project, args, creating, interactive, out)?;
    closing_lines(&project, out)?;
    Ok(())
}

/// Whether init asks its questions: only on a terminal, where the human sees them.
fn asks(stdin_is_terminal: bool, stdout_is_terminal: bool) -> bool {
    stdin_is_terminal && stdout_is_terminal
}

fn create_structure(project: &Project, out: &mut dyn Write) -> Result<()> {
    let dirs = [
        project.oughts_dir(),
        project.dot_dir(),
        project.rigs_dir(),
        project.shared_dir(),
        project.audits_dir(),
    ];
    crate::spec::refuse_oughts_file(&project.root)?;
    for dir in dirs {
        if !dir.is_dir() {
            std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
            let shown = project::slash_relative(&dir, &project.root);
            say(out, &format!("Created {shown}/"))?;
        }
    }
    let gitignore = project.dot_dir().join(".gitignore");
    let existing = read_optional(&gitignore)?;
    let text = existing.as_deref().unwrap_or_default();
    // A byte order mark, as some Windows editors write, isn't part of the first line.
    let lines = text.trim_start_matches('\u{feff}').lines();
    let missing: Vec<&str> = GITIGNORE_LINES
        .iter()
        .copied()
        // As git reads a line: trailing spaces don't count, leading ones do.
        .filter(|line| !lines.clone().any(|l| l.trim_end_matches(' ') == *line))
        .collect();
    if !missing.is_empty() {
        let eol = line_ending(text);
        let mut new_text = text.to_string();
        if !new_text.is_empty() && !new_text.ends_with('\n') {
            new_text.push_str(eol);
        }
        for line in &missing {
            new_text.push_str(line);
            new_text.push_str(eol);
        }
        std::fs::write(&gitignore, new_text).map_err(|e| Error::io(&gitignore, e))?;
        let verb = if existing.is_some() {
            "Updated"
        } else {
            "Created"
        };
        say(
            out,
            &format!("{verb} .oughta/.gitignore (keeps rig state and run.lock out of git)"),
        )?;
    }
    Ok(())
}

fn say(out: &mut dyn Write, line: &str) -> Result<()> {
    writeln!(out, "{line}").map_err(|e| Error::io("<stdout>", e))
}

/// The answers an empty reply takes on a terminal.
const AGENTS_MD_DEFAULT: bool = true;
const REPLACE_WORKFLOW_DEFAULT: bool = false;
const NESTED_DEFAULT: bool = false;

/// Asks on the terminal until the answer is yes or no.
fn ask_yes_no(question: &str, default: bool, out: &mut dyn Write) -> Result<bool> {
    let hint = if default { "[Y/n]" } else { "[y/N]" };
    loop {
        match yes_no(&prompt(&format!("{question} {hint} "), out)?, default) {
            Some(yes) => return Ok(yes),
            None => say(out, "Please answer yes or no.")?,
        }
    }
}

/// A yes/no answer in any case and with any surrounding spaces; an empty one takes the
/// default; `None` for anything else.
fn yes_no(answer: &str, default: bool) -> Option<bool> {
    match answer.trim().to_lowercase().as_str() {
        "" => Some(default),
        "y" | "yes" => Some(true),
        "n" | "no" => Some(false),
        _ => None,
    }
}

/// The CI answer, like `yes_no`: github sets CI up; none, n, no or an empty answer doesn't.
fn ci_answer(answer: &str) -> Option<bool> {
    match answer.trim().to_lowercase().as_str() {
        "" | "none" | "n" | "no" => Some(false),
        "github" => Some(true),
        _ => None,
    }
}

/// Shows `text` and reads one answer from the terminal.
fn prompt(text: &str, out: &mut dyn Write) -> Result<String> {
    write!(out, "{text}").map_err(|e| Error::io("<stdout>", e))?;
    out.flush().map_err(|e| Error::io("<stdout>", e))?;
    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(|e| Error::io("<stdin>", e))?;
    Ok(answer)
}

fn relative_display(target: &Path, from: &Path) -> String {
    let up = from
        .strip_prefix(target)
        .map(|rest| rest.components().count())
        .unwrap_or(0);
    vec![".."; up].join("/")
}

/// Checks the lock as `run` would: a newer or damaged lock stops `init`.
fn check_lock(project: &Project) -> Result<()> {
    crate::lock::Lock::read(&project.lock_file()).map(|_| ())
}

/// The AGENTS.md and CI questions: only unsettled ones are asked.
fn questions(
    project: &Project,
    args: &InitArgs,
    creating: bool,
    interactive: bool,
    out: &mut dyn Write,
) -> Result<()> {
    agents_md_question(project, args.agents_md, creating, interactive, out)?;
    ci_question(project, args.ci_setup, creating, interactive, out)
}

const AGENTS_START: &str = "<!-- oughta:start -->";
const AGENTS_END: &str = "<!-- oughta:end -->";

/// The marked `AGENTS.md` section, markers included.
const AGENTS_SECTION: &str = "<!-- oughta:start -->
## oughta
This project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.
Every request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else.
Found a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.
<!-- oughta:end -->";

fn agents_md_question(
    project: &Project,
    answer: Option<YesNo>,
    creating: bool,
    interactive: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let path = project.root.join("AGENTS.md");
    // A file that can't be read as text stops init only when it would write the section.
    let current = read_optional(&path);
    if let Ok(Some(text)) = &current
        && let Ok(Some((start, end))) = section_bounds(text)
        && same_lines(&text[start..end], AGENTS_SECTION)
    {
        return Ok(());
    }
    let outdated = matches!(&current, Ok(Some(text)) if marker_at(text, AGENTS_START).is_some());
    let mut note = "";
    let yes = match answer {
        Some(answer) => answer == YesNo::Yes,
        None if interactive => {
            ask_yes_no(agents_md_question_text(outdated), AGENTS_MD_DEFAULT, out)?
        }
        None if creating => {
            note = " (the default; `oughta init --agents-md no` skips it)";
            true
        }
        None => {
            let state = if outdated {
                "the oughta section is out of date"
            } else {
                "no oughta section"
            };
            say(
                out,
                &format!(
                    "AGENTS.md: {state}; left as it is (`oughta init --agents-md yes` writes it)."
                ),
            )?;
            false
        }
    };
    if !yes {
        if answer == Some(YesNo::No) && creating {
            say(
                out,
                "AGENTS.md: skipped (`oughta init --agents-md yes` adds the oughta section).",
            )?;
        }
        return Ok(());
    }
    let current = current?;
    let (text, done) = match &current {
        None => (format!("{AGENTS_SECTION}\n"), "Created AGENTS.md with"),
        Some(text) => match section_bounds(text)? {
            Some((start, end)) => {
                let section = AGENTS_SECTION.replace('\n', line_ending(text));
                let text = format!("{}{section}{}", &text[..start], &text[end..]);
                (text, "Updated")
            }
            None => {
                let eol = line_ending(text);
                let mut text = text.clone();
                // A byte order mark alone, as some Windows editors save an empty file, is empty.
                if !text.trim_start_matches('\u{feff}').is_empty() {
                    if !text.ends_with('\n') {
                        text.push_str(eol);
                    }
                    text.push_str(eol);
                }
                text.push_str(&AGENTS_SECTION.replace('\n', eol));
                text.push_str(eol);
                (text, "Added")
            }
        },
    };
    write_through(&path, text.as_bytes())?;
    let place = if current.is_some() {
        " in AGENTS.md"
    } else {
        ""
    };
    say(out, &format!("{done} the oughta section{place}{note}."))?;
    say(
        out,
        "Agents that read a different file (for example CLAUDE.md) won't see it: point that file at AGENTS.md, for example with a CLAUDE.md symlink.",
    )
}

fn agents_md_question_text(outdated: bool) -> &'static str {
    if outdated {
        "Update the oughta section in AGENTS.md?"
    } else {
        "Add the oughta section to AGENTS.md?"
    }
}

/// Where the marked section starts and ends (markers included), if there is one.
fn section_bounds(text: &str) -> Result<Option<(usize, usize)>> {
    match marker_at(text, AGENTS_START) {
        Some(start) => match marker_at(&text[start..], AGENTS_END) {
            Some(len) => Ok(Some((start, start + len + AGENTS_END.len()))),
            None => Err(Error::AgentsMdMarkers),
        },
        None if marker_at(text, AGENTS_END).is_some() => Err(Error::AgentsMdMarkers),
        None => Ok(None),
    }
}

/// Where the first `marker` on a line of its own starts (spaces and a byte order mark aside):
/// one mentioned among other text on a line is the user's text, not a marker.
fn marker_at(text: &str, marker: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_start_matches('\u{feff}').trim() == marker {
            return Some(at + line.find(marker).unwrap_or(0));
        }
        at += line.len();
    }
    None
}

/// The file's own line ending, so a CRLF file stays CRLF.
fn line_ending(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// Equal line by line, so CRLF and LF copies of the same text count as the same.
fn same_lines(a: &str, b: &str) -> bool {
    a.lines().eq(b.lines())
}

const WORKFLOW_PATH: &str = ".github/workflows/oughta.yml";

/// The GitHub Actions workflow, pinned to this `oughta`'s version (sections 6.1 and 9.5).
const WORKFLOW: &str = concat!(
    "name: oughta

on:
  push:
  pull_request:

jobs:
  drill:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v5
      - name: Install oughta
        if: runner.os != 'Windows'
        run: curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v",
    env!("CARGO_PKG_VERSION"),
    "/oughta-installer.sh | sh
      - name: Install oughta
        if: runner.os == 'Windows'
        run: powershell -ExecutionPolicy Bypass -c \"irm https://github.com/niemakestuff/oughta/releases/download/v",
    env!("CARGO_PKG_VERSION"),
    "/oughta-installer.ps1 | iex\"
      - run: oughta drill
"
);

fn ci_question(
    project: &Project,
    answer: Option<CiSetup>,
    creating: bool,
    interactive: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let path = project.root.join(WORKFLOW_PATH);
    let current = read_optional(&path)?;
    // A byte order mark, as some Windows editors write, isn't a difference.
    let replace = match current.as_deref().map(|t| t.trim_start_matches('\u{feff}')) {
        Some(text) if same_lines(text, WORKFLOW) => return Ok(()),
        Some(text) => {
            say(
                out,
                &format!(
                    "{WORKFLOW_PATH} differs from the one this oughta writes (- yours, + this version's):"
                ),
            )?;
            for line in line_diff(text, WORKFLOW) {
                say(out, &line)?;
            }
            match answer {
                Some(answer) => answer == CiSetup::Github,
                None if interactive => ask_yes_no(
                    &format!("Replace {WORKFLOW_PATH}?"),
                    REPLACE_WORKFLOW_DEFAULT,
                    out,
                )?,
                None => false,
            }
        }
        None => match answer {
            Some(answer) => answer == CiSetup::Github,
            None if interactive => ask_ci(out)?,
            None => {
                let why = if creating { ", the default" } else { "" };
                say(
                    out,
                    &format!(
                        "CI: not set up{why} (`oughta init --ci-setup github` adds a GitHub Actions workflow)."
                    ),
                )?;
                false
            }
        },
    };
    if !replace {
        if current.is_some() {
            say(
                out,
                &format!(
                    "Left {WORKFLOW_PATH} as it is (`oughta init --ci-setup github` replaces it)."
                ),
            )?;
        } else if answer == Some(CiSetup::None) && creating {
            say(
                out,
                "CI: not set up (`oughta init --ci-setup github` adds a GitHub Actions workflow).",
            )?;
        }
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
    }
    write_through(&path, WORKFLOW.as_bytes())?;
    let verb = if current.is_some() {
        "Replaced"
    } else {
        "Created"
    };
    say(
        out,
        &format!(
            "{verb} {WORKFLOW_PATH}: on every push and pull request it runs `oughta drill` on Linux, macOS and Windows."
        ),
    )
}

/// Asks the CI question on the terminal; an empty answer means none.
fn ask_ci(out: &mut dyn Write) -> Result<bool> {
    loop {
        match ci_answer(&prompt("Set up CI? [github/none, default none] ", out)?) {
            Some(github) => return Ok(github),
            None => say(out, "Please answer github or none.")?,
        }
    }
}

/// Writes atomically to the file `path` points at, so a symlink stays one, even when its file
/// doesn't exist yet.
fn write_through(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut target = path.to_path_buf();
    // A bound, for a loop of links.
    for _ in 0..40 {
        let Ok(link) = std::fs::read_link(&target) else {
            break;
        };
        target = target.parent().unwrap_or(Path::new("")).join(link);
    }
    crate::fsutil::write_atomic(&target, bytes)
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::io(path, e)),
    }
}

/// A plain line diff (longest common subsequence): `- ` old lines, `+ ` new ones, `  ` both.
fn line_diff(old: &str, new: &str) -> Vec<String> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    // lcs[i][j]: length of the longest common subsequence of a[i..] and b[j..].
    let mut lcs = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            lines.push(format!("  {}", a[i]));
            i += 1;
            j += 1;
        } else if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            lines.push(format!("- {}", a[i]));
            i += 1;
        } else {
            lines.push(format!("+ {}", b[j]));
            j += 1;
        }
    }
    lines
}

fn closing_lines(project: &Project, out: &mut dyn Write) -> Result<()> {
    let empty = crate::spec::Spec::load(&project.root).is_ok_and(|s| s.oughts.is_empty());
    if empty {
        say(
            out,
            "Existing tests or docs? Ask your agent to move them into oughta.",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_only_when_input_and_output_are_terminals() {
        assert!(asks(true, true));
        // Questions written to a file or a pipe would wait for an answer nobody sees.
        assert!(!asks(true, false));
        assert!(!asks(false, true));
        assert!(!asks(false, false));
    }

    #[test]
    fn init_terminal_questions() {
        // An empty answer: AGENTS.md yes (on a re-run too), CI none, replacing a differing
        // workflow and creating a project inside another no.
        assert_eq!(
            [AGENTS_MD_DEFAULT, REPLACE_WORKFLOW_DEFAULT, NESTED_DEFAULT],
            [true, false, false]
        );
        // The AGENTS.md question says whether the section is missing or out of date.
        assert_eq!(
            agents_md_question_text(false),
            "Add the oughta section to AGENTS.md?"
        );
        assert_eq!(
            agents_md_question_text(true),
            "Update the oughta section in AGENTS.md?"
        );
        assert_eq!(ci_answer("\n"), Some(false));
        for default in [true, false] {
            assert_eq!(yes_no("\n", default), Some(default));
            assert_eq!(yes_no("  ", default), Some(default));
        }
        // Answers in any case, trimmed.
        for (answer, yes) in [("y", true), (" YES\r\n", true), ("Yes", true)] {
            assert_eq!(yes_no(answer, !yes), Some(yes), "{answer:?}");
        }
        for (answer, yes) in [("n", false), ("No\n", false), (" NO ", false)] {
            assert_eq!(yes_no(answer, !yes), Some(yes), "{answer:?}");
        }
        for answer in ["github", "GitHub\n", " GITHUB "] {
            assert_eq!(ci_answer(answer), Some(true), "{answer:?}");
        }
        for answer in ["none", "None\n", "n", "NO"] {
            assert_eq!(ci_answer(answer), Some(false), "{answer:?}");
        }
        // Anything else asks again.
        for answer in ["maybe", "yess", "1", "github actions"] {
            assert_eq!(yes_no(answer, true), None, "{answer:?}");
        }
        for answer in ["gitlab", "yes", "y", "git hub"] {
            assert_eq!(ci_answer(answer), None, "{answer:?}");
        }
    }

    #[test]
    fn line_diff_marks_removed_and_added_lines() {
        assert_eq!(
            line_diff("a\nb\nc\n", "a\nx\nc\nd\n"),
            ["  a", "- b", "+ x", "  c", "+ d"]
        );
    }

    #[test]
    fn the_workflow_is_pinned_to_this_version() {
        let pin = format!("download/v{}/", env!("CARGO_PKG_VERSION"));
        assert_eq!(WORKFLOW.matches(&pin).count(), 2);
    }
}
