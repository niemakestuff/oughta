use crate::common;
use crate::helpers::docs_behaviors::*;
use common::oughta;

#[test]
fn audit_logs_are_yaml_files_in_audits() {
    let dir = common::project();
    std::fs::remove_dir_all(dir.path().join(".oughta/audits")).unwrap();
    oughta(dir.path()).arg("status").assert().success();
    let bad = "not: an audit log\n";
    assert_valid(&[
        (NAME, LOG),
        ("notes.txt", bad),
        ("20261217T084700Z-aaaa.yml", bad),
        ("README.md", bad),
        ("old/20261217T084700Z-bbbb.yaml", bad),
    ]);
    assert_code(&[("20261217T084700Z-aaaa.yaml", bad)], "E0601", &[]);
}
