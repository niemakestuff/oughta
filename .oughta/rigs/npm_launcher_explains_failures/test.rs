use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::common;
use crate::helpers::release::TARGETS;
use common::{assert_has, file, write};

/// node and the platform package npm would install for it (`linux-x64`, …), or None without
/// node.
pub(crate) fn node() -> Option<(PathBuf, String)> {
    let out = Command::new("node")
        .args([
            "-p",
            "process.execPath + '\\n' + process.platform + '-' + process.arch",
        ])
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let mut lines = text.lines();
    let found = (PathBuf::from(lines.next()?), lines.next()?.to_string());
    out.status.success().then_some(found)
}

/// Whether oughta ships a binary for the npm platform `platform`.
pub(crate) fn prebuilt(platform: &str) -> bool {
    TARGETS.iter().any(|(_, p)| *p == platform)
}

/// The launcher as npm installs it in `dir`, returning its path, with the platform package
/// `@oughta/{platform}` unless `platform` is None. The package's binary, unless `binary` is
/// false, is node itself (a link or copy on Windows, where it must be an .exe; a script running
/// it elsewhere), so a test makes it do what it needs with `-e`.
pub(crate) fn install(dir: &Path, node: &Path, platform: Option<&str>, binary: bool) -> PathBuf {
    let launcher = write(dir, "bin/oughta.js", &file("npm/bin/oughta.js"));
    let Some(platform) = platform else {
        return launcher;
    };
    let package = format!("node_modules/@oughta/{platform}");
    write(
        dir,
        &format!("{package}/package.json"),
        &format!("{{\"name\": \"@oughta/{platform}\", \"version\": \"0.0.0\"}}\n"),
    );
    if !binary {
        return launcher;
    }
    if cfg!(windows) {
        let exe = dir.join(format!("{package}/bin/oughta.exe"));
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        if std::fs::hard_link(node, &exe).is_err() {
            std::fs::copy(node, &exe).unwrap();
        }
    } else {
        let script = format!("#!/bin/sh\nexec '{}' \"$@\"\n", node.display());
        let _exe = write(dir, &format!("{package}/bin/oughta"), &script);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&_exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    launcher
}

/// Runs the launcher with node's options `options` and `args`, which reach the binary.
fn launch(node: &Path, options: &[&str], launcher: &Path, args: &[&str]) -> Output {
    Command::new(node)
        .args(options)
        .arg(launcher)
        .args(args)
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Asserts that the launcher failed on its own: exit 2, an error, saying `says`.
fn assert_error(out: &Output, says: &str) {
    assert_eq!(out.status.code(), Some(2), "{}", stderr(out));
    assert!(stderr(out).contains(says), "{says:?} in\n{}", stderr(out));
}

#[test]
fn npm_launcher_explains_failures() {
    assert_has(
        "docs/reference/drift-and-verdicts.md",
        &file("docs/reference/drift-and-verdicts.md"),
        &[
            "When the launcher can't start `oughta` (no prebuilt binary for the system, the platform package missing, or the binary failing to start), it exits 2 with a message.",
        ],
    );
    let Some((node, platform)) = node() else {
        println!("node isn't installed; skipped");
        return;
    };
    if !prebuilt(&platform) {
        println!("oughta has no prebuilt binary for {platform}; skipped");
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    // No prebuilt binary: the launcher, told it runs on another processor, says how else to
    // install oughta.
    let launcher = install(&dir.join("other"), &node, Some(&platform), true);
    let preload = write(
        dir,
        "other.js",
        "Object.defineProperty(process, \"arch\", { value: \"mips\" });\n",
    );
    let out = launch(
        &node,
        &["--require", preload.to_str().unwrap()],
        &launcher,
        &[],
    );
    let other = format!("{}-mips", platform.split('-').next().unwrap());
    assert_error(
        &out,
        &format!("oughta: no prebuilt binary for {other}. Install with: cargo install oughta"),
    );

    // The platform package missing.
    let launcher = install(&dir.join("missing"), &node, None, false);
    assert_error(
        &launch(&node, &[], &launcher, &["--version"]),
        &format!(
            "oughta: the package @oughta/{platform} is missing. Reinstall without --no-optional / --omit=optional."
        ),
    );

    // The binary can't start.
    let launcher = install(&dir.join("broken"), &node, Some(&platform), false);
    assert_error(
        &launch(&node, &[], &launcher, &["--version"]),
        "oughta: couldn't run ",
    );

    // Otherwise the binary's exit code, 1 and 2 included: they're oughta's own.
    let launcher = install(&dir.join("installed"), &node, Some(&platform), true);
    for exit in [0, 1, 2, 3] {
        let script = format!("process.exit({exit})");
        let out = launch(&node, &[], &launcher, &["-e", &script]);
        assert_eq!(out.status.code(), Some(exit), "{}", stderr(&out));
        assert_eq!(stderr(&out), "", "exit {exit}");
    }
    // Ended by a signal: 128 plus its number, as a shell reports it.
    if cfg!(unix) {
        for (signal, exit) in [("SIGINT", 130), ("SIGTERM", 143)] {
            let script = format!("process.kill(process.pid, \"{signal}\")");
            let out = launch(&node, &[], &launcher, &["-e", &script]);
            assert_eq!(out.status.code(), Some(exit), "{signal}: {}", stderr(&out));
        }
    }
}
