use crate::common;
use crate::helpers::init::*;

#[test]
fn init_asks_only_when_stdin_and_stdout_are_terminals() {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    // Inside another project, init asks on a terminal ("create a separate project here? [y/N]")
    // and refuses with E0801 otherwise. With only one of the two streams a terminal, it must
    // not ask: asking would wait for an answer on the terminal, or take the empty answer from
    // the pipe and create nothing.
    let dir = common::project();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    for stdin_is_terminal in [true, false] {
        let (terminal_in, terminal_out, _keep) = terminal();
        let mut command = std::process::Command::new(common::bin());
        command
            .arg("init")
            .current_dir(&sub)
            .env_remove("OUGHTA_IS_RUNNING")
            .stderr(Stdio::piped());
        if stdin_is_terminal {
            command.stdin(terminal_in).stdout(Stdio::piped());
        } else {
            command.stdin(Stdio::piped()).stdout(terminal_out);
        }
        let mut child = command.spawn().unwrap();
        drop(child.stdin.take());
        let Some(status) = child
            .wait_timeout(std::time::Duration::from_secs(20))
            .unwrap()
        else {
            let _ = child.kill();
            let _ = child.wait();
            panic!("stdin is a terminal: {stdin_is_terminal}; init waited for an answer");
        };
        let mut err = String::new();
        std::io::Read::read_to_string(&mut child.stderr.take().unwrap(), &mut err).unwrap();
        assert_eq!(
            status.code(),
            Some(2),
            "stdin is a terminal: {stdin_is_terminal}; {err}"
        );
        assert!(err.contains("E0801"), "{err}");
        assert!(!sub.join(".oughta").exists());
    }
}
