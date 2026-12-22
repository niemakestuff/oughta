use crate::common;
use crate::helpers::run_behaviors::*;
use common::oughta;
use serde_json::Value;

#[test]
fn minimal_environment_is_exactly_these() {
    let dump = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let probe = format!(
        "def probe(ctx: ProbeContext, OUGHTA_DECLARED: str) -> Verdict:\n    return Verdict.Fail(ctx.run_command({dump}).value.standard_output)\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    );
    let dir = project(&spec(&[("x", "always")], ""), &[("x", &probe)]);
    let p = dir.path();
    locked(p, &[]);
    let elsewhere = tempfile::tempdir().unwrap();
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_DECLARED", "d")
        .env("OUGHTA_UNDECLARED", "u")
        .env("LC_OUGHTA", "lc")
        .env("LANG", "C")
        .env("HOME", elsewhere.path())
        .env("TMPDIR", elsewhere.path())
        .env("OUGHTA_IS_RUNNING", elsewhere.path())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let dumped = row(&v, "x")["reason"].as_str().unwrap().to_string();
    let vars: Vec<(String, String)> = dumped
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_ascii_uppercase(), v.to_string()))
        .collect();
    let mut allowed = vec![
        "PATH",
        "HOME",
        "LANG",
        "TMPDIR",
        "OUGHTA_DECLARED",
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
    for (k, _) in &vars {
        assert!(
            allowed.contains(&k.as_str()) || k.starts_with("LC_"),
            "{k} passed: {dumped}"
        );
    }
    let get = |name: &str| {
        vars.iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_else(|| panic!("{name} missing: {dumped}"))
    };
    assert_eq!(get("OUGHTA_DECLARED"), "d");
    assert_eq!(get("LC_OUGHTA"), "lc");
    assert_eq!(get("LANG"), "C");
    let elsewhere_str = elsewhere.path().to_string_lossy().to_string();
    assert_eq!(get("HOME"), elsewhere_str);
    assert_eq!(get("TMPDIR"), elsewhere_str);
    get("PATH");
    let running = get("OUGHTA_IS_RUNNING");
    let root = canonical(p).to_string_lossy().to_string();
    assert!(
        running == root || (cfg!(windows) && running.eq_ignore_ascii_case(&root)),
        "{running} is the project root {root}"
    );
    if cfg!(windows) {
        for name in [
            "SYSTEMROOT",
            "PATHEXT",
            "TEMP",
            "TMP",
            "USERPROFILE",
            "COMSPEC",
            "PROGRAMDATA",
            "LOCALAPPDATA",
            "APPDATA",
        ] {
            get(name);
        }
    }

    // A value that isn't valid Unicode is passed as it is: with such an entry at the end of
    // PATH, the command is still found through PATH and sees that entry.
    let mut path = std::env::var_os("PATH").unwrap();
    path.push(if cfg!(windows) { ";" } else { ":" });
    path.push(not_unicode("oughta-not-unicode"));
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_DECLARED", "d")
        .env("PATH", &path)
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let reason = row(&v, "x")["reason"].as_str().unwrap().to_string();
    assert!(reason.contains("oughta-not-unicode"), "{reason}");
}
