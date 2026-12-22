use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0301_plain_parser_messages() {
    // The position is given once, in front, and no hint names the parser's own settings.
    assert_eq!(
        file_error(
            "intent: x\nb:\n  intent: y\n  checked: always\nb:\n  intent: z\n  checked: always\n"
        ),
        "E0301: oughts/a.yaml:5: invalid YAML: duplicate mapping key `b` is not allowed here"
    );
    assert_eq!(
        file_error("intent: x\nb: c: d\n"),
        "E0301: oughts/a.yaml:2: invalid YAML: mapping values are not allowed in this context; a text value with `: ` or starting with a backtick needs quotes, or `>` and the text on the lines below"
    );
    // A file whose aliases expand past what a spec file may hold.
    let mut bomb = String::from("a: &a [x, x, x, x, x, x, x, x, x]\n");
    for (n, prev) in ('b'..='j').zip('a'..) {
        let refs = vec![format!("*{prev}"); 9].join(", ");
        bomb.push_str(&format!("{n}: &{n} [{refs}]\n"));
    }
    bomb.push_str("intent: x\nchecked: always\n");
    let err = file_error(&bomb);
    assert!(
        err.starts_with("E0301: oughts/a.yaml:")
            && err.ends_with(": too large to read; split it into smaller files"),
        "{err}"
    );
}
