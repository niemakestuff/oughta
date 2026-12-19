use crate::common;
use crate::helpers::run::*;
use common::read;
use std::time::Duration;

#[test]
fn g07_no_processes_outlive_the_run() {
    let start = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"$p = Start-Process -PassThru -WindowStyle Hidden powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 300'; Set-Content -Path pid.txt -Value $p.Id\"]"
    } else {
        "[\"sh\", \"-c\", \"sleep 300 > /dev/null 2>&1 & echo $! > pid.txt\"]"
    };
    let body = format!("    ctx.run_command({start})\n    return Verdict.Pass");
    // Two PowerShell starts can take over 30 s on a busy CI runner.
    let dir = setup("always", &probe_rig("", &body, 120000));
    let (code, _, r) = verdict_of(dir.path());
    assert_eq!(code, 0, "{r}");
    let pid = read(dir.path(), "pid.txt").trim().to_string();
    assert!(!pid.is_empty());
    std::thread::sleep(Duration::from_millis(300));
    let alive = if cfg!(windows) {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).contains(&pid)
    } else {
        // A zombie is dead too: under `oughta run` on Linux, the killed process waits as a
        // child of the outer oughta (its subreaper) until that run ends.
        let out = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&out.stdout);
        !state.trim().is_empty() && !state.trim().starts_with('Z')
    };
    assert!(!alive, "process {pid} outlived the run");
}

// Only Linux promises this: there oughta is a child subreaper. On macOS a process that leaves its
// group can outlive the run (a known gap); on Windows the Job Object holds it.
#[cfg(target_os = "linux")]
#[test]
fn g07_escaped_descendants_killed_on_linux() {
    // setsid puts sleep in a new session and process group, out of reach of a group kill.
    let body = "    ctx.run_command([\"sh\", \"-c\", \"setsid sleep 300 > /dev/null 2>&1 & echo $! > pid.txt\"])
    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 30000));
    let (code, _, r) = verdict_of(dir.path());
    assert_eq!(code, 0, "{r}");
    let pid = read(dir.path(), "pid.txt").trim().to_string();
    assert!(pid.parse::<u32>().is_ok(), "{pid}");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        !running(&pid),
        "process {pid} left its group and outlived the run"
    );
}
