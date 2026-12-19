use crate::common;
use common::{oughta, read, write};

#[test]
fn init_writes_through_a_symlinked_agents_md() {
    // init replaces the file, so a hard link to it keeps the old text.
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, "AGENTS.md", "# Agents\n");
    std::fs::hard_link(p.join("AGENTS.md"), p.join("CLAUDE.md")).unwrap();
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert!(read(p, "AGENTS.md").contains("<!-- oughta:start -->"));
    assert_eq!(read(p, "CLAUDE.md"), "# Agents\n");

    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, "CLAUDE.md", "# Claude\n");
    write(p, "ci.yml", "name: mine\n");
    std::fs::create_dir_all(p.join(".github/workflows")).unwrap();
    let links = [
        (p.join("CLAUDE.md"), "AGENTS.md"),
        (p.join("ci.yml"), ".github/workflows/oughta.yml"),
    ];
    for (target, link) in &links {
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, p.join(link)).is_ok();
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(target, p.join(link)).is_ok();
        if !made {
            eprintln!("symlinks unavailable here; skipped");
            return;
        }
    }
    oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "github"])
        .assert()
        .success();
    for (_, link) in &links {
        let meta = std::fs::symlink_metadata(p.join(link)).unwrap();
        assert!(
            meta.file_type().is_symlink(),
            "{link} is no longer a symlink"
        );
    }
    let claude = read(p, "CLAUDE.md");
    assert!(
        claude.starts_with("# Claude\n\n<!-- oughta:start -->"),
        "{claude}"
    );
    assert!(read(p, "ci.yml").contains("oughta drill"));

    // Links to files that don't exist yet, relative to the link's folder: the files are
    // created there.
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::create_dir_all(p.join("docs")).unwrap();
    std::fs::create_dir_all(p.join("ci")).unwrap();
    std::fs::create_dir_all(p.join(".github/workflows")).unwrap();
    let dangling = [
        ("docs/AGENTS.md", "AGENTS.md"),
        ("../../ci/oughta.yml", ".github/workflows/oughta.yml"),
    ];
    for (target, link) in dangling {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, p.join(link)).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(target.replace('/', "\\"), p.join(link)).unwrap();
    }
    oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "github"])
        .assert()
        .success();
    for (_, link) in dangling {
        let meta = std::fs::symlink_metadata(p.join(link)).unwrap();
        assert!(
            meta.file_type().is_symlink(),
            "{link} is no longer a symlink"
        );
    }
    assert!(read(p, "docs/AGENTS.md").starts_with("<!-- oughta:start -->"));
    assert!(read(p, "ci/oughta.yml").contains("oughta drill"));
}
