use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn oughts_file_refused() {
    let dir = common::project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join("oughts")).unwrap();
    write(p, "oughts", "intent: x\nchecked: always\n");
    for args in [
        &["status"][..],
        &["run"],
        &["drill"],
        &["lock"],
        &["history"],
        &["init"],
    ] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert_eq!(
            err.trim_end(),
            "E0314: oughts is a file; the spec is the directory oughts/, holding .yaml files. Move the file into oughts/ as a .yaml file",
            "{args:?}"
        );
    }
}
