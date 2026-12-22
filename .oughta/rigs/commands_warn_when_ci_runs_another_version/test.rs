use crate::common;
use crate::init_workflow_installs_the_project_version::{
    bash, choose, has_node, package_lock, pinned, step_script, uv_lock,
};
use common::{oughta, output, read, write};

const WORKFLOW: &str = ".github/workflows/oughta.yml";

/// The lines of `oughta ARGS`'s stderr that are warnings, after checking that stdout has none.
fn warnings(dir: &std::path::Path, args: &[&str]) -> Vec<String> {
    let (_, out, err) = output(dir, args);
    assert!(!out.contains("warning"), "oughta {args:?} stdout: {out}");
    err.lines()
        .filter(|l| l.starts_with("warning:"))
        .map(str::to_string)
        .collect()
}

#[test]
fn commands_warn_when_ci_runs_another_version() {
    let version = env!("CARGO_PKG_VERSION");
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", common::PASSING_RIG);
    let commands: [&[&str]; 6] = [
        &["run"],
        &["drill"],
        &["status"],
        &["status", "--format", "json"],
        &["lock"],
        &["history"],
    ];

    // No workflow: no warning.
    for args in commands {
        assert_eq!(warnings(p, args), Vec::<String>::new(), "{args:?}");
    }
    // The workflow this oughta writes installs this version: no warning.
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let template = read(p, WORKFLOW);
    for args in commands {
        assert_eq!(warnings(p, args), Vec::<String>::new(), "{args:?}");
    }
    // Pinned to another version: one line on stderr from every command that loads the project,
    // and JSON stays JSON.
    let other = template.replace(
        &format!("OUGHTA_VERSION: \"{version}\""),
        "OUGHTA_VERSION: \"0.0.1\"",
    );
    write(p, WORKFLOW, &other);
    for args in commands {
        let found = warnings(p, args);
        assert_eq!(found.len(), 1, "{args:?}: {found:?}");
        assert!(
            found[0].starts_with("warning: CI runs oughta 0.0.1, pinned in "),
            "{found:?}"
        );
    }
    let (_, json, _) = output(p, &["status", "--format", "json"]);
    serde_json::from_str::<serde_json::Value>(&json).unwrap();
    for args in [&["help"][..], &["--version"][..]] {
        assert_eq!(warnings(p, args), Vec::<String>::new(), "{args:?}");
    }

    // A workflow without OUGHTA_VERSION, from an older oughta, pinned only in its installer URLs:
    // no warning, whatever the lockfile says, and oughta init replaces it.
    let old = "name: oughta\n\non:\n  push:\n  pull_request:\n\njobs:\n  drill:\n    runs-on: ubuntu-latest\n    steps:\n      - name: Install oughta\n        run: curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v0.0.2/oughta-installer.sh | sh\n      - run: oughta drill\n";
    write(p, WORKFLOW, old);
    assert_eq!(warnings(p, &["status"]), Vec::<String>::new());
    write(p, "package-lock.json", &package_lock(Some("1.2.3")));
    assert_eq!(warnings(p, &["status"]), Vec::<String>::new());
    write(p, "package-lock.json", &package_lock(Some(version)));
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    assert_eq!(read(p, WORKFLOW), template);
    assert_eq!(warnings(p, &["status"]), Vec::<String>::new());
    std::fs::remove_file(p.join("package-lock.json")).unwrap();

    // The version is found as the workflow's own step finds it.
    let Some(bash) = bash() else {
        println!("bash isn't installed; skipped");
        return;
    };
    if !has_node() {
        println!("node isn't installed; skipped");
        return;
    }
    write(p, WORKFLOW, &other);
    let script = step_script(&other, "Choose oughta's version");
    let layouts: Vec<Vec<(&str, String)>> = vec![
        vec![],
        vec![("package-lock.json", package_lock(Some("1.2.3")))],
        vec![("package-lock.json", package_lock(Some(version)))],
        vec![("package-lock.json", package_lock(None))],
        vec![("package-lock.json", "{ not json".into())],
        vec![("uv.lock", uv_lock(Some("4.5.6")))],
        vec![("uv.lock", uv_lock(Some(version)).replace('\n', "\r\n"))],
        vec![("uv.lock", uv_lock(None))],
        vec![
            ("package-lock.json", package_lock(None)),
            ("uv.lock", uv_lock(Some("4.5.6"))),
        ],
        vec![
            ("package-lock.json", package_lock(Some("1.2.3"))),
            ("uv.lock", uv_lock(Some(version))),
        ],
    ];
    for files in layouts {
        for (name, text) in &files {
            write(p, name, text);
        }
        let (ci, from) = choose(&bash, &script, p, &pinned(&other)).unwrap();
        let found = warnings(p, &["status"]);
        if ci == version {
            assert_eq!(found, Vec::<String>::new(), "{files:?}");
        } else {
            let source = if from == WORKFLOW {
                format!("pinned in {WORKFLOW}")
            } else {
                format!("from {from}")
            };
            let start = format!("warning: CI runs oughta {ci}, {source}, and this is {version}: ");
            assert_eq!(found.len(), 1, "{files:?}: {found:?}");
            assert!(found[0].starts_with(&start), "{files:?}: {found:?}");
        }
        for (name, _) in &files {
            std::fs::remove_file(p.join(name)).unwrap();
        }
    }
}
