use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn reserved_names_exact() {
    for name in [
        "com0",
        "com10",
        "lpt0",
        "lpt10",
        "nul1",
        "console",
        "auxiliary",
    ] {
        let dir = common::project();
        let p = dir.path();
        let key = format!("intent: x\n{name}:\n  intent: y\n  checked: always\n");
        let as_file = format!("oughts/{name}.yaml");
        let as_dir = format!("oughts/{name}/b.yaml");
        let ought = "intent: z\nchecked: always\n";
        for (rel, text) in [
            ("oughts/a.yaml", key.as_str()),
            (as_file.as_str(), ought),
            (as_dir.as_str(), ought),
        ] {
            let _ = std::fs::remove_dir_all(p.join("oughts"));
            write(p, rel, text);
            let (code, _, err) = run(p, &["status"]);
            assert_eq!(code, 0, "{rel}: {err}");
            assert!(names(p).contains(&name.to_string()), "{rel}");
        }
    }
}
