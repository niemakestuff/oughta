use crate::common;
use crate::helpers::init::*;
use common::{oughta, read};

#[test]
fn init_workflow_cancels_superseded_runs() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = read(p, WORKFLOW);
    // One group per workflow and branch or pull request; a newer run cancels the older one.
    assert!(
        workflow.contains(
            "\nconcurrency:\n  group: ${{ github.workflow }}-${{ github.ref }}\n  cancel-in-progress: true\n"
        ),
        "{workflow}"
    );
}
