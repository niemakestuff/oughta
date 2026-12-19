use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0301_invalid_yaml() {
    let err = file_error("intent: x\nb:\n  intent: [y\n  when: always\n");
    assert!(err.starts_with("E0301: oughts/a.yaml:"), "{err}");
    assert!(err.contains(": invalid YAML: "), "{err}");
    let err =
        file_error("intent: x\nb:\n  intent: y\n  when: always\nb:\n  intent: z\n  when: always\n");
    assert!(
        err.starts_with("E0301: oughts/a.yaml:5: invalid YAML: "),
        "{err}"
    );
    let err = file_error("intent: x\nb:\n  intent: y\n  intent: z\n  when: always\n");
    assert!(
        err.starts_with("E0301: oughts/a.yaml:4: invalid YAML: "),
        "{err}"
    );
    // Merge-conflict markers, even where YAML reads them as text (a quoted intent may go on at
    // the start of a line), are named at the first marker's line.
    let markers = "E0301: oughts/a.yaml:4: merge-conflict markers; resolve the conflict, then remove every marker line";
    for text in [
        "intent: x\nb:\n  intent: y\n<<<<<<< HEAD\n  when: always\n=======\n  when: daily\n>>>>>>> other\n",
        "intent: x\nb:\n  intent: \"one\n<<<<<<< HEAD\n  two\n=======\n  three\n>>>>>>> other\n  four\"\n  when: always\n",
        "intent: \"x\nand y\n\n=======\nz\"\nb:\n  intent: y\n  when: always\n",
        "intent: x\nb: {intent: \"y\nz\n>>>>>>> other\n\", when: always}\n",
    ] {
        assert_eq!(file_error(text), markers, "{text}");
    }
    assert_eq!(
        file_error("\u{feff}<<<<<<< HEAD\nintent: x\n=======\nintent: y\n>>>>>>> other\n"),
        "E0301: oughts/a.yaml:1: merge-conflict markers; resolve the conflict, then remove every marker line"
    );
}
