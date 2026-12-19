use crate::common;
use common::oughta;
use predicates::str::contains;

#[test]
fn init_refuses_nested_project_without_terminal() {
    let dir = common::project();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    oughta(&sub)
        .arg("init")
        .assert()
        .code(2)
        .stderr(contains("E0801"));
    let left: Vec<_> = std::fs::read_dir(&sub).unwrap().flatten().collect();
    assert!(left.is_empty(), "init created {left:?}");
}
