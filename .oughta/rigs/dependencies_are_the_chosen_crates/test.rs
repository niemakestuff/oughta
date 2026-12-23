use crate::common;
use crate::helpers::architecture::*;
use common::file;
use std::collections::BTreeSet;

#[test]
fn dependencies_are_the_chosen_crates() {
    let manifest = file("Cargo.toml");
    // Every key of the section, however it is spaced around `=` (`extra="1"` included).
    let names = |section: &str| -> BTreeSet<String> {
        let mut inside = false;
        let mut keys = BTreeSet::new();
        for line in manifest.lines().map(str::trim) {
            if line.starts_with('[') {
                inside = line == section;
            } else if inside
                && !line.starts_with('#')
                && let Some((key, _)) = line.split_once('=')
            {
                keys.insert(key.trim().trim_matches('"').to_string());
            }
        }
        keys
    };
    let set = |list: &[&str]| -> BTreeSet<String> { list.iter().map(|s| s.to_string()).collect() };
    assert_eq!(
        names("[dependencies]"),
        set(&[
            "clap",
            "serde-saphyr",
            "serde_json",
            "indexmap",
            "sha2",
            "ignore",
            "jiff",
            "wait-timeout",
            "ctrlc",
            "starlark",
            "thiserror",
            "anstream",
            "anstyle",
            "include_dir",
            // What the chosen crates need alongside them.
            "serde",
            "allocative",
            "starlark_map",
            "blake3",
            // The reader of the color conventions, for anstream and oughta's own code.
            "anstyle-query",
        ])
    );
    assert_eq!(names("[target.'cfg(unix)'.dependencies]"), set(&["nix"]));
    assert_eq!(
        names("[target.'cfg(windows)'.dependencies]"),
        set(&["windows-sys"])
    );
    assert_eq!(
        names("[dev-dependencies]"),
        set(&[
            "assert_cmd",
            "predicates",
            "tempfile",
            "insta",
            "trycmd",
            "serde_json"
        ])
    );
    assert_eq!(
        names("[target.'cfg(unix)'.dev-dependencies]"),
        set(&["nix"])
    );
    assert_eq!(
        names("[target.'cfg(windows)'.dev-dependencies]"),
        set(&["windows-sys"])
    );
    // No other dependency section, for any target.
    let sections: BTreeSet<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('[') && l.contains("dependencies"))
        .collect();
    assert_eq!(
        sections,
        BTreeSet::from([
            "[dependencies]",
            "[dev-dependencies]",
            "[target.'cfg(unix)'.dependencies]",
            "[target.'cfg(unix)'.dev-dependencies]",
            "[target.'cfg(windows)'.dependencies]",
            "[target.'cfg(windows)'.dev-dependencies]",
        ])
    );
    let dependencies = toml_section_keys(&manifest, "[dependencies]");
    assert!(
        dependencies["clap"].contains("\"derive\""),
        "clap without derive"
    );
    assert!(
        dependencies["ctrlc"].contains("\"termination\""),
        "ctrlc without termination"
    );
    assert!(
        dependencies["indexmap"].contains("\"serde\""),
        "indexmap without serde"
    );
    assert!(
        toml_section_keys(&manifest, "[target.'cfg(unix)'.dev-dependencies]")["nix"]
            .contains("\"term\""),
        "nix dev-dependency without term"
    );
}
