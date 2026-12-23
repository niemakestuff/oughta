use crate::common;
use crate::helpers::drift::*;
use common::{oughta, read, status_json, write};
use std::path::Path;

#[test]
fn g14_damaged_or_older_lock_refused() {
    let dir = locked_project();
    let p = dir.path();
    let good = read(p, ".oughta/oughta.lock");
    // Each says what to do: the first line starts with the code and ends with the fix.
    let lock_again = "then run `oughta lock`";
    for (text, code, fix) in [
        (
            format!(
                "<<<<<<< HEAD
{good}=======
{good}>>>>>>> other
"
            ),
            "E0501",
            lock_again,
        ),
        (
            "format_version: 2
oughts: {}
extra: true
"
            .to_string(),
            "E0502",
            lock_again,
        ),
        (
            good.replacen("sha256:", "sha256:zz", 1),
            "E0502",
            lock_again,
        ),
        (
            "format_version: 3
oughts: {}
"
            .to_string(),
            "E0503",
            "Install a newer oughta",
        ),
    ] {
        write(p, ".oughta/oughta.lock", &text);
        let out = oughta(p).arg("status").output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&out.stderr);
        let first = stderr.lines().next().unwrap_or("");
        assert!(
            first.starts_with(code) && first.ends_with(fix),
            "{code}: {stderr}"
        );
        let out = oughta(p).args(["init"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "init checks the lock too");
    }
    // A sample lock from every released version: one older than the current version is never
    // read. Every command that reads it says to run `oughta lock`, which locks every ought anew.
    let version = |text: &str| -> u32 {
        let first = text.lines().next().unwrap();
        first
            .strip_prefix("format_version: ")
            .or_else(|| first.strip_prefix("version: "))
            .unwrap()
            .trim()
            .parse()
            .unwrap()
    };
    let current = version(&good);
    let mut older = 0;
    for entry in std::fs::read_dir(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".oughta/shared/rust/samples/locks"),
    )
    .unwrap()
    {
        let sample = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let found = version(&sample);
        assert!(found <= current);
        write(p, ".oughta/oughta.lock", &sample);
        if found == current {
            oughta(p).arg("status").assert().success();
            continue;
        }
        older += 1;
        for args in [
            &["status"][..],
            &["status", "--format", "json"],
            &["run"],
            &["drill"],
            &["history"],
        ] {
            let out = oughta(p).args(args).output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{args:?}");
            assert_eq!(
                String::from_utf8_lossy(&out.stderr).lines().next().unwrap(),
                format!(
                    "E0504: .oughta/oughta.lock has format version {found}, from an older oughta, and this oughta reads only format version {current}. Run `oughta lock` to lock every ought anew (`oughta help upgrade`)"
                ),
                "{args:?}"
            );
        }
        assert_eq!(read(p, ".oughta/oughta.lock"), sample, "nothing rewrote it");
        // `init` doesn't read the lock's entries, so it isn't stopped.
        oughta(p).arg("init").assert().success();
        let out = oughta(p).arg("lock").output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{stdout}");
        assert!(
            stdout.starts_with(&format!(
                "! the lock had format version {found}, from an older oughta: its entries were ignored, and every ought is locked anew\n"
            )),
            "{stdout}"
        );
        assert_eq!(read(p, ".oughta/oughta.lock"), good);
        let s = status_json(p);
        for name in ["one", "two"] {
            assert_eq!(s[name]["drift"], "OK", "{name}");
        }
    }
    assert!(older > 0, "no sample lock from an older version");
}
