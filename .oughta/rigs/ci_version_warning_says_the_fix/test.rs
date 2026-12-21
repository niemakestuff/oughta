use crate::common;
use crate::init_workflow_installs_the_project_version::{package_lock, uv_lock};
use common::{oughta, output, read, write};

const WORKFLOW: &str = ".github/workflows/oughta.yml";

/// The warning `oughta status` prints with the workflow pinned to `pin` and `files` written.
fn warning(pin: &str, files: &[(&str, String)]) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = read(p, WORKFLOW).replace(
        &format!("OUGHTA_VERSION: \"{version}\""),
        &format!("OUGHTA_VERSION: \"{pin}\""),
    );
    write(p, WORKFLOW, &workflow);
    for (name, text) in files {
        write(p, name, text);
    }
    let (code, _, err) = output(p, &["status"]);
    assert_eq!(code, 0, "{err}");
    err
}

#[test]
fn ci_version_warning_says_the_fix() {
    let v = env!("CARGO_PKG_VERSION");
    let pinned = format!(
        "warning: CI runs oughta 0.1.0, pinned in .github/workflows/oughta.yml, and this is {v}: run `oughta init` to update the workflow.\n"
    );
    let npm = format!(
        "warning: CI runs oughta 0.1.0, from package-lock.json, and this is {v}: run oughta through the project (`npx oughta`), or update package-lock.json (`npm install --save-dev oughta@{v}`).\n"
    );
    let uv = format!(
        "warning: CI runs oughta 0.1.0, from uv.lock, and this is {v}: run oughta through the project (`uv run oughta`), or update uv.lock (`uv add --dev oughta=={v}`).\n"
    );
    assert_eq!(warning("0.1.0", &[]), pinned);
    assert_eq!(
        warning(v, &[("package-lock.json", package_lock(Some("0.1.0")))]),
        npm
    );
    assert_eq!(warning(v, &[("uv.lock", uv_lock(Some("0.1.0")))]), uv);

    // The guide shows the pinned and package-lock.json lines as oughta prints them, for a
    // project on 0.2.0.
    let page = common::file("docs/cookbook/invoking.md");
    for line in [pinned, npm] {
        let shown = line.trim_end().replace(v, "0.2.0");
        assert!(
            page.lines().any(|l| l == shown),
            "docs/cookbook/invoking.md lacks the line\n{shown}"
        );
    }
}
