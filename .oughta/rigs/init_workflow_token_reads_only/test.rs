use crate::common;
use crate::helpers::init::*;
use common::{oughta, read};

#[test]
fn init_workflow_token_reads_only() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = read(p, WORKFLOW);
    // Top level, so every job gets it; nothing grants more.
    assert!(
        workflow.contains("\npermissions:\n  contents: read\n"),
        "{workflow}"
    );
    assert_eq!(workflow.matches("permissions:").count(), 1, "{workflow}");
    assert!(!workflow.contains("write"), "{workflow}");
}
