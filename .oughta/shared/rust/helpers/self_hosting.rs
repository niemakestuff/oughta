//! Helpers of the native tests from tests/self_hosting.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{file, root, rust_files};
use std::path::Path;
use std::process::Command;

/// The names of every `fn` in the native tests (in tests/, rig folders and `.oughta/shared/`) and
/// the source.
pub(crate) fn test_function_names() -> Vec<String> {
    let mut files = Vec::new();
    rust_files(&root().join("tests"), &mut files);
    rust_files(&root().join("src"), &mut files);
    rust_files(&root().join(".oughta"), &mut files);
    let mut names = Vec::new();
    for path in files {
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if let Some(rest) = line.trim_start().strip_prefix("fn ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                names.push(name);
            }
        }
    }
    names
}

/// Every `.yaml` file under `dir`.
pub(crate) fn yaml_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            yaml_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "yaml") {
            out.push(path);
        }
    }
}

/// The target of a symlink as git stores it, or None if `path` isn't a symlink in the index.
pub(crate) fn git_symlink(path: &str) -> Option<String> {
    let staged = Command::new("git")
        .args(["ls-files", "-s", "--", path])
        .current_dir(root())
        .output()
        .expect("git runs");
    let line = String::from_utf8_lossy(&staged.stdout).into_owned();
    if !line.starts_with("120000 ") {
        return None;
    }
    let blob = line.split_whitespace().nth(1)?.to_string();
    let target = Command::new("git")
        .args(["cat-file", "-p", &blob])
        .current_dir(root())
        .output()
        .expect("git runs");
    Some(
        String::from_utf8_lossy(&target.stdout)
            .trim_end_matches('/')
            .to_string(),
    )
}

/// A native test: the cargo target it's in (`test:FILE` or `bin`) and its full name.
pub(crate) struct NativeTest {
    pub(crate) target: String,
    pub(crate) name: String,
}

/// Every `#[test]` in `tests/*.rs`, in the `mod tests` blocks of `src/`, and in rig folders: a
/// rig's test.rs is module RIG of the `rigs` target, its unit.rs module RIG of the src/ module that
/// declares it.
pub(crate) fn native_tests() -> Vec<NativeTest> {
    let mut found = Vec::new();
    let mut collect = |target: String, prefix: String, text: &str| {
        let mut pending = false;
        let mut in_tests_mod = false;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with("mod tests") {
                in_tests_mod = true;
            }
            if line.starts_with("#[test]") {
                pending = true;
                continue;
            }
            // An #[ignore]d test never runs on its own: it's a child another test starts (the
            // crash tests in src/main.rs). A rig running it by name would find nothing to run.
            if pending && line.starts_with("#[ignore") {
                pending = false;
                continue;
            }
            if pending && let Some(rest) = line.strip_prefix("fn ") {
                let name = rest.split(['(', '<']).next().unwrap().trim().to_string();
                let module = if in_tests_mod { "tests::" } else { "" };
                found.push(NativeTest {
                    target: target.clone(),
                    name: format!("{prefix}{module}{name}"),
                });
                pending = false;
            }
        }
    };
    for entry in std::fs::read_dir(root().join("tests")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).unwrap();
            collect(format!("test:{stem}"), String::new(), &text);
        }
    }
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    // The src/ module that declares each rig's unit.rs.
    let mut unit_modules: Vec<(String, String)> = Vec::new();
    for path in files {
        let rel = path.strip_prefix(root().join("src")).unwrap();
        let mut parts: Vec<String> = rel
            .with_extension("")
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        if parts.last().is_some_and(|p| p == "mod" || p == "main") {
            parts.pop();
        }
        let prefix: String = parts.iter().map(|p| format!("{p}::")).collect();
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            if let Some(rest) = line.split("/.oughta/rigs/").nth(1)
                && let Some(rig) = rest.strip_suffix("/unit.rs\"]")
            {
                unit_modules.push((rig.to_string(), prefix.clone()));
            }
        }
        collect("bin".to_string(), prefix, &text);
    }
    for entry in std::fs::read_dir(root().join(".oughta/rigs")).unwrap() {
        let folder = entry.unwrap().path();
        let rig = folder.file_name().unwrap().to_string_lossy().into_owned();
        if let Ok(text) = std::fs::read_to_string(folder.join("test.rs")) {
            collect("test:rigs".to_string(), format!("{rig}::"), &text);
        }
        if let Ok(text) = std::fs::read_to_string(folder.join("unit.rs")) {
            // Declared nowhere, it isn't compiled: `?` names a module no rig can select.
            let module = unit_modules
                .iter()
                .find(|(r, _)| *r == rig)
                .map_or("?::".to_string(), |(_, m)| m.clone());
            collect("bin".to_string(), format!("{module}{rig}::"), &text);
        }
    }
    found
}

/// What one `run_tests(ctx, [...])` call in a rig selects.
pub(crate) struct Selection {
    /// The targets picked with `--test` or `--bin`; none means all of them.
    pub(crate) targets: Vec<String>,
    pub(crate) exact: bool,
    pub(crate) filters: Vec<String>,
}

impl Selection {
    pub(crate) fn selects(&self, test: &NativeTest) -> bool {
        if !self.targets.is_empty() && !self.targets.contains(&test.target) {
            return false;
        }
        self.filters.is_empty()
            || self.filters.iter().any(|f| {
                if self.exact {
                    test.name == *f
                } else {
                    test.name.contains(f.as_str())
                }
            })
    }
}

/// The concrete oughts of oughta's own spec that count: not WIP. A rig folder of any other name
/// (a WIP ought's, an orphan) is never read.
pub(crate) fn counting_oughts() -> Vec<String> {
    let status = common::status_json(root());
    let names: Vec<String> = status
        .iter()
        .filter(|(_, e)| e["kind"] == "concrete" && e["drift"] != "WIP")
        .map(|(name, _)| name.clone())
        .collect();
    assert!(names.len() > 100, "found only {} oughts", names.len());
    names
}

/// The `cargo test` arguments of every `run_tests(ctx, [...])` call in the rigs of `oughts`, and
/// the tests every `run_rig_tests(ctx, ...)` call names.
pub(crate) fn rig_selections(oughts: &[String]) -> Vec<Selection> {
    let mut selections = Vec::new();
    for name in oughts {
        let rig = root().join(".oughta/rigs").join(name).join("rig.star");
        let Ok(text) = std::fs::read_to_string(&rig) else {
            continue;
        };
        for call in text.split("run_tests(ctx, [").skip(1) {
            let list = call.split(']').next().unwrap();
            let args: Vec<String> = list
                .split('"')
                .skip(1)
                .step_by(2)
                .map(str::to_string)
                .collect();
            let mut selection = Selection {
                targets: Vec::new(),
                exact: false,
                filters: Vec::new(),
            };
            let mut after_separator = false;
            let mut i = 0;
            while i < args.len() {
                let arg = args[i].as_str();
                match (after_separator, arg) {
                    (false, "--") => after_separator = true,
                    (false, "--test") => {
                        selection.targets.push(format!("test:{}", args[i + 1]));
                        i += 1;
                    }
                    (false, "--bin") => {
                        selection.targets.push("bin".to_string());
                        i += 1;
                    }
                    (_, "--exact") => selection.exact = true,
                    (true, "--skip") => i += 1,
                    (_, flag) if flag.starts_with('-') => {}
                    (_, filter) => selection.filters.push(filter.to_string()),
                }
                i += 1;
            }
            selections.push(selection);
        }
        for call in text.split("run_rig_tests(").skip(1) {
            // The call's arguments up to its closing parenthesis, on one line however they're
            // spread over lines, so a call written over several lines backs its tests too.
            let mut depth = 1;
            let end = call
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .map_or(call.len(), |(at, _)| at);
            let call = call[..end]
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace("[ ", "[");
            let Some(call) = call.strip_prefix("ctx") else {
                continue;
            };
            let strings = |list: &str| -> Vec<String> {
                list.split(']')
                    .next()
                    .unwrap()
                    .split('"')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_string)
                    .collect()
            };
            let tests = call
                .strip_prefix(", [")
                .or_else(|| call.split(", tests = [").nth(1))
                .map(strings)
                .unwrap_or_default();
            let unit_tests = call
                .split("unit_tests = [")
                .nth(1)
                .map(strings)
                .unwrap_or_default();
            // src/main.rs is the crate root: its modules' paths start with the rig's name.
            let module = match call
                .split("unit_module = \"")
                .nth(1)
                .and_then(|m| m.split('"').next())
            {
                Some("main") | None => String::new(),
                Some(m) => format!("{m}::"),
            };
            let mut selection = Selection {
                targets: Vec::new(),
                exact: true,
                filters: Vec::new(),
            };
            if !tests.is_empty() {
                selection.targets.push("test:rigs".to_string());
                selection
                    .filters
                    .extend(tests.iter().map(|t| format!("{name}::{t}")));
            }
            if !unit_tests.is_empty() {
                selection.targets.push("bin".to_string());
                selection
                    .filters
                    .extend(unit_tests.iter().map(|t| format!("{module}{name}::{t}")));
            }
            // A call that names its tests through a variable backs none: with no filters, a
            // selection would back every test.
            if !selection.filters.is_empty() {
                selections.push(selection);
            }
        }
    }
    selections
}

/// A fresh project with oughta's own `.oughta/shared/` helpers and the concrete ought `x`
/// (`checked: always`) under the abstract `t`, whose rig is `rig`, locked.
pub(crate) fn shared_project(rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    for name in ["cargo_test.star", "changed.star"] {
        common::write(
            p,
            &format!(".oughta/shared/{name}"),
            &file(&format!(".oughta/shared/{name}")),
        );
    }
    common::write(
        p,
        "oughts/t.yaml",
        "intent: t\n\nx:\n  intent: x\n  checked: always\n",
    );
    common::write(p, ".oughta/rigs/x/rig.star", rig);
    let (code, out) = common::lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// `oughta run x --format json` with `env` set: (verdict, reason, print() output).
pub(crate) fn read_x(dir: &Path, env: &[(&str, &str)]) -> (String, String, String) {
    let mut cmd = common::oughta(dir);
    cmd.args(["run", "x", "--format", "json"]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
    let row = &v["oughts"][0];
    let text = |key: &str| row[key].as_str().unwrap_or("").to_string();
    (
        text("verdict"),
        text("reason"),
        text("output").trim().to_string(),
    )
}
