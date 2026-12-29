//! Project docs an ought's intent names that its rig never reads. An ought about what a README or
//! a docs page says is checked against that file only if its rig reads it; one that restates the
//! file's examples in its intent checks a copy. `oughta lock` points them out under the ought.
//! Advisory only: it never changes what is locked or an exit code.

use std::collections::BTreeSet;
use std::path::Path;

use crate::hash::Ignores;
use crate::project::Project;

/// Extensions of the files counted as docs people read.
const DOC_EXTENSIONS: [&str; 3] = [".md", ".rst", ".txt"];
/// Files larger than this aren't read as rig source.
const MAX_SOURCE_BYTES: u64 = 1 << 20;

/// The line `oughta lock` shows under an ought whose intent names `path` and whose rig never
/// mentions it.
pub fn advice(path: &str) -> String {
    format!(
        "note: the intent names {path}, but the rig never reads it. An ought about what a file says reads that file (`oughta help agents`, \"The spec is the source of truth\")."
    )
}

/// The docs `intent` names that exist in the project at `root`, their paths matched in any case,
/// and that no text of `sources` (the rig's source, its cue included) mentions, each once, in the
/// order named. `sources` is called only when the intent names a doc that exists.
pub fn unread(root: &Path, intent: &str, sources: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let docs: Vec<String> = named(intent)
        .into_iter()
        .filter(|path| is_file_in_any_case(root, path))
        .collect();
    if docs.is_empty() {
        return docs;
    }
    let sources: Vec<String> = sources()
        .iter()
        .map(|s| s.to_lowercase().replace('\\', "/"))
        .collect();
    docs.into_iter()
        .filter(|path| !mentioned(&sources, path))
        .collect()
}

/// Whether `path` (with `/` separators) names a file under `root`, each name matched in any case,
/// the same on every file system.
fn is_file_in_any_case(root: &Path, path: &str) -> bool {
    if root.join(path).is_file() {
        return true;
    }
    let mut dir = root.to_path_buf();
    for name in path.split('/') {
        let name = name.to_lowercase();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return false;
        };
        let Some(entry) = entries
            .flatten()
            .find(|e| e.file_name().to_string_lossy().to_lowercase() == name)
        else {
            return false;
        };
        dir = entry.path();
    }
    dir.is_file()
}

/// The doc paths (`README.md`, `docs/api.md`) `intent` names, relative to the project root,
/// outside `oughts/` and `.oughta/`, each once.
fn named(intent: &str) -> Vec<String> {
    let path_char = |c: char| c.is_alphanumeric() || "_-./\\".contains(c);
    let mut found: Vec<String> = Vec::new();
    for word in intent.split(|c: char| !path_char(c)) {
        let word = word.replace('\\', "/");
        // A path ending a sentence: "... in README.md."
        let word = word.trim_end_matches('.');
        let word = word.strip_prefix("./").unwrap_or(word);
        let lower = word.to_lowercase();
        let file_name = lower.rsplit('/').next().unwrap_or("");
        let is_doc = DOC_EXTENSIONS
            .iter()
            .any(|ext| file_name.len() > ext.len() && file_name.ends_with(ext));
        let outside_project =
            word.starts_with('/') || word.split('/').any(|part| part == ".." || part.is_empty());
        let oughtas_own = lower.starts_with("oughts/") || lower.starts_with(".oughta/");
        if is_doc && !outside_project && !oughtas_own && !found.iter().any(|f| f == word) {
            found.push(word.to_string());
        }
    }
    found
}

/// Whether some source (lower case, with `/` separators) names `path`, or a folder holding it
/// as a quoted string (`"docs"`, `'docs/'`), as a rig that lists a folder's files does.
fn mentioned(sources: &[String], path: &str) -> bool {
    let path = path.to_lowercase();
    let folders: Vec<&str> = path.match_indices('/').map(|(at, _)| &path[..at]).collect();
    sources.iter().any(|text| {
        text.contains(&path)
            || folders.iter().any(|folder| {
                ["\"", "'"].iter().any(|q| {
                    text.contains(&format!("{q}{folder}{q}"))
                        || text.contains(&format!("{q}{folder}/{q}"))
                })
            })
    })
}

/// The text of what the rigs in `rigs` run: every file of their rig folders that the hashing
/// boundary holds, apart from `state/`, and every file in `.oughta/shared/` that one of those
/// texts names by its path there (`load("shared:docs.star", …)`, a script the probe runs),
/// transitively.
pub fn rig_sources(project: &Project, ignores: &Ignores, rigs: &BTreeSet<String>) -> Vec<String> {
    let mut texts = Vec::new();
    for name in rigs {
        let dir = project.rig_dir(name);
        for file in crate::hash::list_files(&dir, &dir, ignores).unwrap_or_default() {
            if file.read
                && !file.rel.starts_with("state/")
                && let Some(text) = read(&file.path)
            {
                texts.push(text);
            }
        }
    }
    let shared = project.shared_dir();
    let mut pending = crate::hash::list_files(&shared, &shared, ignores).unwrap_or_default();
    loop {
        let (named, rest): (Vec<_>, Vec<_>) = pending
            .into_iter()
            .partition(|f| texts.iter().any(|t| t.contains(f.rel.as_str())));
        if named.is_empty() {
            return texts;
        }
        texts.extend(
            named
                .iter()
                .filter(|f| f.read)
                .filter_map(|f| read(&f.path)),
        );
        pending = rest;
    }
}

fn read(file: &Path) -> Option<String> {
    if std::fs::metadata(file).ok()?.len() > MAX_SOURCE_BYTES {
        return None;
    }
    let bytes = std::fs::read(file).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/unread_doc_what_counts/unit.rs"]
mod unread_doc_what_counts;
