use crate::helpers::spec_tree::*;

#[test]
fn names_are_safe_rig_folders() {
    let key = |name: &str| format!("intent: x\n{name}:\n  intent: y\n  checked: always\n");
    for bad in ["Upper", "a-b", "a.b", "é"] {
        rejected(&[("oughts/a.yaml", &key(bad))], "E0310");
    }
    rejected(
        &[("oughts/Big.yaml", "intent: x\nchecked: always\n")],
        "E0310",
    );
    let mut reserved: Vec<String> = ["con", "prn", "aux", "nul"].map(String::from).to_vec();
    for n in 1..=9 {
        reserved.push(format!("com{n}"));
        reserved.push(format!("lpt{n}"));
    }
    for name in &reserved {
        rejected(&[("oughts/a.yaml", &key(name))], "E0311");
        rejected(
            &[(
                &format!("oughts/{name}.yaml"),
                "intent: x\nchecked: always\n",
            )],
            "E0311",
        );
    }
    // Windows can't create a directory with a reserved name.
    #[cfg(unix)]
    for name in &reserved {
        rejected(
            &[(
                &format!("oughts/{name}/a.yaml"),
                "intent: x\nchecked: always\n",
            )],
            "E0311",
        );
    }
    for field in ["intent", "checked", "wip"] {
        rejected(
            &[(
                &format!("oughts/{field}.yaml"),
                "intent: x\nchecked: always\n",
            )],
            "E0311",
        );
        rejected(
            &[(
                &format!("oughts/{field}/a.yaml"),
                "intent: x\nchecked: always\n",
            )],
            "E0311",
        );
    }
    // YAML reads `null` as no value, so it can't be a key, in the spec or in the lock.
    rejected(&[("oughts/a.yaml", &key("null"))], "E0301");
    for files in [
        [("oughts/null.yaml", "intent: x\nchecked: always\n")],
        [("oughts/null/a.yaml", "intent: x\nchecked: always\n")],
    ] {
        let err = rejected(&files, "E0311");
        assert!(err.contains("YAML reads it as no value"), "{err}");
    }
    accepted(&[("oughts/a.yaml", &key("com0_lpt10_x9"))]);
    accepted(&[("oughts/a.yaml", &key("nulls"))]);
    // No file system has folder names over 255 characters, so no rig could be built for one.
    accepted(&[("oughts/a.yaml", &key(&"a".repeat(255)))]);
    let err = rejected(&[("oughts/a.yaml", &key(&"a".repeat(256)))], "E0311");
    assert!(
        err.starts_with(&format!(
            "E0311: oughts/a.yaml:2: `{}` can't be an ought name: it's longer than 255 characters, and every name becomes a rig folder",
            "a".repeat(256)
        )),
        "{err}"
    );
}
