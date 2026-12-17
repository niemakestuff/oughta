//! Cookbook recipes are fixture projects (section 13.4): each one in `examples/cookbook/` has a
//! page in `docs/cookbook/` and drills clean on a fresh copy, on any machine.

mod common;

use std::path::{Path, PathBuf};

fn recipes() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cookbook");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty());
    dirs
}

/// Copies `from` into `to`, leaving out build output (`target/`) from local runs.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if entry.file_name() != "target" {
                copy_dir(&path, &dest);
            }
        } else {
            std::fs::copy(&path, &dest).unwrap();
        }
    }
}

#[test]
fn every_recipe_drills_clean_on_a_fresh_copy() {
    for recipe in recipes() {
        let dir = tempfile::tempdir().unwrap();
        copy_dir(&recipe, dir.path());
        let out = common::oughta(dir.path()).arg("drill").output().unwrap();
        assert!(
            out.status.success(),
            "{}: {}{}",
            recipe.display(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn every_recipe_has_a_page_and_every_page_a_recipe() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/cookbook");
    let names: Vec<String> = recipes()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    for name in &names {
        assert!(
            docs.join(format!("{name}.md")).is_file(),
            "docs/cookbook/{name}.md is missing"
        );
    }
    for page in std::fs::read_dir(&docs).unwrap() {
        let page = page.unwrap().path();
        let stem = page.file_stem().unwrap().to_string_lossy().into_owned();
        assert!(
            names.contains(&stem),
            "{} has no example in examples/cookbook/",
            page.display()
        );
    }
}
