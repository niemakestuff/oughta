use crate::helpers::init_cli_and_guides::*;

#[test]
fn audit_e0610_format_version() {
    let file = format!(".oughta/audits/{NAME}");
    let older = "the audit log has no `format_version`: it's from an older oughta, and this one reads only format version 1. Update it as `oughta help upgrade` says";
    // No format_version, whatever else the log has: an older oughta's log, with its old field.
    for text in [
        LOG.replace("format_version: 1\n", ""),
        LOG.replace("format_version: 1\n", "")
            .replace("checked_hash", "when_hash"),
    ] {
        assert_eq!(
            audit_error(NAME, &text).trim_end(),
            format!("E0610: {file}: {older}")
        );
    }
    assert_eq!(
        audit_error(NAME, &LOG.replace("format_version: 1", "format_version: 0")).trim_end(),
        format!(
            "E0610: {file}: `format_version` is 0, from an older oughta, and this one reads only format version 1. Update the log as `oughta help upgrade` says"
        )
    );
    assert_eq!(
        audit_error(
            NAME,
            &LOG.replace("format_version: 1", "format_version: 2")
                .replace("summary:", "a_new_field: x\nsummary:")
        )
        .trim_end(),
        format!(
            "E0610: {file}: `format_version` is 2, from a newer oughta, and this one reads only format version 1. Install a newer oughta"
        )
    );
}
