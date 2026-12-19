use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::root;

#[test]
fn workflows_use_no_retired_runners() {
    // GitHub retired these hosted images: a job asking for one never runs.
    for label in [
        "macos-13",
        "macos-13-large",
        "macos-12-xlarge",
        "macos-10.15",
        "ubuntu-20.04",
        "ubuntu-16.04",
        "windows-2019",
        "windows-2012-r2",
    ] {
        assert!(retired_runner(label), "{label}");
    }
    for label in [
        "macos-14",
        "macos-15-intel",
        "macos-latest",
        "ubuntu-22.04",
        "ubuntu-24.04-arm",
        "windows-2022",
        "windows-11-arm",
        "windows-latest",
    ] {
        assert!(!retired_runner(label), "{label}");
    }
    let mut workflows = 0;
    for entry in std::fs::read_dir(root().join(".github/workflows")).unwrap() {
        let path = entry.unwrap().path();
        let workflow = std::fs::read_to_string(&path).unwrap();
        workflows += 1;
        for word in workflow.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.')) {
            assert!(!retired_runner(word), "{} runs on {word}", path.display());
        }
    }
    assert!(workflows >= 3, "found {workflows} workflows");
}
