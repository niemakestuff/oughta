use super::*;

#[test]
fn boundary_follows_spec_links() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir_all(root.join("oughts")).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("b.yaml"), "intent: x\nchecked: always\n").unwrap();
    // A junction on Windows, a symlink elsewhere: neither needs extra rights.
    let link = root.join("oughts").join("linked");
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&elsewhere)
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&elsewhere, &link).is_ok();
    if !made {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    let hash = || boundary(&root, &Ignores::new(&root));
    // The spec reads b.yaml through the link, so a reading can't change it unseen.
    let before = hash();
    std::fs::write(elsewhere.join("b.yaml"), "intent: y\nchecked: always\n").unwrap();
    assert_ne!(hash(), before);
    let before = hash();
    std::fs::write(elsewhere.join("c.yaml"), "intent: z\nchecked: always\n").unwrap();
    assert_ne!(hash(), before);
}
