use crate::common;
use crate::helpers::run::*;
use common::oughta;
use serde_json::Value;

#[test]
fn g06_minimal_environment() {
    let env = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let body = format!(
        "    out = ctx.run_command({env}).value.standard_output\n    return Verdict.Fail(\"%s %s %s\" % (\"OUGHTA_FOO=bar\" in out, \"OUGHTA_SECRET\" in out, \"OUGHTA_IS_RUNNING=\" in out))"
    );
    let dir = setup("always", &probe_rig(", OUGHTA_FOO: str", &body, 10000));
    let out = oughta(dir.path())
        .args(["run", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .env("OUGHTA_SECRET", "s")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["reason"], "True False True");
    // Nothing else reaches the command: every name it sees is declared or in the fixed minimal
    // environment.
    let body = format!("    return Verdict.Fail(ctx.run_command({env}).value.standard_output)");
    let dumped = setup("always", &probe_rig(", OUGHTA_FOO: str", &body, 10000));
    let out = oughta(dumped.path())
        .args(["run", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .env("GITHUB_TOKEN", "s")
        .env("USER", "s")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let dump = v["oughts"][0]["reason"].as_str().unwrap();
    let mut allowed = vec![
        "PATH",
        "HOME",
        "LANG",
        "TMPDIR",
        "OUGHTA_FOO",
        "OUGHTA_IS_RUNNING",
    ];
    if cfg!(windows) {
        // PROMPT is cmd's own, not passed by oughta.
        allowed.extend([
            "SYSTEMROOT",
            "PATHEXT",
            "TEMP",
            "TMP",
            "USERPROFILE",
            "COMSPEC",
            "PROGRAMDATA",
            "LOCALAPPDATA",
            "APPDATA",
            "PROMPT",
        ]);
    }
    let names: Vec<String> = dump
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, _)| k.to_ascii_uppercase())
        .collect();
    assert!(names.iter().any(|k| k == "OUGHTA_FOO"), "{dump}");
    for k in &names {
        assert!(
            allowed.contains(&k.as_str()) || k.starts_with("LC_"),
            "{k} passed: {dump}"
        );
    }
    // A required variable that isn't set is ERROR naming it; a default is used otherwise.
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "ERROR");
    assert!(r.contains("OUGHTA_FOO"), "{r}");
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_FOO: str = \"dflt\"",
            "    return Verdict.Fail(OUGHTA_FOO)",
            3000,
        ),
    );
    assert_eq!(verdict_of(dir.path()).2, "dflt");
}
