//! `oughta init` (section 6.1): structure, re-run rules, questions.

use std::io::{IsTerminal, Write};
use std::path::Path;

use crate::cli::InitArgs;
use crate::error::{Error, Result};
use crate::project::{self, Project};

pub const GITIGNORE_LINES: [&str; 2] = ["rigs/*/state/", "run.lock"];

pub fn init(args: &InitArgs, out: &mut dyn Write) -> Result<()> {
    let cwd = std::env::current_dir().map_err(|e| Error::io(".", e))?;
    let cwd = project::canonical(&cwd);
    project::refuse_if_nested_at(&cwd, "init")?;
    let interactive = std::io::stdin().is_terminal();

    let creating = !cwd.join(".oughta").is_dir();
    if creating && let Some(parent_root) = cwd.parent().and_then(project::find_root) {
        let shown = relative_display(&parent_root, &cwd);
        if !interactive {
            return Err(Error::InitNested(shown));
        }
        let question = format!(
            "already inside the oughta project at `{shown}`; create a separate project here?"
        );
        if !ask_yes_no(&question, false, out)? {
            say(out, "Nothing created.")?;
            return Ok(());
        }
    }

    let project = Project::at(cwd);
    create_structure(&project, out)?;
    check_lock(&project)?;
    questions(&project, args, creating, interactive, out)?;
    closing_lines(&project, out)?;
    Ok(())
}

fn create_structure(project: &Project, out: &mut dyn Write) -> Result<()> {
    let dirs = [
        project.oughts_dir(),
        project.dot_dir(),
        project.rigs_dir(),
        project.shared_dir(),
        project.audits_dir(),
    ];
    for dir in dirs {
        if !dir.is_dir() {
            std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
            let shown = project::slash_relative(&dir, &project.root);
            say(out, &format!("Created {shown}/"))?;
        }
    }
    let gitignore = project.dot_dir().join(".gitignore");
    let existing = match std::fs::read_to_string(&gitignore) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(Error::io(&gitignore, e)),
    };
    let text = existing.clone().unwrap_or_default();
    let missing: Vec<&str> = GITIGNORE_LINES
        .iter()
        .copied()
        .filter(|line| !text.lines().any(|l| l.trim() == *line))
        .collect();
    if !missing.is_empty() {
        let mut new_text = text.clone();
        if !new_text.is_empty() && !new_text.ends_with('\n') {
            new_text.push('\n');
        }
        for line in &missing {
            new_text.push_str(line);
            new_text.push('\n');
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

pub fn say(out: &mut dyn Write, line: &str) -> Result<()> {
    writeln!(out, "{line}").map_err(|e| Error::io("<stdout>", e))
}

/// Asks on the terminal; an empty answer takes the default.
pub fn ask_yes_no(question: &str, default: bool, out: &mut dyn Write) -> Result<bool> {
    let hint = if default { "[Y/n]" } else { "[y/N]" };
    loop {
        write!(out, "{question} {hint} ").map_err(|e| Error::io("<stdout>", e))?;
        out.flush().map_err(|e| Error::io("<stdout>", e))?;
        let mut answer = String::new();
        std::io::stdin()
            .read_line(&mut answer)
            .map_err(|e| Error::io("<stdin>", e))?;
        match answer.trim().to_lowercase().as_str() {
            "" => return Ok(default),
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => say(out, "Please answer yes or no.")?,
        }
    }
}

fn relative_display(target: &Path, from: &Path) -> String {
    let up = from
        .strip_prefix(target)
        .map(|rest| rest.components().count())
        .unwrap_or(0);
    vec![".."; up].join("/")
}

/// Checks the lock as `run` would: a newer or damaged lock stops `init` (section 6.1).
fn check_lock(project: &Project) -> Result<()> {
    crate::lock::Lock::read(&project.lock_file()).map(|_| ())
}

/// The AGENTS.md and CI questions (M4).
fn questions(
    _project: &Project,
    _args: &InitArgs,
    _creating: bool,
    _interactive: bool,
    _out: &mut dyn Write,
) -> Result<()> {
    Ok(())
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
