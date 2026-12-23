use crate::common;
use common::oughta;
use std::path::Path;

/// The released versions the sample logs stand for, by their `environment.oughta_version`.
const SAMPLE_VERSIONS: [&str; 2] = ["0.1.0", "0.1.1"];

/// A sample per released version, valid in the current format. Before 1.0 a format change
/// rewrites the samples rather than keeping old logs readable.
#[test]
fn sample_logs_stay_valid() {
    let dir = common::project();
    let p = dir.path();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let changelog = std::fs::read_to_string(root.join("CHANGELOG.md")).unwrap();
    let released: Vec<&str> = changelog
        .lines()
        .filter_map(|l| l.strip_prefix("## [")?.split(']').next())
        .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    let mut versions = Vec::new();
    for entry in std::fs::read_dir(root.join(".oughta/shared/rust/samples/audits")).unwrap() {
        let path = entry.unwrap().path();
        // Only *.yaml files are logs: a sample named otherwise would never be checked.
        assert_eq!(
            path.extension().and_then(|e| e.to_str()),
            Some("yaml"),
            "{path:?}"
        );
        let text = std::fs::read_to_string(&path).unwrap();
        let version = text
            .split_once("oughta_version: ")
            .and_then(|(_, rest)| rest.split([' ', '}', '\n']).next())
            .unwrap_or_else(|| panic!("{path:?} names no oughta_version"))
            .to_string();
        assert!(
            released.contains(&version.as_str()),
            "{path:?} stands for {version}, not a released version: {released:?}"
        );
        versions.push(version);
        std::fs::copy(
            &path,
            p.join(".oughta/audits").join(path.file_name().unwrap()),
        )
        .unwrap();
    }
    versions.sort();
    assert_eq!(versions, SAMPLE_VERSIONS);
    oughta(p).arg("status").assert().success();
}
