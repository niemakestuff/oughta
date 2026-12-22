use super::*;

#[test]
fn boundary_covers_ignored_spec_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("oughts")).unwrap();
    std::fs::write(
        root.join(".gitignore"),
        "local.yaml
notes/
",
    )
    .unwrap();
    std::fs::write(
        root.join("oughts/a.yaml"),
        "intent: x
checked: always
",
    )
    .unwrap();
    let hash = || boundary(root, &Ignores::new(root));
    // The spec reads every .yaml file under oughts/, so a reading can't change one unseen.
    for rel in ["oughts/local.yaml", "oughts/notes/b.yaml"] {
        let before = hash();
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            path,
            "intent: y
checked: always
",
        )
        .unwrap();
        assert_ne!(hash(), before, "{rel}");
    }
}
