// Only Linux promises this: there oughta is a child subreaper that adopts orphans.
#[cfg(target_os = "linux")]
use crate::common;
#[cfg(target_os = "linux")]
use crate::helpers::run::running;
#[cfg(target_os = "linux")]
use crate::helpers::run_behaviors::*;

#[cfg(target_os = "linux")]
#[test]
fn interrupt_reaps_only_adopted_orphans_on_linux() {
    use std::time::Duration;
    // While a rig waits for its command, a subshell of that command has left an orphan in a
    // session of its own, which oughta adopts: Ctrl-C then finds both among its children.
    let start = "[\"sh\", \"-c\", \"(setsid sleep 300 > /dev/null 2>&1 & echo $! > pid.txt); exec sleep 30\"]";
    let dir = project(
        &spec(&[("x", "always")], ""),
        &[(
            "x",
            &rig(&format!(
                "    ctx.run_command({start})\n    return Verdict.Pass"
            )),
        )],
    );
    let p = dir.path();
    locked(p, &[]);
    // Whether the kill or the rig's own wait reaps the command first is a race: try it a few
    // times.
    for round in 0..5 {
        let _ = std::fs::remove_file(p.join("pid.txt"));
        let child = std::process::Command::new(common::bin())
            .arg("run")
            .current_dir(p)
            .env_remove("OUGHTA_IS_RUNNING")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut pid = String::new();
        for _ in 0..200 {
            pid = std::fs::read_to_string(p.join("pid.txt")).unwrap_or_default();
            if pid.ends_with('\n') {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let pid = pid.trim().to_string();
        assert!(
            pid.parse::<u32>().is_ok(),
            "round {round}: no orphan: {pid:?}"
        );
        // Adopted once its subshell has exited.
        std::thread::sleep(Duration::from_millis(300));
        std::process::Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(130), "round {round}: {stderr}");
        assert_eq!(
            stderr, "E0703: interrupted; nothing from this run was written\n",
            "round {round}"
        );
        assert!(
            !running(&pid),
            "round {round}: the orphan {pid} outlived the run"
        );
    }
}
