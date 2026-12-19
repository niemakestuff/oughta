use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0601_names_file_line_and_field() {
    let file = format!(".oughta/audits/{NAME}");
    let cases = [
        // An unknown field, with its line.
        (LOG.replace("summary:", "extra: 1\nsummary:"), "extra", true),
        // A missing field.
        (
            LOG.replace("summary: Nothing to fix.\n", ""),
            "summary",
            false,
        ),
        // A value of the wrong type.
        (
            LOG.replace("scope: [billing]", "scope: billing"),
            "scope",
            true,
        ),
        (LOG.replace("  - id: 1", "  - id: one"), "id", true),
        // An empty value where a string goes.
        (
            LOG.replace("evidence: Checks every part of the intent.", "evidence:"),
            "evidence",
            true,
        ),
        // Invalid YAML and a duplicate key.
        (
            LOG.replace("summary: Nothing", "summary: [Nothing"),
            "",
            true,
        ),
        (
            LOG.replace("finished: true", "finished: true\nfinished: true"),
            "finished",
            true,
        ),
        // An empty log.
        (String::new(), "unexpected end of file", false),
    ];
    for (text, field, has_line) in cases {
        let (code, err) = check_logs(&[(NAME, &text)]);
        assert_eq!(code, 2, "{err}");
        let prefix = format!("E0601: {file}");
        assert!(err.starts_with(&prefix), "{err}");
        let rest = &err[prefix.len()..];
        if has_line {
            let line: String = rest
                .trim_start_matches(':')
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            assert!(
                rest.starts_with(':') && !line.is_empty(),
                "no line number: {err}"
            );
        }
        assert!(err.contains(": not a valid audit log: "), "{err}");
        assert!(err.contains(field), "want {field}: {err}");
        // The position is given once, before the message.
        let message = err.split(": not a valid audit log: ").nth(1).unwrap();
        assert!(
            !message.contains("line") && !message.contains("column"),
            "{err}"
        );
        // Written for the log's author, not in the parser's Rust terms.
        for rust in ["Option<", "u64", "deserialize", "DuplicateKeyPolicy"] {
            assert!(!message.contains(rust), "{err}");
        }
        assert!(
            err.ends_with(". Fix it; `oughta help audit` lists the fields"),
            "{err}"
        );
    }
}
