use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn file_errors_name_the_file() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    let lock_file = p.join(".oughta/oughta.lock");
    let _ = std::fs::remove_file(&lock_file);
    std::fs::create_dir(&lock_file).unwrap();
    for command in ["status", "run", "lock"] {
        let o = go(p, &[command]);
        assert_eq!(o.code, 2, "{command}: {}", o.stderr);
        let message = o.stderr.trim_end();
        let (path, reason) = message
            .strip_prefix("E0104: ")
            .and_then(|m| m.split_once("oughta.lock: "))
            .unwrap_or_else(|| panic!("{command}: {message}"));
        assert!(path.contains(".oughta"), "{message}");
        assert!(!reason.trim().is_empty(), "the system's reason: {message}");
    }
    // A spec file that can't be read: a link named like one, whose target is gone.
    let dir = common::project();
    let p = dir.path();
    std::fs::create_dir_all(p.join("oughts")).unwrap();
    let (link, gone) = (p.join("oughts").join("a.yaml"), p.join("gone"));
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&gone)
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&gone, &link).is_ok();
    assert!(made, "can't make a link");
    let o = go(p, &["status"]);
    assert_eq!(o.code, 2, "{}", o.stderr);
    let message = o.stderr.trim_end();
    let (path, reason) = message
        .strip_prefix("E0104: ")
        .and_then(|m| m.rsplit_once(": "))
        .unwrap_or_else(|| panic!("{message}"));
    assert!(
        path.replace('\\', "/").ends_with("/oughts/a.yaml"),
        "{message}"
    );
    assert!(
        reason.contains("os error"),
        "the system's message: {message}"
    );
}
