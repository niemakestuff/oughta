use crate::common;
use common::output;

#[test]
fn init_flag_values_lowercase() {
    for (flag, value) in [
        ("--agents-md", "YES"),
        ("--agents-md", "y"),
        ("--ci-setup", "GitHub"),
        ("--ci-setup", "gitlab"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (code, out, err) = output(dir.path(), &["init", flag, value]);
        assert_eq!(code, 2, "{flag} {value}: {err}");
        assert!(out.is_empty(), "{out}");
        assert!(
            err.contains(&format!("invalid value '{value}' for '{flag}")),
            "{err}"
        );
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().count(),
            0,
            "{flag} {value} created something"
        );
    }
    // Every lowercase value is taken.
    for args in [
        ["init", "--agents-md", "yes", "--ci-setup", "github"],
        ["init", "--agents-md", "no", "--ci-setup", "none"],
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (code, _, err) = output(dir.path(), &args);
        assert_eq!(code, 0, "{args:?}: {err}");
        assert!(!err.contains("invalid value"), "{args:?}: {err}");
    }
}
