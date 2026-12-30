use crate::common;
use common::{markdown_files, root};
use std::path::{Path, PathBuf};

#[test]
fn design_notes_open_with_their_decision() {
    let mut notes = Vec::new();
    markdown_files(&root().join("docs/design"), &mut notes);
    assert_eq!(notes.len(), 8);
    let mut spec_files = Vec::new();
    yaml_files(&root().join("oughts"), &mut spec_files);
    let spec: String = spec_files
        .iter()
        .map(|file| std::fs::read_to_string(file).unwrap())
        .collect::<Vec<_>>()
        .join(
            "
",
        )
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for note in notes {
        let name = note.file_stem().unwrap().to_str().unwrap();
        if name == "principles" {
            continue;
        }
        let link = format!("This is the decision in oughta help design/{name}.");
        assert!(
            spec.contains(&link),
            "no ought records the decision in {name}: its intent should say {link:?}"
        );
        let text = std::fs::read_to_string(&note)
            .unwrap()
            .replace("\r\n", "\n");
        let mut lines = text.lines();
        let title = lines.next().unwrap();
        assert!(title.starts_with("# Design note: "), "{}", note.display());
        assert_eq!(lines.next(), Some(""), "{}", note.display());
        let decision = lines.next().unwrap();
        assert!(
            decision.starts_with("**Decision.** ") && decision.len() > 20,
            "{} doesn't open with its decision",
            note.display()
        );
    }
}

/// Every `.yaml` file under `dir`.
fn yaml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            yaml_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "yaml") {
            out.push(path);
        }
    }
}
