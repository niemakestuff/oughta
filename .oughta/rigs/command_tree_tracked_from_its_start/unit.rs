use super::unit_helpers::*;
use super::*;

#[test]
fn command_tree_tracked_from_its_start() {
    let dir = tempfile::tempdir().unwrap();
    // On Unix the command leads its own process group from its first instruction: the group
    // is set before it runs, not after.
    if cfg!(unix) {
        let out = run_in(
            dir.path(),
            &["sh", "-c", "ps -o pgid= -p $$; echo $$"],
            None,
            10000,
        )
        .unwrap();
        let ids: Vec<&str> = out.standard_output.split_whitespace().collect();
        assert_eq!(ids.len(), 2, "{out:?}");
        assert_eq!(
            ids[0], ids[1],
            "the command isn't its group's leader: {out:?}"
        );
    }
    // A process the command starts at once, before anything else, is killed with it.
    let args: &[&str] = if cfg!(windows) {
        &[
            "powershell",
            "-NoProfile",
            "-Command",
            "(Start-Process -PassThru -WindowStyle Hidden powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 300').Id",
        ]
    } else {
        &["sh", "-c", "sleep 300 > /dev/null 2>&1 & echo $!"]
    };
    // Two PowerShell starts can take over 30 s on a busy CI runner.
    let out = run_in(dir.path(), args, None, 120000).unwrap();
    let pid = out.standard_output.trim().to_string();
    assert!(pid.parse::<u32>().is_ok(), "{out:?}");
    std::thread::sleep(Duration::from_millis(300));
    let alive = if cfg!(windows) {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).contains(&pid)
    } else {
        // A zombie is dead too: under `oughta run` on Linux, the killed process waits as a
        // child of the outer oughta (its subreaper) until that run ends.
        let out = Command::new("ps")
            .args(["-o", "stat=", "-p", &pid])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&out.stdout);
        !state.trim().is_empty() && !state.trim().starts_with('Z')
    };
    assert!(!alive, "process {pid} outlived its command");
}
