use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::read;

#[test]
fn g27_links_checked_out_as_files_refused() {
    // Each case moves the spec behind a link that git checked out as a plain file: a folder link
    // in oughts/, one in a folder with nothing else, a file link, and oughts/ itself.
    for (linked, target) in [
        ("oughts/top", "../elsewhere"),
        ("oughts/group/top", "../../elsewhere"),
        ("oughts/top.yaml", "../elsewhere/top.yaml"),
        ("oughts", "elsewhere"),
    ] {
        let dir = locked_project();
        let p = dir.path();
        if linked == "oughts" {
            std::fs::rename(p.join("oughts"), p.join("elsewhere")).unwrap();
        } else {
            std::fs::create_dir(p.join("elsewhere")).unwrap();
            std::fs::rename(p.join("oughts/top.yaml"), p.join("elsewhere/top.yaml")).unwrap();
            std::fs::create_dir_all(p.join(linked).parent().unwrap()).unwrap();
        }
        placeholder(p, linked, target);
        for args in [
            &["status"][..],
            &["run"],
            &["drill"],
            &["lock"],
            &["history"],
        ] {
            let (code, out, err) = run(p, args);
            assert_eq!(code, 2, "{linked} {args:?}: {out}{err}");
            assert!(
                err.starts_with(&format!("E0315: {linked}: ")),
                "{linked} {args:?}: {err}"
            );
        }
        // Not a smaller spec, whose missing oughts lock would drop, removing their rigs.
        assert!(p.join(".oughta/rigs/one/rig.star").is_file(), "{linked}");
        assert!(p.join(".oughta/rigs/two/rig.star").is_file(), "{linked}");
        assert!(read(p, ".oughta/oughta.lock").contains("one:"), "{linked}");
    }
}
