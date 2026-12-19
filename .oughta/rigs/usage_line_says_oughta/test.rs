use crate::helpers::run_behaviors::*;

#[test]
fn usage_line_says_oughta() {
    let dir = tempfile::tempdir().unwrap();
    let usage = |args: &[&str]| -> Vec<String> {
        let o = go(dir.path(), args);
        (o.stdout + &o.stderr)
            .lines()
            .filter(|l| l.starts_with("Usage: "))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(usage(&["--help"]), ["Usage: oughta <COMMAND>"]);
    assert_eq!(usage(&["frobnicate"]), ["Usage: oughta <COMMAND>"]);
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let flag = usage(&[command, "--help"]);
        assert_eq!(flag.len(), 1, "{command}: {flag:?}");
        assert!(
            flag[0].starts_with(&format!("Usage: oughta {command}")),
            "{flag:?}"
        );
        assert_eq!(usage(&["help", command]), flag, "{command}");
    }
    let error = usage(&["run", "--frobnicate"]);
    assert!(
        error.len() == 1 && error[0].starts_with("Usage: oughta run "),
        "{error:?}"
    );
}
