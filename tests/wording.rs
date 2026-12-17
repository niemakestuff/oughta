//! Documentation and project wording (sections 0 and 13).

mod common;

use std::path::{Path, PathBuf};

use common::{oughta, write};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn file(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
}

fn stdout(dir: &Path, args: &[&str]) -> String {
    let out = oughta(dir).args(args).output().unwrap();
    String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
}

const SHORT_DESCRIPTION: &str = "A test runner where each test is a plain-English statement and a small program that checks it.";

#[test]
fn glossary_defines_exactly_the_terms() {
    let dir = tempfile::tempdir().unwrap();
    let text = stdout(dir.path(), &["help", "guide/glossary"]);
    let terms: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("| **"))
        .filter_map(|l| l.split("** |").next())
        .collect();
    assert_eq!(
        terms,
        [
            "ought",
            "concrete ought",
            "abstract ought",
            "WIP",
            "spec",
            "intent",
            "when",
            "cue",
            "probe",
            "rig",
            "shared",
            "subject",
            "native tests",
            "reading",
            "verdict",
            "drill",
            "drift",
            "meta-ought",
            "lock",
        ]
    );
    for listed in [
        "`PASS`, `FAIL`, `UNKNOWN`, `ERROR`",
        "`DRILL PASS`, `DRILL FAIL` or `ERROR`",
        "`OK`, `WIP`, `MISSING`, `STALE`, `MODIFIED`, `BROKEN`, `ORPHAN`",
        "`.oughta/oughta.lock`",
        "`.oughta/rigs/<name>/`",
        "`.oughta/shared/`",
    ] {
        assert!(text.contains(listed), "the glossary lacks {listed}");
    }
}

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

#[test]
fn docs_have_one_source_printed_verbatim() {
    let docs = root().join("docs");
    let mut pages = Vec::new();
    markdown_files(&docs, &mut pages);
    assert!(pages.len() > 40, "only {} pages in docs/", pages.len());
    let dir = tempfile::tempdir().unwrap();
    for page in pages {
        let rel = page
            .strip_prefix(&docs)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let topic = rel.strip_suffix(".md").unwrap();
        let topic = topic.strip_prefix("errors/").unwrap_or(topic);
        let printed = stdout(dir.path(), &["help", topic]);
        let source = std::fs::read_to_string(&page)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(printed.trim_end(), source.trim_end(), "oughta help {topic}");
    }
    // Nothing else documents the tool: no website, llms.txt, man pages or JSON Schemas.
    let mut stray = Vec::new();
    for entry in std::fs::read_dir(root()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        // Local files git ignores aren't part of the project.
        let ignored = std::process::Command::new("git")
            .args(["check-ignore", "-q", &name])
            .current_dir(root())
            .status()
            .is_ok_and(|status| status.success());
        if ignored {
            continue;
        }
        let allowed = ["README.md", "AGENTS.md", "CLAUDE.md", "CHANGELOG.md"];
        if name.ends_with(".md") && !allowed.contains(&name.as_str()) {
            stray.push(name.clone());
        }
        if [
            "llms.txt",
            "llms-full.txt",
            "man",
            "site",
            "website",
            "book",
            "schemas",
        ]
        .contains(&name.as_str())
        {
            stray.push(name);
        }
    }
    assert!(stray.is_empty(), "docs outside docs/: {stray:?}");
}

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
        "previous-build-tests-next",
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

#[test]
fn errors_start_with_their_code() {
    let source = file("src/error.rs");
    let mut codes = Vec::new();
    for (at, _) in source.match_indices("#[error(") {
        let rest = source[at + "#[error(".len()..].trim_start();
        let message = rest.strip_prefix('"').expect("an error message literal");
        let code = &message[..message.len().min(7)];
        let b = code.as_bytes();
        assert!(
            b.len() == 7
                && b[0] == b'E'
                && b[1..5].iter().all(u8::is_ascii_digit)
                && &code[5..] == ": ",
            "an error doesn't start with its code: {}",
            &message[..message.len().min(60)]
        );
        codes.push(code[..5].to_string());
    }
    assert!(codes.len() > 30, "found only {} errors", codes.len());
    let mut unique = codes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), codes.len(), "an error code is used twice");
    // Human output starts with the code; JSON carries it as a field.
    let dir = common::project();
    let out = oughta(dir.path()).args(["run", "nope"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0102: "));
    let out = oughta(dir.path())
        .args(["run", "nope", "--format", "json"])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["error"]["code"], "E0102");
}

#[test]
fn not_run_output_says_how_to_run_it() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/billing.yaml",
        "intent: Billing is right.\n\nrefund_window:\n  intent: Refunds work for 30 days.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        common::PASSING_RIG,
    );
    let text = stdout(p, &["run"]);
    for needed in [
        "E0201: refund_window is MISSING",
        "then run: oughta lock refund_window",
        "To run it anyway: oughta run refund_window --skip-cue --drift MISSING",
    ] {
        assert!(text.contains(needed), "run output lacks {needed}:\n{text}");
    }
}

#[test]
fn readme_opens_with_the_project_wording() {
    let readme = file("README.md");
    let intro = "# oughta\n\n> Write what ought to be true. Check that it is.\n\n\
oughta keeps a list of statements about your system, written in plain English, and a check for each one that tells whether it's true. It runs the checks when they're relevant, records the results, and tells you when a check no longer matches its statement.\n\n\
Checks are written in Starlark, a small Python-like language that oughta runs itself. They can check anything a command can reach: code, files, services, hardware. They're usually written by agents.\n\n\
## Example\n\n";
    assert!(
        readme.starts_with(intro),
        "README doesn't open with the tagline, the intro and the example"
    );
    let example = "```yaml\n# oughts/infra/servers.yaml\n";
    assert!(readme[intro.len()..].starts_with(example));
    let reference = file("examples/reference/oughts/infra/servers.yaml");
    let shown_ought = "intent: The production server is healthy and recoverable.\n\nbackups_fresh:\n  intent: The newest backup in /mnt/backup is under 26 hours old and not empty.\n  when: once a day, in the morning\n```";
    assert!(readme.contains(shown_ought), "the README example changed");
    assert!(
        reference.starts_with(shown_ought.trim_end_matches('`')),
        "the README example isn't the reference example's backups_fresh"
    );
    let features = "## Features\n\n\
- Statements are plain text in YAML files.\n\
- Checks are small Starlark programs run by oughta itself: nothing else to install.\n\
- Changing a statement or its check is detected until the change is accepted.\n\
- A single binary for Linux, macOS and Windows. No config file.\n\n";
    assert!(readme.contains(features), "the README features changed");
    let headings: Vec<&str> = readme.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings,
        [
            "## Example",
            "## Features",
            "## Install",
            "## Quickstart",
            "## Links",
            "## License"
        ]
    );
}

#[test]
fn package_metadata_uses_the_project_wording() {
    let manifest = file("Cargo.toml");
    let release = file(".github/workflows/release.yml");
    // One name everywhere: the crate, the npm package and the wheels.
    assert!(manifest.contains("[package]\nname = \"oughta\"\n"));
    assert!(release.contains("Name: oughta\\n"), "the wheel's name");
    assert!(manifest.contains(&format!("description = \"{SHORT_DESCRIPTION}\"")));
    let keywords = "[\"testing\", \"specification\", \"agents\", \"cli\", \"verification\"]";
    assert!(
        manifest.contains(&format!("keywords = {keywords}")),
        "Cargo.toml keywords"
    );
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(npm["name"], "oughta");
    assert_eq!(npm["description"], SHORT_DESCRIPTION);
    assert_eq!(
        npm["keywords"],
        serde_json::json!(["testing", "specification", "agents", "cli", "verification"])
    );
    assert!(
        release.contains(&format!("Summary: {SHORT_DESCRIPTION}")),
        "the wheel's Summary"
    );
    let dir = tempfile::tempdir().unwrap();
    let help = stdout(dir.path(), &["--help"]);
    assert_eq!(help.lines().next(), Some(SHORT_DESCRIPTION));
}

#[test]
fn docs_use_no_selling_words() {
    const SELLING: &[&str] = &[
        "amazing",
        "awesome",
        "beautiful",
        "blazing",
        "blazingly",
        "cutting-edge",
        "delightful",
        "easiest",
        "easily",
        "effortless",
        "effortlessly",
        "elegant",
        "fastest",
        "game-changing",
        "incredibly",
        "innovative",
        "lightning-fast",
        "magic",
        "magical",
        "perfect",
        "perfectly",
        "powerful",
        "revolutionary",
        "robust",
        "seamless",
        "seamlessly",
        "simply",
        "state-of-the-art",
        "ultimate",
        "world-class",
    ];
    let mut pages = vec![root().join("README.md")];
    markdown_files(&root().join("docs"), &mut pages);
    let mut found = Vec::new();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap().to_lowercase();
        let words = text.split(|c: char| !(c.is_alphanumeric() || c == '-'));
        for word in words {
            if SELLING.contains(&word) {
                let rel = page.strip_prefix(root()).unwrap().display().to_string();
                found.push(format!("{rel}: {word}"));
            }
        }
    }
    assert!(found.is_empty(), "selling words: {found:?}");
}
