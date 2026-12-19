use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::read;

#[test]
fn dangling_oughts_link_refused() {
    // A link to a folder that's gone, such as one moved away or on a drive that isn't there:
    // oughts/ itself, or a folder inside it.
    for linked in ["oughts", "oughts/top"] {
        let dir = locked_project();
        let p = dir.path();
        if linked == "oughts/top" {
            std::fs::rename(p.join("oughts/top.yaml"), p.join("top")).unwrap();
            std::fs::create_dir(p.join("oughts/top")).unwrap();
            std::fs::rename(p.join("top"), p.join("oughts/top/inner.yaml")).unwrap();
        }
        let link = linked
            .split('/')
            .fold(p.to_path_buf(), |path, c| path.join(c));
        let elsewhere = p.join("elsewhere");
        std::fs::rename(&link, &elsewhere).unwrap();
        #[cfg(windows)]
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&elsewhere)
            .output()
            .is_ok_and(|o| o.status.success());
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&elsewhere, &link).is_ok();
        assert!(made, "can't make a link");
        assert_eq!(run(p, &["status"]).0, 0, "{linked}");
        std::fs::remove_dir_all(&elsewhere).unwrap();
        // Not a smaller spec, whose missing oughts lock would drop, removing their rigs.
        for args in [&["status"][..], &["run"], &["drill"], &["lock"]] {
            let (code, out, err) = run(p, args);
            assert_eq!(code, 2, "{linked} {args:?}: {out}{err}");
            assert!(err.starts_with("E0104: "), "{linked} {args:?}: {err}");
            let (path, _) = err[7..].rsplit_once(": ").unwrap();
            assert!(path.replace('\\', "/").ends_with(linked), "{err}");
        }
        assert!(p.join(".oughta/rigs/one/rig.star").is_file(), "{linked}");
        assert!(read(p, ".oughta/oughta.lock").contains("one:"), "{linked}");
    }
    // A spec file that is a link to nothing, under any name a spec file could have.
    for linked in ["oughts/top.yaml", "oughts/top.YAML", "oughts/top.yml"] {
        let dir = locked_project();
        let p = dir.path();
        std::fs::remove_file(p.join("oughts/top.yaml")).unwrap();
        let link = linked
            .split('/')
            .fold(p.to_path_buf(), |path, c| path.join(c));
        // A file symlink where the system allows one (on Windows it needs developer mode).
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(p.join("gone.yaml"), &link).is_err() {
            link_to(&p.join("gone"), &link);
        }
        #[cfg(unix)]
        link_to(&p.join("gone.yaml"), &link);
        for args in [&["status"][..], &["run"], &["drill"], &["lock"]] {
            let (code, out, err) = run(p, args);
            assert_eq!(code, 2, "{linked} {args:?}: {out}{err}");
            assert!(err.starts_with("E0104: "), "{linked} {args:?}: {err}");
            let (path, _) = err[7..].rsplit_once(": ").unwrap();
            assert!(path.replace('\\', "/").ends_with(linked), "{err}");
        }
        assert!(p.join(".oughta/rigs/one/rig.star").is_file(), "{linked}");
        assert!(read(p, ".oughta/oughta.lock").contains("one:"), "{linked}");
    }
}
