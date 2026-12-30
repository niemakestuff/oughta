use crate::common;
use common::root;

#[test]
fn benchmark_kept_as_a_skill() {
    let skill = root().join(".agents/skills/benchmark");
    let text = std::fs::read_to_string(skill.join("SKILL.md"))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(
        text.starts_with("---\nname: benchmark\n"),
        "SKILL.md isn't named benchmark"
    );
    for file in [
        "harness/run_batch.py",
        "harness/run_trial.py",
        "harness/score_trial.py",
        "harness/report.py",
        "DESIGN.md",
        "RESULTS.md",
    ] {
        assert!(skill.join(file).is_file(), "{file} missing");
    }
    let mut tasks = 0;
    for entry in std::fs::read_dir(skill.join("tasks")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !path.is_dir() || name.starts_with('_') || name == "__pycache__" {
            continue;
        }
        assert!(
            path.join("requests.json").is_file(),
            "task {name} has no requests.json"
        );
        tasks += 1;
    }
    assert!(tasks > 0, "no tasks");
    let results = std::fs::read_to_string(skill.join("RESULTS.md")).unwrap();
    assert!(
        results.contains("2026-12"),
        "RESULTS.md isn't the December 2026 run"
    );
}
