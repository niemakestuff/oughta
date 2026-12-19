use crate::common;
use common::{assert_has, oughta};

#[test]
fn init_ci_workflow_installs_a_pinned_release() {
    let dir = common::project();
    oughta(dir.path())
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = common::read(dir.path(), ".github/workflows/oughta.yml");
    let version = env!("CARGO_PKG_VERSION");
    assert_has(
        "oughta.yml",
        &workflow,
        &[
            &format!(
                "        if: runner.os != 'Windows'\n        run: curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.sh | sh\n"
            ),
            &format!(
                "        if: runner.os == 'Windows'\n        run: powershell -ExecutionPolicy Bypass -c \"irm https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.ps1 | iex\"\n"
            ),
        ],
    );
    assert_eq!(
        workflow.matches("oughta-installer").count(),
        2,
        "{workflow}"
    );
    for needs in ["setup-node", "setup-python", "npm ", "npx ", "pip ", "uvx "] {
        assert!(!workflow.contains(needs), "the workflow uses {needs}");
    }
}
