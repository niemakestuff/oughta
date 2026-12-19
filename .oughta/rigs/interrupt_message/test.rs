use crate::common;
use crate::helpers::run_behaviors::*;
use common::sleep_cmd;
use std::time::Duration;

#[test]
fn interrupt_message() {
    let dir = project(
        &spec(&[("x", "always")], ""),
        &[(
            "x",
            &rig(&format!(
                "    ctx.run_command({})\n    return Verdict.Pass",
                sleep_cmd(30)
            )),
        )],
    );
    let p = dir.path();
    locked(p, &[]);
    // Human output and --format json alike.
    for args in [&["run"][..], &["run", "--format", "json"]] {
        let mut command = std::process::Command::new(common::bin());
        command
            .args(args)
            .current_dir(p)
            .env_remove("OUGHTA_IS_RUNNING")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
            command.creation_flags(CREATE_NEW_PROCESS_GROUP);
            common::ensure_console();
        }
        #[cfg_attr(unix, allow(unused_mut))]
        let mut child = command.spawn().unwrap();
        std::thread::sleep(Duration::from_millis(1500));
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
            if unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } == 0 {
                let _ = child.kill();
                let _ = child.wait();
                panic!(
                    "could not send Ctrl-Break: {}",
                    std::io::Error::last_os_error()
                );
            }
        }
        #[cfg(unix)]
        std::process::Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(130), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "E0703: interrupted; nothing from this run was written\n"
        );
        assert!(
            out.stdout.is_empty(),
            "{args:?}: nothing on standard output"
        );
    }
}
