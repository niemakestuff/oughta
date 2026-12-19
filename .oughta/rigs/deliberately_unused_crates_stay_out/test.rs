use crate::common;
use crate::helpers::architecture::*;
use common::file;
use std::collections::BTreeSet;

#[test]
fn deliberately_unused_crates_stay_out() {
    let manifest = file("Cargo.toml");
    let mut direct: BTreeSet<String> = BTreeSet::new();
    for section in [
        "[dependencies]",
        "[dev-dependencies]",
        "[build-dependencies]",
        "[target.'cfg(unix)'.dependencies]",
        "[target.'cfg(windows)'.dependencies]",
    ] {
        direct.extend(toml_section_keys(&manifest, section).into_keys());
    }
    assert!(!direct.contains("anyhow"), "anyhow is a direct dependency");
    let files = sources_containing(&["anyhow"]);
    assert!(files.is_empty(), "anyhow used in {files:?}");
    // anyhow only comes in through starlark.
    let packages = locked_packages();
    let through: Vec<&String> = packages
        .iter()
        .filter(|(_, deps)| deps.contains("anyhow"))
        .map(|(name, _)| name)
        .filter(|name| !["starlark", "starlark_syntax", "pagable"].contains(&name.as_str()))
        .collect();
    assert!(through.is_empty(), "anyhow comes in through {through:?}");
    let found = locked_among(&[
        "git2",
        "gix",
        "libgit2-sys",
        "config",
        "figment",
        "confy",
        "handlebars",
        "tera",
        "askama",
        "minijinja",
        "tinytemplate",
        "liquid",
    ]);
    assert!(
        found.is_empty(),
        "git, config or templating crates: {found:?}"
    );
}
