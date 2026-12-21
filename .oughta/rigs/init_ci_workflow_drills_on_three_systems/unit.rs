use super::*;

#[test]
fn the_workflow_is_pinned_to_this_version() {
    let pin = format!("\n  OUGHTA_VERSION: \"{}\"\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(WORKFLOW.matches(&pin).count(), 1);
    assert_eq!(WORKFLOW.matches(env!("CARGO_PKG_VERSION")).count(), 1);
}
