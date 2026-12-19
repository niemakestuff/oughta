use crate::common;
use crate::helpers::run::*;
use common::oughta;

#[test]
fn g19_probe_output_not_in_git() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    std::fs::remove_file(dir.path().join(".oughta/.gitignore")).unwrap();
    for cmd in ["run", "drill"] {
        let out = oughta(dir.path()).arg(cmd).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{cmd}");
        assert!(
            String::from_utf8_lossy(&out.stderr).starts_with("E0702"),
            "{cmd}"
        );
        assert!(
            !dir.path().join(".oughta/rigs/x/state").exists(),
            "{cmd} wrote state"
        );
    }
}
