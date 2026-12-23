use crate::common;
use crate::helpers::init::*;
use crate::helpers::init_cli_and_guides::{assert_lines, stdout};
use common::{file, read};

/// The script of a workflow's one `run: |` step.
fn script(workflow: &str) -> String {
    let start = workflow.find("run: |\n").expect("a run step") + "run: |\n".len();
    workflow[start..].to_string()
}

#[test]
fn init_workflow_reruns_stranded_jobs() {
    let dir = common::project();
    let p = dir.path();
    let out = stdout(p, &["init", "--ci-setup", "github"]);
    assert!(
        out.contains(&format!("Created {RERUN_WORKFLOW}\n")),
        "{out}"
    );
    let rerun = read(p, RERUN_WORKFLOW);
    for needed in [
        "  workflow_run:\n    workflows: [oughta]\n    types: [requested, completed]\n",
        "\nconcurrency:\n  group: oughta-rerun-${{ github.event.workflow_run.id }}\n",
        "\npermissions:\n  actions: write\n  contents: read\n",
        "RUN: ${{ github.event.workflow_run.id }}",
    ] {
        assert!(rerun.contains(needed), "{needed} missing:\n{rerun}");
    }
    assert!(!rerun.contains("actions/checkout"), "{rerun}");
    // It can cancel and rerun runs, but not write to the repository: one permissions block, no
    // job-level one, and `actions: write` its only write access.
    assert_eq!(rerun.matches("permissions:").count(), 1, "{rerun}");
    assert_eq!(rerun.matches("write").count(), 1, "{rerun}");
    // The same steps as oughta's own rerun workflow.
    assert_eq!(
        script(&rerun),
        script(&file(".github/workflows/rerun.yml")),
        "the watcher steps differ from oughta's own"
    );
    // Only one of the two: init offers the other.
    std::fs::remove_file(p.join(RERUN_WORKFLOW)).unwrap();
    let out = stdout(p, &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "Didn't add .github/workflows/oughta-rerun.yml (`oughta init --ci-setup github` adds it).",
        ],
    );
    assert!(!p.join(RERUN_WORKFLOW).exists());
    let out = stdout(p, &["init", "--ci-setup", "github"]);
    assert_lines(
        "init",
        &out,
        &["Created .github/workflows/oughta-rerun.yml"],
    );
    assert_eq!(read(p, RERUN_WORKFLOW), rerun);
    // The other way round: only the rerun workflow, so init offers oughta.yml.
    let workflow = read(p, WORKFLOW);
    std::fs::remove_file(p.join(WORKFLOW)).unwrap();
    let out = stdout(p, &["init"]);
    assert_lines(
        "init",
        &out,
        &["Didn't add .github/workflows/oughta.yml (`oughta init --ci-setup github` adds it)."],
    );
    assert!(!p.join(WORKFLOW).exists());
    let out = stdout(p, &["init", "--ci-setup", "github"]);
    assert_lines("init", &out, &["Created .github/workflows/oughta.yml"]);
    assert_eq!(read(p, WORKFLOW), workflow);
    assert_eq!(read(p, RERUN_WORKFLOW), rerun);
    // Both in place: nothing to say about CI.
    let out = stdout(p, &["init", "--ci-setup", "github"]);
    assert!(!out.contains("oughta-rerun.yml"), "{out}");
}
