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

    // A command run in a subfolder (working_directory) looks the entry up there, not in the
    // project root.
    script(root.path(), "sub/tools/rel_tool", "from sub");
    let sub = root.path().join("sub");
    let mut env = minimal_environment();
    env.retain(|(k, _)| !k.eq_ignore_ascii_case("PATH"));
    env.push(("PATH".into(), "tools".into()));
    let arguments = ["rel_tool".to_string()];
    let tracker = ProcessTracker::default();
    let out = run(
        &CommandSpec {
            arguments: &arguments,
            root: root.path(),
            cwd: &sub,
            env: &env,
            timeout: Duration::from_secs(10),
            project_root: root.path(),
            standard_input: None,
        },
        &tracker,
    )
    .unwrap();
    assert_eq!(out.standard_output.trim(), "from sub");
}
