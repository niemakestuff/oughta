use crate::common;
use common::{output, read, write};

#[test]
fn init_creates_folders_before_checking_the_lock() {
    for lock in [
        "<<<<<<< HEAD\nversion: 1\noughts: {}\n=======\n>>>>>>> other\n",
        "version: 1\noughts:\n  x:\n    intent_hash: nope\n",
        "version: 999\noughts: {}\n",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, ".oughta/oughta.lock", lock);
        std::fs::remove_dir_all(p.join(".oughta/shared")).unwrap();
        std::fs::remove_file(p.join(".oughta/.gitignore")).unwrap();
        let (code, out, err) = output(p, &["init", "--agents-md", "yes", "--ci-setup", "github"]);
        assert_eq!(code, 2, "{lock}: {err}");
        assert_eq!(
            out,
            "Created .oughta/shared/\nCreated .oughta/.gitignore (keeps rig state and run.lock out of git)\n",
            "{lock}"
        );
        assert!(err.starts_with("E050"), "{err}");
        assert!(p.join(".oughta/shared").is_dir());
        assert!(read(p, ".oughta/.gitignore").contains("rigs/*/state/"));
        assert!(!p.join("AGENTS.md").exists(), "no AGENTS.md");
        assert!(!p.join(".github").exists(), "no workflow");
        assert_eq!(read(p, ".oughta/oughta.lock"), lock, "the lock untouched");
    }
}
