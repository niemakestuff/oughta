use super::unit_helpers::*;
use super::*;

#[test]
fn relative_path_entries_from_working_directory() {
    // A relative PATH entry is a directory under the command's working directory, wherever
    // oughta itself was started.
    let root = tempfile::tempdir().unwrap();
    script(root.path(), "tools/rel_tool", "from root");
    let rel = Path::new("tools");
    let out = run_in(root.path(), &["rel_tool"], Some(rel), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "from root");
    let found = resolve("rel_tool", &[("PATH", "tools")], root.path());
    assert!(found.is_some_and(|p| p.starts_with(root.path())));
}
