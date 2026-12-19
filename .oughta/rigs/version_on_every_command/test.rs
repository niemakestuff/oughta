use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::output;

#[test]
fn version_on_every_command() {
    let dir = tempfile::tempdir().unwrap();
    let (code, top, _) = output(dir.path(), &["--version"]);
    assert_eq!(code, 0);
    assert_eq!(top, format!("oughta {}\n", env!("CARGO_PKG_VERSION")));
    for command in COMMANDS {
        for flag in ["--version", "-V"] {
            let (code, out, err) = output(dir.path(), &[command, flag]);
            assert_eq!(
                (code, out.as_str()),
                (0, top.as_str()),
                "{command} {flag}: {err}"
            );
        }
    }
    assert!(!dir.path().join(".oughta").exists(), "nothing created");
}
