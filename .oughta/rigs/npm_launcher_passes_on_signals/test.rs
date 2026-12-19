use crate::common;
use common::{assert_has, file};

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
}
