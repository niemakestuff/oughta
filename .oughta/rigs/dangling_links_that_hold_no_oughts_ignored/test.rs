use crate::helpers::spec_lock_and_status::*;

#[test]
fn dangling_links_that_hold_no_oughts_ignored() {
    // Emacs marks a file it's editing with a link to nothing, `.#NAME`; other names that can't
    // be an ought or hold one are skipped like the files they'd be.
    let dir = locked_project();
    let p = dir.path();
    let oughts = p.join("oughts");
    for name in [".#top.yaml", ".#notes.md", "README.md", "Old-Notes"] {
        link_to(&p.join("user@host.4242"), &oughts.join(name));
    }
    for args in [&["status"][..], &["drill"], &["lock"]] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 0, "{args:?}: {out}{err}");
    }
    assert!(p.join(".oughta/rigs/one/rig.star").is_file());
    // A link to nothing that could be an ought or hold some is refused.
    for name in ["extra.yaml", "extra.YML", "extra"] {
        let link = oughts.join(name);
        link_to(&p.join("gone"), &link);
        let (code, out, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{name}: {out}{err}");
        assert!(err.starts_with("E0104: "), "{name}: {err}");
        #[cfg(windows)]
        std::fs::remove_dir(&link).unwrap();
        #[cfg(unix)]
        std::fs::remove_file(&link).unwrap();
    }
}
