use crate::helpers::cli_and_workflows::*;

#[test]
fn audit_finding_ids_whole_numbers() {
    let zero = LOG.replace("  - id: 1", "  - id: 0");
    assert_eq!(check_log(&zero).0, 0, "0 is an id");
    for id in ["-1", "1.5", "one"] {
        assert_e0601(&LOG.replace("  - id: 1", &format!("  - id: {id}")), "id");
    }
}
