use crate::common;
use common::{assert_has, file};

/// The binary's stand-in: on SIGINT, SIGTERM or SIGHUP it writes the signal's name to
/// `signal`, takes half a second to stop, writes `done` and exits 7, so the launcher can only
/// exit 7 by waiting for it. It writes `ready` once it handles them.
#[cfg(unix)]
const STOPS_SLOWLY: &str = r#"
const fs = require("fs");
const path = require("path");
const dir = process.argv[1];
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.on(signal, () => {
    fs.writeFileSync(path.join(dir, "signal"), signal);
    setTimeout(() => {
      fs.writeFileSync(path.join(dir, "done"), "");
      process.exit(7);
    }, 500);
  });
}
fs.writeFileSync(path.join(dir, "ready"), "");
setInterval(() => {}, 1000);
"#;

#[test]
fn npm_launcher_passes_on_signals() {
    // With spawnSync, a SIGTERM sent to node alone killed the launcher and left oughta running
    // on, writing readings from a run its caller had stopped.
    let launcher = file("npm/bin/oughta.js");
    assert_has(
        "npm/bin/oughta.js",
        &launcher,
        &[
            "const child = spawn(exe, process.argv.slice(2), { stdio: \"inherit\" });",
            // On Windows, Ctrl-Break is SIGBREAK: unhandled, it ended the launcher at once while
            // oughta, which handles it, was still stopping.
            "for (const signal of [\"SIGINT\", \"SIGTERM\", \"SIGHUP\", \"SIGBREAK\"]) {\n  process.on(signal, () => {\n    if (process.platform !== \"win32\") child.kill(signal);\n  });\n}",
        ],
    );
    assert!(
        !launcher.contains("spawnSync"),
        "the launcher blocks on spawnSync"
    );
    #[cfg(unix)]
    passes_on_signals();
}

/// Sends each signal to the launcher alone, as a caller stopping it does, and checks that it
/// reached the binary and that the launcher exited after it, with its code.
#[cfg(unix)]
fn passes_on_signals() {
    use std::time::{Duration, Instant};

    use crate::npm_launcher_explains_failures::{install, node, prebuilt};
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;
    use wait_timeout::ChildExt;

    let Some((node, platform)) = node() else {
        println!("node isn't installed; skipped");
        return;
    };
    if !prebuilt(&platform) {
        println!("oughta has no prebuilt binary for {platform}; skipped");
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let launcher = install(temp.path(), &node, Some(&platform), true);
    for signal in [Signal::SIGINT, Signal::SIGTERM, Signal::SIGHUP] {
        let record = temp.path().join(signal.as_str());
        std::fs::create_dir(&record).unwrap();
        let mut child = std::process::Command::new(&node)
            .arg(&launcher)
            .args(["-e", STOPS_SLOWLY])
            .arg(&record)
            .stdin(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let started = Instant::now();
        while !record.join("ready").exists() {
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "{signal}: the binary never started"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        kill(Pid::from_raw(child.id() as i32), signal).unwrap();
        let Some(status) = child.wait_timeout(Duration::from_secs(60)).unwrap() else {
            let _ = child.kill();
            panic!("{signal}: the launcher didn't stop");
        };
        assert_eq!(
            std::fs::read_to_string(record.join("signal"))
                .ok()
                .as_deref(),
            Some(signal.as_str()),
            "{signal} didn't reach the binary"
        );
        assert!(
            record.join("done").exists(),
            "{signal}: the launcher exited before the binary"
        );
        assert_eq!(status.code(), Some(7), "{signal}: {status}");
    }
}
