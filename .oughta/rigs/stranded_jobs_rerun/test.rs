use crate::common;
use common::{assert_has, file};

#[test]
fn stranded_jobs_rerun() {
    let rerun = file(".github/workflows/rerun.yml");
    assert_has(
        "rerun.yml",
        &rerun,
        &[
            // After every CI and release run, but only for push runs that didn't succeed, and
            // at most twice.
            "  workflow_run:\n    workflows: [ci, release]\n    types: [completed]\n",
            "github.event.workflow_run.event == 'push'",
            "github.event.workflow_run.conclusion != 'success'",
            "github.event.workflow_run.run_attempt < 3",
            // A stranded job: cancelled, with no runner and no steps.
            "select(.conclusion == \"cancelled\" and (.runner_name // \"\") == \"\" and (.steps | length) == 0)",
            // Only while the run's commit is still the head of its branch or tag.
            "gh api \"repos/$REPO/commits/$REF\" --jq .sha",
            "test \"$head\" = \"$SHA\"",
            "gh run rerun \"$RUN\" --failed --repo \"$REPO\"",
            // It can rerun runs and nothing else.
            "\npermissions:\n  actions: write\n  contents: read\n",
        ],
    );
    assert!(
        !rerun.contains("actions/checkout"),
        "rerun.yml runs no code from the repository"
    );
    for value in ["head_branch", "head_sha", "id"] {
        assert!(
            !rerun.contains(&format!("run: ${{{{ github.event.workflow_run.{value}"))
                && rerun.contains(&format!("${{{{ github.event.workflow_run.{value} }}}}")),
            "{value} reaches the script through env only"
        );
    }
}
