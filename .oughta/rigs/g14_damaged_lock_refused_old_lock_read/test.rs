use crate::common;
use crate::helpers::drift::*;
use common::{oughta, read, status_json, write};
use std::path::Path;

#[test]
fn g14_damaged_lock_refused_old_lock_read() {
    let dir = locked_project();
    let p = dir.path();
    let good = read(p, ".oughta/oughta.lock");
    for (text, code) in [
        (
            format!("<<<<<<< HEAD\n{good}=======\n{good}>>>>>>> other\n"),
            "E0501",
        ),
        ("version: 1\noughts: {}\nextra: true\n".to_string(), "E0502"),
        (good.replacen("sha256:", "sha256:zz", 1), "E0502"),
        ("version: 2\noughts: {}\n".to_string(), "E0503"),
    ] {
        write(p, ".oughta/oughta.lock", &text);
        let out = oughta(p).arg("status").output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with(code));
        let out = oughta(p).args(["init"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "init checks the lock too");
    }
    // Every released lock version stays readable; one older than the current version shows
    // every ought it holds MODIFIED, so an older fixture holds this project's hashes. (Version 1
    // is the only one so far; the rule itself is shown by
    // drift::tests::g14_older_lock_makes_every_ought_modified.)
    let version = |text: &str| -> u32 {
        text.lines().next().unwrap()["version: ".len()..]
            .trim()
            .parse()
            .unwrap()
    };
    let current = version(&good);
    for entry in std::fs::read_dir(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".oughta/shared/rust/fixtures/locks"),
    )
    .unwrap()
    {
        let fixture = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        write(p, ".oughta/oughta.lock", &fixture);
        oughta(p).arg("status").assert().success();
        assert!(version(&fixture) <= current);
        if version(&fixture) < current {
            let s = status_json(p);
            for name in ["one", "two"] {
                if fixture.contains(&format!("\n  {name}:\n")) {
                    assert_eq!(s[name]["drift"], "MODIFIED", "{name}");
                }
            }
        }
    }
}
