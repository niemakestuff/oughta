use crate::common;
use crate::helpers::docs_behaviors::*;
use common::root;

#[test]
fn help_error_codes_in_any_case() {
    for code in ["E0101", "E0601", "E0802"] {
        let page = std::fs::read_to_string(root().join(format!("docs/errors/{code}.md"))).unwrap();
        assert_eq!(help(code), page, "oughta help {code}");
        assert_eq!(help(&code.to_lowercase()), page, "oughta help {code}");
    }
}
