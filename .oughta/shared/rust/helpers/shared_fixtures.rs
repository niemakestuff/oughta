//! Helpers of the native tests of shared fixtures.
#![allow(dead_code)]

use crate::common::{json, lock, project, write};
use std::collections::BTreeMap;
use std::path::Path;

/// A command, as a Starlark list, that appends a line to `count.txt` in the project root: each
/// line is one creation of a fixture.
pub(crate) fn append_cmd() -> &'static str {
    if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo x>>count.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo x >> count.txt\"]"
    }
}

/// How many times a fixture was created: the lines of `count.txt`.
pub(crate) fn created(p: &Path) -> usize {
    std::fs::read_to_string(p.join("count.txt"))
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}

/// A project whose spec is `oughts/top.yaml` holding one `checked: always` ought per rig of
/// `rigs` (name, rig.star), plus `files`, locked.
pub(crate) fn fixture_project(rigs: &[(&str, &str)], files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = project();
    let p = dir.path();
    let mut spec = String::from("intent: top\n");
    for (name, rig) in rigs {
        spec.push_str(&format!(
            "\n{name}:\n  intent: {name}.\n  checked: always\n"
        ));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), rig);
    }
    write(p, "oughts/top.yaml", &spec);
    for (rel, text) in files {
        write(p, rel, text);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// `oughta run ARGS --format json`: exit code and each read ought's verdict and reason, by name.
pub(crate) fn readings(p: &Path, args: &[&str]) -> (i32, BTreeMap<String, (String, String)>) {
    let mut all = vec!["run"];
    all.extend(args);
    let (code, v) = json(p, &all);
    let rows = v["oughts"].as_array().cloned().unwrap_or_default();
    let found = rows
        .iter()
        .map(|r| {
            (
                r["name"].as_str().unwrap_or("").to_string(),
                (
                    r["verdict"].as_str().unwrap_or("").to_string(),
                    r["reason"].as_str().unwrap_or("").to_string(),
                ),
            )
        })
        .collect();
    (code, found)
}

/// A rig whose probe uses the fixture `name` loaded from `shared:FILE`, and gives
/// `Verdict.Unknown("KIND: MESSAGE")` on an Err, else what `judge` returns for the value
/// (`value` in the expression), all within `timeout_in_ms`.
pub(crate) fn fixture_rig(file: &str, name: &str, judge: &str, timeout_in_ms: u32) -> String {
    format!(
        "load(\"shared:{file}\", \"{name}\")\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    found = ctx.use_shared_fixture({name})\n    if not found.is_ok:\n        return Verdict.Unknown(\"%s: %s\" % (found.error.kind, found.error.message))\n    value = found.value\n    return {judge}\n\n\
def main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = {timeout_in_ms})\n"
    )
}
