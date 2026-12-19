//! Helpers of the native tests from tests/architecture.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, file, oughta, root, write};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Every package in Cargo.lock, by name, with the names of its dependencies.
pub(crate) fn locked_packages() -> BTreeMap<String, BTreeSet<String>> {
    let mut packages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut name = String::new();
    let mut in_dependencies = false;
    for line in file("Cargo.lock").lines() {
        let line = line.trim();
        if line == "[[package]]" {
            in_dependencies = false;
        } else if let Some(n) = line.strip_prefix("name = ") {
            name = n.trim_matches('"').to_string();
            packages.entry(name.clone()).or_default();
        } else if line == "dependencies = [" {
            in_dependencies = true;
        } else if in_dependencies && line == "]" {
            in_dependencies = false;
        } else if in_dependencies {
            let dependency = line.trim_matches([',', '"']);
            let dependency = dependency.split(' ').next().unwrap().to_string();
            packages.get_mut(&name).unwrap().insert(dependency);
        }
    }
    assert!(
        packages.contains_key("oughta"),
        "Cargo.lock lists no oughta"
    );
    packages
}

/// The keys of one `[section]` of Cargo.toml (dependency names).
pub(crate) fn toml_section_keys(text: &str, section: &str) -> BTreeMap<String, String> {
    let mut keys = BTreeMap::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == section;
            continue;
        }
        if inside
            && !line.is_empty()
            && !line.starts_with('#')
            && let Some((key, value)) = line.split_once(" = ")
        {
            keys.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    keys
}

/// Every Rust source file under `src/`, with its text.
pub(crate) fn sources() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    let mut stack = vec![root().join("src")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                files.push((path, text));
            }
        }
    }
    files
}

/// Source files that contain any of `needles`.
pub(crate) fn sources_containing(needles: &[&str]) -> Vec<String> {
    sources()
        .into_iter()
        .filter(|(_, text)| needles.iter().any(|n| text.contains(n)))
        .map(|(path, _)| path.display().to_string())
        .collect()
}

pub(crate) fn locked_among(names: &[&str]) -> Vec<String> {
    let packages = locked_packages();
    names
        .iter()
        .filter(|n| packages.contains_key(**n))
        .map(|n| n.to_string())
        .collect()
}

/// Every file and folder under `dir`, relative to it, with `/` separators; folders end in `/`.
pub(crate) fn all_files(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(d).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                files.push(format!("{rel}/"));
                stack.push(path);
            } else {
                files.push(rel);
            }
        }
    }
    files.sort();
    files
}

/// Crates that would build C or assembly by default, and the Cargo.toml line that stops it.
pub(crate) const MADE_PURE: &[(&str, &str)] = &[(
    "blake3",
    "blake3 = { version = \"1\", features = [\"pure\"] }",
)];

/// `*-sys` crates that are pure-Rust bindings, not wrappers of a C library.
pub(crate) const PURE_SYS: &[&str] = &["windows-sys", "linux-raw-sys"];

pub(crate) fn version_parts(version: &str) -> Vec<u32> {
    version.split('.').map(|p| p.parse().unwrap()).collect()
}
