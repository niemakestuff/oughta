use crate::common;
use crate::helpers::spec_behaviors::*;
use common::write;

const HINT: &str = "; a text value with `: ` or starting with a backtick needs quotes, or `>` and the text on the lines below";

#[test]
fn spec_e0301_says_to_quote() {
    assert_eq!(
        file_error("intent: x\nb:\n  intent: Run it: now.\n  checked: always\n"),
        format!(
            "E0301: oughts/a.yaml:3: invalid YAML: mapping values are not allowed in this context{HINT}"
        )
    );
    let err = file_error("intent: x\nb:\n  intent: `x` holds.\n  checked: always\n");
    assert!(
        err.starts_with("E0301: oughts/a.yaml:3: invalid YAML: unexpected character")
            && err.ends_with(HINT),
        "{err}"
    );
    // What the hint says works.
    for intent in ["\"Run it: now.\"", "'`x` holds.'", ">\n    Run it: now."] {
        let dir = common::project();
        write(
            dir.path(),
            "oughts/a.yaml",
            &format!("intent: x\nb:\n  intent: {intent}\n  checked: always\n"),
        );
        status_ok(dir.path());
    }
    // Other parser messages get no such hint.
    let err = file_error("intent: x\nb: [\n");
    assert!(
        err.starts_with("E0301: ") && !err.contains("quotes"),
        "{err}"
    );
}
