use crate::common;
use crate::helpers::rig::*;
use common::{setup, write};

/// A probe that fails with what `ctx.hash_files` gives for each list of paths, `|`-separated:
/// the digest, or the error's kind.
fn hashes_of(lists: &[&str]) -> String {
    let lists = lists.join(", ");
    format!(
        "    out = []\n    for paths in [{lists}]:\n        r = ctx.hash_files(paths)\n        out.append(r.value if r.is_ok else r.error.kind)\n    return Verdict.Fail(\" | \".join(out))"
    )
}

#[test]
fn hash_files_fingerprints_contents() {
    let lists = [
        "[\"data\"]",
        "[\"data/b\", \"data/a.txt\"]",
        "[\"data/a.txt\", \"data/b\"]",
        "[\"data\", \"data/a.txt\", \"./data/b/c.bin\"]",
        "[\"data/a.txt\"]",
        "[]",
        "[\"data\", \"data/missing\"]",
        "[\"data/ignored.log\"]",
    ];
    let dir = setup("always", &probe_rig("", &hashes_of(&lists)));
    let p = dir.path();
    write(p, "data/a.txt", "a\n");
    write(p, ".gitignore", "*.log\n");
    write(p, "data/ignored.log", "log\n");
    // Bytes that aren't text are hashed as they are.
    std::fs::create_dir_all(p.join("data/b")).unwrap();
    std::fs::write(p.join("data/b/c.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    let (kind, reason) = verdict(p, &[]);
    assert_eq!(kind, "FAIL", "{reason}");
    let found: Vec<&str> = reason.split(" | ").collect();
    assert_eq!(found.len(), lists.len(), "{reason}");
    let digest = |s: &str| {
        s.strip_prefix("sha256:")
            .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    for (n, found) in found[..6].iter().enumerate() {
        assert!(digest(found), "{}: {found}", lists[n]);
    }
    // The same files give the same digest, whatever the paths and their order.
    assert_eq!(found[0], found[1], "{reason}");
    assert_eq!(found[1], found[2], "{reason}");
    assert_eq!(found[0], found[3], "{reason}");
    assert_ne!(found[0], found[4], "{reason}");
    // No files, or only ignored ones, hash as nothing.
    assert_ne!(found[4], found[5], "{reason}");
    assert_eq!(found[5], found[7], "{reason}");
    assert_eq!(found[6], "NotFound", "{reason}");
    // Other bytes in the same file, a byte that isn't text included: another digest.
    std::fs::write(p.join("data/b/c.bin"), [0xff, 0xfe, 0x00, 0x81]).unwrap();
    let (_, changed) = verdict(p, &[]);
    assert_ne!(changed.split(" | ").next(), Some(found[0]), "{changed}");
    // A file it can't read: Err CouldNotStart.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = setup("always", &probe_rig("", &hashes_of(&["[\"data\"]"])));
        let p = dir.path();
        write(p, "data/secret.txt", "s\n");
        let secret = p.join("data/secret.txt");
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads it anyway: nothing to check then.
        if std::fs::read(&secret).is_err() {
            assert_eq!(verdict(p, &[]), ("FAIL".into(), "CouldNotStart".into()));
        }
    }
    // A path leaving the project root is a bug: ERROR, worded as for ctx.read_file.
    let outside = if cfg!(windows) { "C:/x" } else { "/etc" };
    for path in ["..", "data/../../x", outside] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!("    r = ctx.hash_files([\"data\", \"{path}\"])\n    return Verdict.Pass"),
            ),
        );
        let (kind, reason) = verdict(dir.path(), &[]);
        assert_eq!(kind, "ERROR", "{path}");
        assert!(
            reason.contains(&format!(
                "ctx.hash_files takes paths relative to the project root, without `..`: `{path}`"
            )),
            "{path}: {reason}"
        );
    }
}
