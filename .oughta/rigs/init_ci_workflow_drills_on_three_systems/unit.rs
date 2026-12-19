use super::*;

#[test]
fn the_workflow_is_pinned_to_this_version() {
    let pin = format!("download/v{}/", env!("CARGO_PKG_VERSION"));
    assert_eq!(WORKFLOW.matches(&pin).count(), 2);
}
