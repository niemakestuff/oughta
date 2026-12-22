use super::*;

#[test]
fn boundary_skips_ignored_and_outside_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("oughts/a.yaml", "intent: x\nchecked: always\n");
    write(".oughta/.gitignore", "rigs/*/state/\nrun.guard\n");
    write(".oughta/oughta.lock", "format_version: 2\noughts: {}\n");
    write(".oughta/rigs/a/rig.star", "X = 1\n");
    write(".oughta/rigs/a/.gitignore", "scratch/\n");
    write(".oughta/shared/s.star", "S = 1\n");
    write(".oughta/audits/20261217T084700Z-k3f9.yaml", "x: 1\n");
    let hash = || boundary(root, &Ignores::new(root));
    let before = hash();
    // A reading may write these without changing the boundary.
    for rel in [
        ".oughta/rigs/a/state/last.json",
        ".oughta/rigs/a/scratch/out.txt",
        ".oughta/run.guard",
        ".oughta/oughta.lock.tmp",
        "src/main.rs",
        "target/debug/x",
    ] {
        write(rel, "written by a reading\n");
        assert_eq!(hash(), before, "{rel}");
    }
    // Everything else in the boundary changes it.
    for rel in [
        "oughts/a.yaml",
        "oughts/new.yaml",
        ".oughta/oughta.lock",
        ".oughta/rigs/a/rig.star",
        ".oughta/rigs/a/notes.txt",
        ".oughta/shared/s.star",
        ".oughta/audits/20261217T084700Z-k3f9.yaml",
    ] {
        let current = hash();
        write(rel, "changed by a reading\n");
        assert_ne!(hash(), current, "{rel}");
    }
}

#[test]
fn boundary_hashes_every_file_in_path_order() {
    // Enough files that they're read in several batches, each on several threads.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut expected: Vec<(String, Vec<u8>)> = Vec::new();
    let mut put = |rel: String, bytes: Vec<u8>, hashed: bool| {
        let path = root.join(&rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        if hashed {
            expected.push((rel, bytes));
        }
    };
    put(
        ".oughta/.gitignore".into(),
        b"rigs/*/state/\n".to_vec(),
        false,
    );
    put(
        ".oughta/oughta.lock".into(),
        b"format_version: 2\r\n".to_vec(),
        true,
    );
    for i in 0..1500 {
        let text = format!("X = {i}\r\nY = \"{}\"\n", "\r".repeat(i % 3));
        put(
            format!(".oughta/rigs/r{i}/rig.star"),
            text.into_bytes(),
            true,
        );
        put(
            format!(".oughta/rigs/r{i}/state/last.json"),
            b"{}".to_vec(),
            false,
        );
    }
    put(
        ".oughta/shared/a/b.star".into(),
        b"B = 1\r\r\n".to_vec(),
        true,
    );
    put(".oughta/audits/x.yaml".into(), b"x: 1\n".to_vec(), true);
    put("oughts/a.yaml".into(), b"intent: x\r\n".to_vec(), true);
    put("oughts/sub/b.yaml".into(), Vec::new(), true);
    expected.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut sha = Sha256::new();
    for (rel, bytes) in &expected {
        let content = String::from_utf8(bytes.clone())
            .unwrap()
            .replace("\r\n", "\n");
        sha.update(format!("{rel}\n{}\n{content}", content.len()));
    }
    assert_eq!(boundary(root, &Ignores::new(root)), hex(sha.finalize()));
}
