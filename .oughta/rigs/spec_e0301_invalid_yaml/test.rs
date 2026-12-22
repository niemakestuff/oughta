use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0301_invalid_yaml() {
    let err = file_error("intent: x\nb:\n  intent: [y\n  checked: always\n");
    assert!(err.starts_with("E0301: oughts/a.yaml:"), "{err}");
    assert!(err.contains(": invalid YAML: "), "{err}");
    let err = file_error(
        "intent: x\nb:\n  intent: y\n  checked: always\nb:\n  intent: z\n  checked: always\n",
    );
    assert!(
        err.starts_with("E0301: oughts/a.yaml:5: invalid YAML: "),
        "{err}"
    );
    let err = file_error("intent: x\nb:\n  intent: y\n  intent: z\n  checked: always\n");
    assert!(
        err.starts_with("E0301: oughts/a.yaml:4: invalid YAML: "),
        "{err}"
    );
    // Merge-conflict markers, even where YAML reads them as text (a quoted intent may go on at
    // the start of a line), are named at the first marker's line.
    let markers = "E0301: oughts/a.yaml:4: merge-conflict markers; resolve the conflict, then remove every marker line";
    for text in [
        "intent: x\nb:\n  intent: y\n<<<<<<< HEAD\n  checked: always\n=======\n  checked: daily\n>>>>>>> other\n",
        "intent: x\nb:\n  intent: \"one\n<<<<<<< HEAD\n  two\n=======\n  three\n>>>>>>> other\n  four\"\n  checked: always\n",
        "intent: \"x\nand y\n\n=======\nz\"\nb:\n  intent: y\n  checked: always\n",
        "intent: x\nb: {intent: \"y\nz\n>>>>>>> other\n\", checked: always}\n",
    ] {
        assert_eq!(file_error(text), markers, "{text}");
    }
    assert_eq!(
        file_error("\u{feff}<<<<<<< HEAD\nintent: x\n=======\nintent: y\n>>>>>>> other\n"),
        "E0301: oughts/a.yaml:1: merge-conflict markers; resolve the conflict, then remove every marker line"
    );
}
