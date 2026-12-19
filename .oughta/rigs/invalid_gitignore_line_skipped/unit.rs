use super::*;

#[test]
fn invalid_gitignore_line_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let rig = root.join(".oughta/rigs/a");
    std::fs::create_dir_all(&rig).unwrap();
    std::fs::write(rig.join(".gitignore"), "a[\n{a\nnotes.txt\n").unwrap();
    std::fs::write(rig.join("rig.star"), "X = 1\n").unwrap();
    std::fs::write(rig.join("notes.txt"), "scratch\n").unwrap();
    let ignores = Ignores::new(root);
    assert!(ignores.is_ignored(&rig.join("notes.txt"), false));
    assert!(!ignores.is_ignored(&rig.join("rig.star"), false));
    let files = list_files(&rig, &root.join(".oughta"), &ignores).unwrap();
    let rels: Vec<&str> = files.iter().map(|f| f.rel.as_str()).collect();
    assert_eq!(rels, ["rigs/a/.gitignore", "rigs/a/rig.star"]);
}
