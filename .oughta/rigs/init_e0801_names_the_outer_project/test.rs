use crate::common;
use common::output;

#[test]
fn init_e0801_names_the_outer_project() {
    let dir = common::project();
    for (sub, shown) in [("a", ".."), ("a/b", "../..")] {
        let path = dir.path().join(sub);
        std::fs::create_dir_all(&path).unwrap();
        let (code, out, err) = output(&path, &["init"]);
        assert_eq!(code, 2);
        assert!(out.is_empty(), "{out}");
        assert_eq!(
            err.trim_end(),
            format!(
                "E0801: already inside the oughta project at `{shown}`; a nested project would take over commands run from this folder. Create it from a terminal, where `oughta init` asks first"
            )
        );
        assert!(!path.join(".oughta").exists());
        assert!(!path.join("oughts").exists());
    }
}
