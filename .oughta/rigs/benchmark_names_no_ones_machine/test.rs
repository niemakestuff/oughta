use crate::common;
use common::root;
use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().unwrap() != "__pycache__" {
                files(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

/// Whether `text` names a home folder: C:/Users/NAME, /home/NAME or /Users/NAME, with / or \
/// between the parts, in any case.
fn names_a_home_folder(text: &str) -> bool {
    let text = text.to_lowercase().replace('\\', "/");
    let text = text.replace("//", "/");
    ["c:/users/", "/home/", "/users/"].iter().any(|home| {
        text.match_indices(home).any(|(at, _)| {
            let rest = &text[at + home.len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '.' || *c == '_' || *c == '-')
                .collect();
            !name.is_empty()
                && rest[name.len()..].starts_with('/')
                && !matches!(name.as_str(), "name" | "user" | "username" | "me" | "you")
        })
    })
}

#[test]
fn benchmark_names_no_ones_machine() {
    assert!(names_a_home_folder(r"C:\Users\pat\AppData"));
    assert!(names_a_home_folder("/home/pat/x"));
    assert!(names_a_home_folder("/Users/pat/x"));
    assert!(!names_a_home_folder("C:/Users/NAME/x"));
    assert!(!names_a_home_folder("users/ of the app"));
    let mut all = Vec::new();
    files(&root().join(".agents/skills/benchmark"), &mut all);
    assert!(all.len() > 50, "only {} files", all.len());
    let named: Vec<String> = all
        .iter()
        .filter(|f| {
            let bytes = std::fs::read(f).unwrap();
            names_a_home_folder(&String::from_utf8_lossy(&bytes))
        })
        .map(|f| f.display().to_string())
        .collect();
    assert!(named.is_empty(), "files naming a home folder: {named:?}");
}
