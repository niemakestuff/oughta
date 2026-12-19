use crate::common;
use common::{assert_has, file};

#[test]
fn npm_launcher_explains_failures() {
    let launcher = file("npm/bin/oughta.js");
    assert_has(
        "npm/bin/oughta.js",
        &launcher,
        &[
            // The launcher's own failures are errors (2): 1 would say a check didn't pass.
            "console.error(`oughta: no prebuilt binary for ${key}. Install with: cargo install oughta`);\n  process.exit(2);",
            "`oughta: the package @oughta/${key} is missing. Reinstall without --no-optional / --omit=optional.`\n  );\n  process.exit(2);",
            "console.error(`oughta: couldn't run ${exe}: ${error.message}`);\n  process.exit(2);",
            // Ended by a signal, oughta has no exit code: 1 would say a check didn't pass.
            "child.on(\"exit\", (code, signal) =>
  process.exit(code === null ? 128 + os.constants.signals[signal] : code)
);",
        ],
    );
    assert_eq!(
        launcher.matches("process.exit(").count(),
        4,
        "the launcher exits only in the three failures and with oughta's own exit"
    );
    assert_has(
        "docs/reference/drift-and-verdicts.md",
        &file("docs/reference/drift-and-verdicts.md"),
        &[
            "When the launcher can't start `oughta` (no prebuilt binary for the system, the platform package missing, or the binary failing to start), it exits 2 with a message.",
        ],
    );
}
