use crate::helpers::spec::*;

#[test]
fn duplicate_keys_are_rejected_with_a_line() {
    // A key repeated in one map is invalid YAML, reported at its second use.
    let err = status_error(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  checked: always\nb:\n  intent: z\n  checked: always\n",
    )]);
    assert!(
        err.starts_with("E0301: oughts/a.yaml:5: invalid YAML"),
        "{err}"
    );
}

#[test]
fn duplicate_names_across_files_and_directories() {
    const ABSTRACT: &str = "intent: x\nm:\n  intent: y\n  checked: always\n";
    const CONCRETE: &str = "intent: x\nchecked: always\n";
    const KEY: &str = "intent: x\nsame:\n  intent: y\n  checked: always\n";
    // Every pair of places a name can be used twice, and the two locations named.
    for (files, name, first, second) in [
        (
            &[
                ("oughts/machines.yaml", ABSTRACT),
                ("oughts/machines/b.yaml", ABSTRACT),
            ][..],
            "machines",
            "oughts/machines/",
            "oughts/machines.yaml",
        ),
        (
            &[
                ("oughts/a/same.yaml", CONCRETE),
                ("oughts/b/same.yaml", CONCRETE),
            ],
            "same",
            "oughts/a/same.yaml",
            "oughts/b/same.yaml",
        ),
        (
            &[
                ("oughts/a/same/x.yaml", CONCRETE),
                ("oughts/b/same/y.yaml", CONCRETE),
            ],
            "same",
            "oughts/a/same/",
            "oughts/b/same/",
        ),
        (
            &[("oughts/a.yaml", KEY), ("oughts/b.yaml", KEY)],
            "same",
            "oughts/a.yaml:2",
            "oughts/b.yaml:2",
        ),
        (
            &[("oughts/a.yaml", KEY), ("oughts/d/same.yaml", CONCRETE)],
            "same",
            "oughts/a.yaml:2",
            "oughts/d/same.yaml",
        ),
    ] {
        let err = status_error(files);
        assert!(
            err.starts_with(&format!(
                "E0312: ought name `{name}` is used twice: at {first} and at {second}. "
            )),
            "{err}"
        );
    }
}
