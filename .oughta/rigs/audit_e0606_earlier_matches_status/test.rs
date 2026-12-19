use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0606_earlier_matches_status() {
    let file = format!(".oughta/audits/{NAME}");
    let earlier = earlier_log();
    let with = |status: &str, reference: Option<&str>| {
        let mut replacement = format!("status: {status}");
        if let Some(r) = reference {
            replacement.push_str(&format!("\n    earlier: {r}"));
        }
        LOG.replace("status: new", &replacement)
    };
    assert_error(
        &[
            (EARLIER, &earlier),
            (NAME, &with("new", Some("20261102T031500Z-m81q#1"))),
        ],
        &format!(
            "E0606: {file}: finding 1: `status` is new, so remove `earlier`: a new finding has no earlier one"
        ),
    );
    for status in ["still_open", "resolved"] {
        assert_error(
            &[(NAME, &with(status, None))],
            &format!(
                "E0606: {file}: finding 1: `status` is still_open or resolved, so `earlier` is required: the earlier finding, as `<audit id>#<finding id>`"
            ),
        );
    }
    for bad in [
        "20261102T031500Z-m81q",
        "20261102T031500Z-m81q#",
        "m81q#1",
        "20261102T031500Z-m81q#one",
        "20261102T031500Z-m81q.yaml#1",
    ] {
        assert_error(
            &[(EARLIER, &earlier), (NAME, &with("resolved", Some(bad)))],
            &format!(
                "E0606: {file}: finding 1: `earlier` must be `<audit id>#<finding id>`, like `20261102T031500Z-m81q#2`"
            ),
        );
    }
}
