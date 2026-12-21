use crate::common;
use common::{assert_has, file};

#[test]
fn stranded_jobs_rerun() {
    let rerun = file(".github/workflows/rerun.yml");
    assert_has(
        "rerun.yml",
        &rerun,
        &[
            // Alongside every CI and release run, from the start, for its first two attempts.
            "  workflow_run:\n    workflows: [ci, release]\n    types: [requested]\n",
            "github.event.workflow_run.run_attempt == 1",
            // Stranded: queued with no runner for 3 minutes.
            "limit=180",
            "select(.status == \"queued\" and (.runner_name // \"\") == \"\" and (now - (.created_at | fromdate)) > $limit)",
            // Acts once no other job runs: cancels, waits for the run to end, reruns.
            "if [ \"$stranded\" -gt 0 ] && [ \"$busy\" = 0 ]; then",
            "gh run cancel \"$RUN\" --repo \"$REPO\"",
            "gh run rerun \"$RUN\" --failed --repo \"$REPO\"",
            // At most twice, each rerun watched the same way.
            "if [ \"$reruns\" = 2 ]; then",
            "reruns=$((reruns + 1))",
            "until [ \"$(gh api \"repos/$REPO/actions/runs/$RUN\" --jq .status)\" != completed ]",
            // A job that failed on its own makes the run fail anyway: no rerun.
            "failed=$(jq '[.jobs[] | select(.conclusion == \"failure\")] | length' <<< \"$jobs\")",
            "if [ \"$failed\" -gt 0 ]; then echo \"a job failed: not rerunning\"; exit 0; fi",
            // Stops when the run ends, or when all that's left waits for an approval.
            "if [ \"$status\" = completed ]; then",
            "if [ \"$waiting\" -gt 0 ] && [ \"$queued\" = 0 ] && [ \"$busy\" = 0 ]; then",
            // It can cancel and rerun runs, and nothing else.
            "\npermissions:\n  actions: write\n  contents: read\n",
        ],
    );
    assert!(
        !rerun.contains("actions/checkout"),
        "rerun.yml runs no code from the repository"
    );
    assert!(
        rerun.contains("RUN: ${{ github.event.workflow_run.id }}")
            && !rerun.contains("head_branch"),
        "only the run's id reaches the script, through env"
    );
}
