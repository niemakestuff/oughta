//! Helpers of the unit tests of src/command.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use super::*;

/// Runs `args` in `dir` with the minimal environment, `PATH` replaced when given, then
/// stops whatever it left running (without touching other tests' processes).
pub(super) fn run_in(
    dir: &Path,
    args: &[&str],
    path: Option<&Path>,
    timeout_ms: u64,
) -> Result<CommandOutput, CommandError> {
    let mut env = minimal_environment();
    if let Some(path) = path {
        env.retain(|(k, _)| !k.eq_ignore_ascii_case("PATH"));
        env.push(("PATH".into(), path.into()));
    }
    let arguments: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let tracker = ProcessTracker::default();
    let result = run(
        &CommandSpec {
            arguments: &arguments,
            root: dir,
            cwd: dir,
            env: &env,
            timeout: Duration::from_millis(timeout_ms),
            project_root: dir,
            standard_input: None,
        },
        &tracker,
    );
    #[cfg(unix)]
    for g in std::mem::take(&mut *tracker.groups.lock().unwrap()) {
        kill_group(g);
    }
    #[cfg(windows)]
    for job in std::mem::take(&mut *tracker.jobs.lock().unwrap()) {
        job.terminate();
    }
    result
}

/// Writes a script that prints `word`: `NAME.cmd` on Windows, an executable `NAME` elsewhere.
pub(super) fn script(dir: &Path, name: &str, word: &str) -> String {
    std::fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
    if cfg!(windows) {
        let file = format!("{name}.cmd");
        std::fs::write(dir.join(&file), format!("@echo {word}\r\n")).unwrap();
        file
    } else {
        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\necho {word}\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        name.to_string()
    }
}

/// With PATHEXT `pathext` ("" for unset): for each of .com, .exe, .bat, .cmd and .js, whether
/// `tool` finds `tool.EXT` alone in a PATH directory.
#[cfg(windows)]
pub(super) fn default_extensions_found(pathext: &str) -> Vec<(String, &'static str, bool)> {
    let mut out = Vec::new();
    for ext in ["com", "exe", "bat", "cmd", "js"] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(format!("tool.{ext}")), "x").unwrap();
        let mut env = vec![(
            "PATH".to_string(),
            dir.path().to_string_lossy().into_owned(),
        )];
        if !pathext.is_empty() {
            env.push(("PATHEXT".to_string(), pathext.to_string()));
        }
        let found = resolve("tool", &env, dir.path()).is_some();
        out.push((pathext.to_string(), ext, found));
    }
    out
}
