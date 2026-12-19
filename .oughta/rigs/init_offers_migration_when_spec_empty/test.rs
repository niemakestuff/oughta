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
    assert_eq!(text.trim_end().lines().last(), Some(LINE), "{text}");
    write(
        p,
        "oughts/a.yaml",
        "intent: A.\n\nx:\n  intent: Something holds.\n  when: always\n",
    );
    let out = oughta(p).arg("init").output().unwrap();
    assert!(!String::from_utf8_lossy(&out.stdout).contains(LINE));
}
