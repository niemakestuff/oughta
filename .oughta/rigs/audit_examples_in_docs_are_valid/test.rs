use crate::common;
use crate::helpers::docs_behaviors::*;
use common::file;

/// The example logs in `oughta help audit` and `oughta help E0601`, with the earlier finding
/// they refer to.
#[test]
fn audit_examples_in_docs_are_valid() {
    for (page, topic) in [
        ("docs/audit.md", "audit"),
        ("docs/errors/E0601.md", "E0601"),
    ] {
        let text = file(page);
        let start = text.find("```yaml\n").unwrap() + "```yaml\n".len();
        let example = &text[start..start + text[start..].find("```").unwrap()];
        assert!(
            example.contains("started_at: 2026-12-17T08:47:00Z"),
            "{topic}"
        );
        let earlier = earlier_log().replace("  - id: 1", "  - id: 2");
        assert_valid(&[(EARLIER, &earlier), (NAME, example)]);
    }
}
