use crate::helpers::docs_behaviors::*;

#[test]
fn audit_environment_has_three_fields() {
    for extra in ["hostname: box", "user: me", "path: /usr/bin"] {
        let text = LOG.replace("os: linux", &format!("os: linux, {extra}"));
        let field = extra.split(':').next().unwrap();
        assert_code(&[(NAME, &text)], "E0601", &[NAME, field]);
    }
    for missing in [
        "os: linux, ",
        "architecture: x86_64, ",
        ", oughta_version: 1.4.0",
    ] {
        let field = missing.trim_start_matches(", ").split(':').next().unwrap();
        assert_code(
            &[(NAME, &LOG.replace(missing, ""))],
            "E0601",
            &[NAME, field],
        );
    }
}
