use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0605_unfinished_reason_iff_unfinished() {
    let file = format!(".oughta/audits/{NAME}");
    assert_error(
        &[(NAME, &LOG.replace("finished: true", "finished: false"))],
        &format!(
            "E0605: {file}: `finished` is false, so `unfinished_reason` is required: say why the audit stopped"
        ),
    );
    assert_error(
        &[(
            NAME,
            &LOG.replace("finished: true", "finished: true\nunfinished_reason: none"),
        )],
        &format!("E0605: {file}: `finished` is true, so remove `unfinished_reason`"),
    );
}
