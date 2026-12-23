use crate::common;
use common::{status_json, write};

#[test]
fn spec_other_files_ignored() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/notes.txt", "intent: [broken\n");
    write(p, "oughts/a.yaml.bak", "intent: [broken\n");
    write(p, "oughts/Drafts/Idea-1.md", "intent: [broken\n");
    write(p, "oughts/Drafts/deeper/x.json", "{}\n");
    // Named like an ought, but naming no path: not a link checked out as a file.
    write(p, "oughts/latest", "missing.yaml");
    write(p, "oughts/Notes/x", "nowhere");
    write(p, "oughts/a.yaml", "intent: x\nchecked: always\n");
    let s = status_json(p);
    let mut names: Vec<&String> = s.keys().collect();
    names.sort();
    assert_eq!(names, ["<orphans>", "a"], "only a is an ought");
}

#[test]
fn readmes_and_empty_directories_are_ignored() {
    let out = crate::helpers::spec::status_ok(&[
        ("oughts/README.md", "# notes"),
        ("oughts/empty/notes.txt", "x"),
        ("oughts/a.yaml", "intent: x\nchecked: always\n"),
    ]);
    assert!(out.contains(" a ") && !out.contains("empty"), "{out}");
}
