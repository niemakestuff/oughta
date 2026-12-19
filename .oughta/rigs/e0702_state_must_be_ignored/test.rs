use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, lock, read, write};

#[test]
fn e0702_state_must_be_ignored() {
    let message = "E0702: the rigs' state/ folders aren't git-ignored, and probe output can contain secrets. Run `oughta init` to restore .oughta/.gitignore, or remove any `!` rule that un-ignores them\n";
    let dir = project_x(PASSING_RIG);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let gitignore = read(p, ".oughta/.gitignore");
    std::fs::remove_file(p.join(".oughta/.gitignore")).unwrap();
    for command in ["run", "drill"] {
        let (code, out, err) = cmd(p, &[command]);
        assert_eq!(code, 2, "{command}");
        assert_eq!(out, "", "{command}");
        assert_eq!(err, message, "{command}");
    }
    write(p, ".oughta/.gitignore", &gitignore);
    assert_eq!(cmd(p, &["run"]).0, 0);
    write(p, ".oughta/rigs/.gitignore", "!*/state/\n");
    let (code, _, err) = cmd(p, &["run"]);
    assert_eq!(code, 2);
    assert_eq!(err, message);
}
