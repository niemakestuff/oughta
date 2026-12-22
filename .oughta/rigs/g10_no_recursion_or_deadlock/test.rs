use crate::common;
use crate::helpers::run::*;
#[cfg(not(target_os = "macos"))]
use common::lock;
use common::{oughta, write};
use predicates::str::contains;
#[cfg(not(target_os = "macos"))]
use serde_json::Value;

#[test]
fn g10_run_refuses_inside_a_rig_of_the_same_project() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    for cmd in ["run", "drill", "lock"] {
        let out = oughta(dir.path())
            .arg(cmd)
            .env("OUGHTA_IS_RUNNING", dir.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0103"));
    }
    // A load loop is BROKEN.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "load(\"lib/a.star\", \"A\")\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/b.star\", \"B\")\nA = 1\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/b.star",
        "load(\"lib/a.star\", \"A\")\nB = 1\n",
    );
    assert_eq!(common::drift_of(p, "x"), "BROKEN");
}

/// G10 holds in a project whose path isn't valid Unicode, as a Linux folder named in Latin-1
/// is: rigs are told the project's path as it is, not a lossy copy that names no folder. macOS
/// file systems take only Unicode names, so there's no such project there.
#[cfg(not(target_os = "macos"))]
#[test]
fn g10_refused_in_a_project_whose_path_isnt_unicode() {
    #[cfg(windows)]
    let name: std::ffi::OsString =
        std::os::windows::ffi::OsStringExt::from_wide(&[u16::from(b'p'), 0xD800]);
    #[cfg(unix)]
    let name: std::ffi::OsString =
        <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"p\xff").to_os_string();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(name);
    if std::fs::create_dir(&p).is_err() {
        eprintln!("this file system only takes Unicode names; skipped");
        return;
    }
    oughta(&p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    write(
        &p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    // The nested drill must be refused (E0103), whatever its exit code.
    write(
        &p,
        ".oughta/rigs/x/rig.star",
        &probe_rig(
            ", OUGHTA_BIN: str",
            "    r = ctx.run_command([OUGHTA_BIN, \"drill\"])\n    if not r.is_ok:\n        return Verdict.Unknown(r.error.message)\n    if \"E0103\" in r.value.standard_error:\n        return Verdict.Pass\n    return Verdict.Fail(r.value.standard_output + r.value.standard_error)",
            30000,
        ),
    );
    let (code, text) = lock(&p, &["x"]);
    assert_eq!(code, 0, "{text}");
    let out = oughta(&p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_BIN", common::bin())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "PASS", "{v}");
}

#[test]
fn g10_init_refuses_inside_a_rig_of_the_same_project() {
    let dir = common::project();
    oughta(dir.path())
        .env("OUGHTA_IS_RUNNING", dir.path())
        .arg("init")
        .assert()
        .code(2)
        .stderr(contains("E0103"));
}
