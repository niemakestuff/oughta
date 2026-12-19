use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0602_file_name_is_the_id() {
    assert_valid(&[("20261217T084700Z-0a9z.yaml", LOG)]);
    for name in [
        "audit.yaml",
        "20261217T084700Z-K3F9.yaml",
        "20261217T084700Z-k3f.yaml",
        "20261217T084700Z-k3f9x.yaml",
        "20261217T084700-k3f9.yaml",
        "20261217T084700Z_k3f9.yaml",
        "2026-12-17T084700Z-k3f9.yaml",
    ] {
        assert_error(
            &[(name, LOG)],
            &format!(
                "E0602: .oughta/audits/{name}: an audit log's file name is its ID: its start time in UTC, `-` and four lowercase letters or digits, like `20261217T084700Z-k3f9.yaml`. Rename the file to match its `started_at`"
            ),
        );
    }
}
