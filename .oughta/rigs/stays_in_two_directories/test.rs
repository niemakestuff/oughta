use crate::common;
use crate::helpers::architecture::*;
use common::{PASSING_RIG, oughta, write};
use std::path::Path;

#[test]
fn everything_oughta_creates_stays_in_two_directories() {
    // The project sits in an otherwise empty folder, and the home, temporary and application
    // data folders point at another empty one.
    let parent = tempfile::tempdir().unwrap();
    let p = &parent.path().join("project");
    std::fs::create_dir(p).unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let oughta = |p: &Path| {
        let mut cmd = oughta(p);
        for var in [
            "HOME",
            "USERPROFILE",
            "TMPDIR",
            "TEMP",
            "TMP",
            "APPDATA",
            "LOCALAPPDATA",
            "XDG_CONFIG_HOME",
            "XDG_CACHE_HOME",
            "XDG_DATA_HOME",
            "XDG_STATE_HOME",
        ] {
            cmd.env(var, elsewhere.path());
        }
        cmd
    };
    oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "github"])
        .assert()
        .success();
    write(
        p,
        "oughts/area.yaml",
        "intent: Things hold.\n\nholds:\n  intent: It holds.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/holds/rig.star", PASSING_RIG);
    for args in [
        &["lock"][..],
        &["run"],
        &["run", "--skip-cue", "--format", "json"],
        &["drill"],
        &["status", "-v"],
        &["history", "--stats"],
        &["help", "agents"],
        &["init"],
    ] {
        oughta(p).args(args).assert().success();
    }
    let outside: Vec<String> = all_files(p)
        .into_iter()
        .filter(|f| !f.starts_with("oughts/") && !f.starts_with(".oughta/"))
        .collect();
    assert_eq!(
        outside,
        [
            ".github/",
            ".github/workflows/",
            ".github/workflows/oughta-rerun.yml",
            ".github/workflows/oughta.yml",
            "AGENTS.md"
        ],
        "oughta wrote outside oughts/ and .oughta/"
    );
    assert!(p.join(".oughta/.gitignore").is_file());
    assert_eq!(
        all_files(parent.path()).len(),
        all_files(p).len() + 1,
        "oughta wrote next to the project"
    );
    assert_eq!(all_files(elsewhere.path()), Vec::<String>::new());
}
