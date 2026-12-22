use crate::common;
use common::{oughta, write};

#[test]
fn init_offers_migration_only_while_the_spec_is_empty() {
    const LINE: &str = "Existing tests or docs? Ask your agent to move them into oughta.";
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let out = oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // Last, after one blank line, and plain when it isn't shown on a terminal.
    assert!(text.ends_with(&format!(".\n\n{LINE}\n")), "{text:?}");
    // Yellow where colors are on (the variable stands in for a terminal).
    let out = oughta(p)
        .arg("init")
        .env_remove("NO_COLOR")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.ends_with(&format!(".\n\n\x1b[33m{LINE}\x1b[0m\n")),
        "{text:?}"
    );
    write(
        p,
        "oughts/a.yaml",
        "intent: A.\n\nx:\n  intent: Something holds.\n  checked: always\n",
    );
    let out = oughta(p).arg("init").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains(LINE), "{text}");
    assert!(!text.contains("\n\n"), "{text:?}");
}
