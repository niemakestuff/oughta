#[cfg(unix)]
use super::*;

// Only on Unix: Job Objects are handles, never reused; process group IDs are.
#[cfg(unix)]
#[test]
fn finished_command_groups_forgotten() {
    let dir = tempfile::tempdir().unwrap();
    let env = minimal_environment();
    let tracker = ProcessTracker::default();
    let go = |args: &[&str]| {
        let arguments: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let spec = CommandSpec {
            arguments: &arguments,
            root: dir.path(),
            cwd: dir.path(),
            env: &env,
            timeout: Duration::from_secs(10),
            project_root: dir.path(),
            standard_input: None,
        };
        run(&spec, &tracker).unwrap();
        tracker.groups.lock().unwrap().clone()
    };
    // Nothing left in its group: forgotten.
    assert_eq!(go(&["true"]), Vec::<i32>::new());
    // Stopped at its timeout, nothing is left in its group either: forgotten.
    let arguments: Vec<String> = ["sleep", "30"].map(String::from).to_vec();
    let spec = CommandSpec {
        arguments: &arguments,
        root: dir.path(),
        cwd: dir.path(),
        env: &env,
        timeout: Duration::from_millis(300),
        project_root: dir.path(),
        standard_input: None,
    };
    let err = run(&spec, &tracker).unwrap_err();
    assert_eq!(err.kind, CommandErrorKind::TimedOut, "{err:?}");
    assert_eq!(*tracker.groups.lock().unwrap(), Vec::<i32>::new());
    // A background process left in its group: kept, to be killed at the end of the run.
    let kept = go(&["sh", "-c", "sleep 300 > /dev/null 2>&1 &"]);
    assert_eq!(kept.len(), 1);
    for g in kept {
        kill_group(g);
    }
}
