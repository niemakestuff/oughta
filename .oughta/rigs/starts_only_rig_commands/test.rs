use crate::helpers::architecture::*;

#[test]
fn starts_only_rig_commands() {
    // No crate that starts programs, opens files or pages, or finds programs on the PATH.
    let found = locked_among(&[
        "opener",
        "open",
        "webbrowser",
        "which",
        "duct",
        "subprocess",
        "xshell",
        "cmd_lib",
        "edit",
        "pager",
        "minus",
    ]);
    assert!(found.is_empty(), "process-starting crates: {found:?}");
    // src/command.rs, where ctx.run_command runs a rig's commands, is the only file that starts a
    // process.
    let files: Vec<String> = sources_containing(&[
        "Command::new",
        "process::Command",
        "CommandExt",
        "CreateProcess",
        "ShellExecute",
        "posix_spawn",
        "execv",
        "unistd::fork",
        "unistd::exec",
    ])
    .into_iter()
    .filter(|f| !f.replace('\\', "/").ends_with("src/command.rs"))
    .collect();
    assert!(files.is_empty(), "processes started in {files:?}");
}
