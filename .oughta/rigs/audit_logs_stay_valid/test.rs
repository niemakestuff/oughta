use crate::common;
use common::oughta;
use std::path::Path;

/// The format only gains optional fields: logs from every released format stay valid.
#[test]
fn fixture_logs_stay_valid() {
    let dir = common::project();
    let p = dir.path();
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".oughta/shared/rust/fixtures/audits");
    let mut copied = 0;
    for entry in std::fs::read_dir(fixtures).unwrap() {
        let path = entry.unwrap().path();
        // Only *.yaml files are logs: a fixture named otherwise would never be checked.
        assert_eq!(
            path.extension().and_then(|e| e.to_str()),
            Some("yaml"),
            "{path:?}"
        );
        std::fs::copy(
            &path,
            p.join(".oughta/audits").join(path.file_name().unwrap()),
        )
        .unwrap();
        copied += 1;
    }
    assert!(copied > 0, "no fixture audit logs");
    oughta(p).arg("status").assert().success();
}
