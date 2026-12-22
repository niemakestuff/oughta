use crate::common;
use common::{oughta, write};

#[test]
fn init_says_who_reviews_what_only_while_the_spec_is_empty() {
    const LINES: &str = "You review the requirements in oughts/; the checks are your agent's job.\nWant the checks reviewed? Ask your agent for an audit, e.g. before a release.\n";
    const MIGRATION: &str = "Existing tests or docs?";
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let out = oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // Between the blank line and the migration line.
    assert!(
        text.contains(&format!(".\n\n{LINES}{MIGRATION}")),
        "{text:?}"
    );
    // Plain where colors are on (the variable stands in for a terminal).
    let out = oughta(p)
        .arg("init")
        .env_remove("NO_COLOR")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains(&format!(".\n\n{LINES}\x1b[33m{MIGRATION}")),
        "{text:?}"
    );
    write(
        p,
        "oughts/a.yaml",
        "intent: A.\n\nx:\n  intent: Something holds.\n  checked: always\n",
    );
    let out = oughta(p).arg("init").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains("You review"), "{text}");
    assert!(!text.contains("Want the checks reviewed?"), "{text}");
}
