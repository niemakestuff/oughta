use crate::common;
use crate::helpers::spec_behaviors::*;

#[test]
fn spec_error_locations() {
    let err = status_error(&[("oughts/Bad/x.yaml", b"intent: x\nchecked: always\n")]);
    assert!(err.starts_with("E0310: oughts/Bad/: `Bad`"), "{err}");
    let err = status_error(&[("oughts/sub/Bad.yaml", b"intent: x\nchecked: always\n")]);
    assert!(
        err.starts_with("E0310: oughts/sub/Bad.yaml: `Bad`"),
        "{err}"
    );
    let err = status_error(&[(
        "oughts/sub/deeper/a.yaml",
        b"intent: x\n\nBad:\n  intent: y\n  checked: always\n",
    )]);
    assert!(
        err.starts_with("E0310: oughts/sub/deeper/a.yaml:3: `Bad`"),
        "{err}"
    );
    let err = status_error(&[(
        "oughts/sub/a.yaml",
        b"intent: x\nb:\n  intent: y\n  checked: always\n  wip: maybe\n",
    )]);
    assert!(err.starts_with("E0307: oughts/sub/a.yaml:5: "), "{err}");
    // From a subfolder, inside the spec or not, the place is still relative to the project root.
    let dir = common::project();
    let p = dir.path();
    common::write(
        p,
        "oughts/sub/a.yaml",
        "intent: x
b:
  intent: y
  checked: always
  wip: maybe
",
    );
    std::fs::create_dir_all(p.join("src/a")).unwrap();
    for sub in ["oughts/sub", "src/a"] {
        let out = common::oughta(&p.join(sub)).arg("status").output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{sub}: {err}");
        assert!(
            err.starts_with("E0307: oughts/sub/a.yaml:5: "),
            "{sub}: {err}"
        );
    }
}
