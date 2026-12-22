use crate::common;
use common::{output, read, root, setup};
use serde_json::Value;
use std::collections::BTreeSet;

/// Every word-like token (letters, digits and `_`) under `oughts/`.
fn spec_tokens() -> BTreeSet<String> {
    let mut files = Vec::new();
    let mut dirs = vec![root().join("oughts")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "yaml") {
                files.push(std::fs::read_to_string(path).unwrap());
            }
        }
    }
    files
        .iter()
        .flat_map(|text| text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')))
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

/// The keys of every object in `v`, at any depth, but for the ought names that key the map
/// under `oughts` (in the lock and audit logs), which are data.
fn json_keys(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(map) => {
            for (k, x) in map {
                out.insert(k.clone());
                match (k.as_str(), x) {
                    ("oughts", Value::Object(by_name)) => {
                        by_name.values().for_each(|entry| json_keys(entry, out));
                    }
                    _ => json_keys(x, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|x| json_keys(x, out)),
        _ => {}
    }
}

/// The keys of a YAML file, as for JSON.
fn yaml_keys(text: &str, out: &mut BTreeSet<String>) {
    let v: Value = serde_saphyr::from_str(text).unwrap();
    json_keys(&v, out);
}

/// The fields of every data shape oughta writes, from a project that went through every command
/// with JSON output: the lock, the state files, the store and the JSON output, plus the audit
/// logs of this project. One ought is locked, with a probe that fails after running a test
/// outside the boundary and drill cases that pass; another is MISSING, with a drill case that
/// fails.
fn data_shape_fields() -> BTreeSet<String> {
    let rig = "def cue(ctx: CueContext[str]) -> bool:\n    ctx.write_store(\"seen\")\n    return True\n\n\
def probe(ctx: ProbeContext[str]) -> Verdict:\n    print(\"looked\")\n    ctx.run_command([\"tests/x_test.sh\"])\n    return Verdict.Fail(\"no\")\n\n\
def case(param: int) -> Verdict:\n    return Verdict.Pass if param > 0 else Verdict.Fail(\"zero\")\n\n\
def main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (0, Verdict.Fail)])\n";
    let dir = setup("hourly", rig);
    let p = dir.path();
    common::write(p, "tests/x_test.sh", "");
    let mut fields = BTreeSet::new();
    for args in [
        &["run", "--format", "json"][..],
        &["run", "--format", "json", "-v"],
        &["drill", "--format", "json"],
        &["status", "--format", "json"],
        &["status", "--format", "json", "-v"],
        &["history", "--format", "json"],
        &["history", "--format", "json", "--stats"],
    ] {
        let (_, out, err) = output(p, args);
        let v: Value =
            serde_json::from_str(&out).unwrap_or_else(|_| panic!("{args:?}: {out}{err}"));
        json_keys(&v, &mut fields);
    }
    for file in ["last.json", "store.json"] {
        let v: Value =
            serde_json::from_str(&read(p, &format!(".oughta/rigs/x/state/{file}"))).unwrap();
        json_keys(&v, &mut fields);
    }
    for line in read(p, ".oughta/rigs/x/state/history.jsonl").lines() {
        json_keys(&serde_json::from_str(line).unwrap(), &mut fields);
    }
    yaml_keys(&read(p, ".oughta/oughta.lock"), &mut fields);
    let drifted = common::unlocked(
        "always",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(param: int) -> Verdict:\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (0, Verdict.Fail(\"zero\"))])\n",
    );
    let d = drifted.path();
    for args in [
        &["run", "--format", "json"][..],
        &["status", "--format", "json"],
        &["drill", "--format", "json", "--drift", "MISSING"],
    ] {
        let (_, out, err) = output(d, args);
        let v: Value =
            serde_json::from_str(&out).unwrap_or_else(|_| panic!("{args:?}: {out}{err}"));
        json_keys(&v, &mut fields);
    }
    for entry in std::fs::read_dir(root().join(".oughta/audits")).unwrap() {
        yaml_keys(
            &std::fs::read_to_string(entry.unwrap().path()).unwrap(),
            &mut fields,
        );
    }
    fields
}

#[test]
fn data_shapes_named_in_oughts() {
    let fields = data_shape_fields();
    assert!(
        fields.len() >= 40,
        "only {} fields: {fields:?}",
        fields.len()
    );
    for known in [
        "intent_hash",
        "verdict",
        "read_at",
        "probe_ms",
        "findings",
        "outside_tests",
        "needs",
        "rig_exists",
        "code",
        "mismatches",
        "expected_reason_contains",
    ] {
        assert!(fields.contains(known), "{known} is missing from {fields:?}");
    }
    let spec = spec_tokens();
    let missing: Vec<&String> = fields.iter().filter(|f| !spec.contains(*f)).collect();
    assert!(
        missing.is_empty(),
        "fields of oughta's data shapes that no ought names, so a change to them changes no ought: {missing:?}"
    );
}
