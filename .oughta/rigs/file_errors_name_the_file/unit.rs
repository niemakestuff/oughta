use super::*;

#[test]
fn file_error_paths_from_the_project_root() {
    let root = std::env::temp_dir().join("project");
    let shown = |path: &Path| shown_from(path, Some(&root));
    // Inside the project: from its root, with / on every system.
    let lock = root.join(".oughta").join("oughta.lock");
    assert_eq!(shown(&lock), ".oughta/oughta.lock");
    assert_eq!(shown(&root.join("oughts").join("a.yaml")), "oughts/a.yaml");
    assert_eq!(shown(&root), ".");
    // Outside it, or before a project is known: the path as given, absolute for a file.
    let outside = std::env::temp_dir().join("elsewhere").join("a.yaml");
    assert_eq!(shown(&outside), outside.display().to_string());
    let sibling = std::env::temp_dir().join("project2").join("a.yaml");
    assert_eq!(shown(&sibling), sibling.display().to_string());
    assert_eq!(shown_from(&lock, None), lock.display().to_string());
    assert_eq!(shown(Path::new("<stdout>")), "<stdout>");
}
