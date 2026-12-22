use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn one_yaml_document() {
    let dir = common::project();
    let p = dir.path();
    for text in [
        "intent: a\nchecked: always\n---\nintent: b\nchecked: always\n",
        "intent: a\nchecked: always\n---\n",
    ] {
        write(p, "oughts/m.yaml", text);
        let (code, out, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{out}");
        let (at, message) = err.trim_end().split_once(": a spec").unwrap();
        assert!(at.starts_with("E0301: oughts/m.yaml:"), "{err}");
        assert_eq!(
            message, " file holds one YAML document; this one has several",
            "{err}"
        );
    }
    write(p, "oughts/m.yaml", "---\nintent: a\nchecked: always\n...\n");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(names(p), ["m"]);
}
