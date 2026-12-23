use crate::common;
use common::{assert_has, root};

#[test]
fn ci_reads_oughts_with_the_build_under_test() {
    let ci = std::fs::read_to_string(root().join(".github/workflows/ci.yml"))
        .unwrap()
        .replace("\r\n", "\n");
    // No released oughta: nothing is installed from a tag, a registry or an installer.
    for installed in [
        "cargo install",
        "--tag v",
        "oughta-installer",
        "npm ",
        "pip ",
    ] {
        assert!(
            !ci.contains(installed),
            "ci.yml installs oughta: {installed}"
        );
    }
    // The binary cargo test --no-run built is copied out of target/, where the rigs' own builds
    // would replace it while it runs, into the runner's temporary directory, and put on the path.
    let copy = "        run: |
          mkdir -p \"$RUNNER_TEMP/oughta/bin\"
          cp target/debug/oughta$(test \"$RUNNER_OS\" = Windows && echo .exe) \"$RUNNER_TEMP/oughta/bin/\"
          echo \"$RUNNER_TEMP/oughta/bin\" >> \"$GITHUB_PATH\"
";
    assert_has("ci.yml", &ci, &[copy]);
    let tests = ci
        .find("run: cargo test --no-run ")
        .expect("ci.yml builds the tests");
    let copied = ci.find(copy).unwrap();
    assert!(tests < copied, "the copy is made after the tests are built");
    // The lines that run oughta on its own oughts: drill tool, run tool and run canary, each the
    // copy on the path, after it's there.
    let oughta_steps: Vec<(usize, &str)> = ci
        .lines()
        .scan(0, |at, l| {
            let start = *at;
            *at += l.len() + 1;
            Some((start, l.trim()))
        })
        .filter(|(_, l)| {
            ["drill tool", "run tool", "run canary"]
                .iter()
                .any(|s| l.contains(s))
        })
        .filter(|(_, l)| !l.starts_with("- name:") && !l.starts_with('#'))
        .collect();
    assert_eq!(oughta_steps.len(), 3, "{oughta_steps:?}");
    for (at, step) in oughta_steps {
        assert!(
            step.starts_with("oughta ") || step.starts_with("run: oughta "),
            "{step}"
        );
        assert!(at > copied, "{step} runs before the build is on the path");
    }
}
