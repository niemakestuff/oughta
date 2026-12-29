use crate::common;
use crate::helpers::wording::*;
use common::{file, root};

#[test]
fn docs_have_the_planned_structure() {
    let has = |rel: &str| {
        assert!(
            root().join("docs").join(rel).is_file(),
            "docs/{rel} missing"
        )
    };
    for guide in [
        "glossary",
        "oughts-and-prose",
        "cues-and-probes",
        "rigs-and-shared",
        "drift-and-locking",
        "hashing-boundary",
        "meta-oughts",
        "working-with-agents",
    ] {
        has(&format!("guide/{guide}.md"));
    }
    for reference in [
        "spec-format",
        "lock-format",
        "drift-and-verdicts",
        "json-output",
        "guarantees",
    ] {
        has(&format!("reference/{reference}.md"));
    }
    // The guarantees page names every guarantee ought.
    let guarantees = file("docs/reference/guarantees.md");
    for line in file("oughts/tool/project/guarantees.yaml").lines() {
        if let Some(name) = line.strip_suffix(':')
            && name.starts_with('g')
            && !name.starts_with(' ')
        {
            assert!(
                guarantees.contains(&format!("`{name}`")),
                "reference/guarantees lacks {name}"
            );
        }
    }
    has("contract.md");
    for recipe in [
        "rust_code",
        "machine",
        "sensor",
        "native_tests",
        "meta_ought",
        "pinning",
        "invoking",
        "slow_ought",
        "manual_check",
        "model_judge",
        "cli",
        "service",
    ] {
        has(&format!("cookbook/{recipe}.md"));
        assert!(
            root().join("examples/cookbook").join(recipe).is_dir(),
            "examples/cookbook/{recipe} missing"
        );
    }
    for note in [
        "principles",
        "no-scheduler",
        "no-dsl",
        "why-starlark",
        "no-async-probes",
        "hashing-boundary",
        "build-under-test-reads-its-oughts",
        "docs-not-workflow",
    ] {
        has(&format!("design/{note}.md"));
    }
    let starlark = file("docs/design/why-starlark.md");
    for needed in [
        "Boa", "Rhai", "Rune", "Lua", "4.2 MB", "5.8 MB", "3–5 ms", "35 µs", "2 µs",
    ] {
        assert!(starlark.contains(needed), "why-starlark lacks {needed}");
    }
    // The CLI reference is generated from the clap definitions.
    let dir = tempfile::tempdir().unwrap();
    for command in ["init", "run", "drill", "status", "lock", "history"] {
        let help = stdout(dir.path(), &["help", command]);
        assert!(
            help.contains(&format!("Usage: oughta {command}")),
            "oughta help {command}:\n{help}"
        );
    }
}
