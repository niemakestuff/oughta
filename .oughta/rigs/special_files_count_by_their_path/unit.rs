#[cfg(unix)]
use super::*;

/// Rig `a`'s hash, the boundary hash and how many files rig `a` has, hashed on another thread:
/// reading a pipe waits for a writer, so this gives up waiting.
#[cfg(unix)]
fn hashes(root: &std::path::Path) -> (String, String, usize) {
    let (tx, rx) = std::sync::mpsc::channel();
    let base = root.to_path_buf();
    std::thread::spawn(move || {
        let ignores = Ignores::new(&base);
        let whole = boundary(&base, &ignores);
        let mut rig = FileHasher::default();
        let files = list_files(&base.join(".oughta/rigs/a"), &base, &ignores).unwrap();
        for f in &files {
            rig.add(f).unwrap();
        }
        tx.send((rig.finish(), whole, files.len())).unwrap();
    });
    rx.recv_timeout(std::time::Duration::from_secs(20))
        .expect("hashing waited on a named pipe")
}

// Named pipes are a Unix thing.
#[cfg(unix)]
#[test]
fn special_files_count_by_their_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for rel in [
        ".oughta/rigs/a",
        ".oughta/shared",
        ".oughta/audits",
        "oughts",
    ] {
        std::fs::create_dir_all(root.join(rel)).unwrap();
    }
    std::fs::write(root.join(".oughta/rigs/a/rig.star"), "X = 1\n").unwrap();
    for rel in [
        ".oughta/rigs/a/pipe",
        ".oughta/shared/pipe",
        ".oughta/audits/pipe",
    ] {
        let made = std::process::Command::new("mkfifo")
            .arg(root.join(rel))
            .status()
            .unwrap();
        assert!(made.success(), "mkfifo {rel}");
    }
    let (rig, whole, files) = hashes(root);
    assert_eq!(files, 2, "the rig's pipe is one of its files");
    // Each pipe counts by its path: renaming it changes the hash it's part of.
    let rename = |from: &str, to: &str| std::fs::rename(root.join(from), root.join(to)).unwrap();
    rename(".oughta/rigs/a/pipe", ".oughta/rigs/a/pipe2");
    let (rig2, whole2, _) = hashes(root);
    assert_ne!(rig2, rig, "renaming the rig's pipe changes its rig hash");
    assert_ne!(whole2, whole);
    for (from, to) in [
        (".oughta/shared/pipe", ".oughta/shared/pipe2"),
        (".oughta/audits/pipe", ".oughta/audits/pipe2"),
    ] {
        let (_, before, _) = hashes(root);
        rename(from, to);
        let (_, after, _) = hashes(root);
        assert_ne!(after, before, "renaming {from}");
    }
}
