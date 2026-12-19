use crate::helpers::run_behaviors::*;

#[test]
fn no_project_error_wording() {
    let empty = tempfile::tempdir().unwrap();
    for command in ["run", "drill", "status", "lock", "history"] {
        let o = go(empty.path(), &[command]);
        assert_eq!(o.code, 2, "{command}");
        assert_eq!(
            o.stderr,
            "E0101: no oughta project here: no `.oughta/` in this directory or any parent. Run `oughta init` to create one\n",
            "{command}"
        );
    }
}
