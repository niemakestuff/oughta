use crate::common;
use crate::helpers::cli_and_workflows::workflow_jobs;
use common::file;

#[test]
fn release_pins_cargo_dist() {
    let release = file(".github/workflows/release.yml");
    let set: Vec<&str> = release
        .lines()
        .filter_map(|l| l.trim().strip_prefix("DIST_VERSION:"))
        .map(|v| v.trim().trim_matches('"'))
        .collect();
    assert_eq!(set.len(), 1, "release.yml sets DIST_VERSION once: {set:?}");
    let version = set[0];
    let pinned = file("dist-workspace.toml")
        .lines()
        .find_map(|l| l.trim().strip_prefix("cargo-dist-version = "))
        .expect("dist-workspace.toml sets cargo-dist-version")
        .trim_matches('"')
        .to_string();
    assert_eq!(
        version, pinned,
        "release.yml's DIST_VERSION is dist-workspace.toml's cargo-dist-version"
    );
    let parts: Vec<&str> = version.split('.').collect();
    assert!(
        parts.len() == 3 && parts.iter().all(|p| p.parse::<u32>().is_ok()),
        "DIST_VERSION is an exact version: {version}"
    );
    // Every job that runs dist installs that version's prebuilt release and checks it's the one
    // running, before its first dist command.
    let download =
        "\"https://github.com/axodotdev/cargo-dist/releases/download/v$DIST_VERSION/$asset\"";
    let runs = "test \"$(dist --version)\" = \"cargo-dist $DIST_VERSION\"";
    let mut jobs = 0;
    for (name, job) in workflow_jobs(&release) {
        let Some(build) = job.find("dist build") else {
            continue;
        };
        jobs += 1;
        let fetched = job.find(download);
        let checked = job.find(runs);
        assert!(
            fetched.is_some_and(|f| checked.is_some_and(|c| f < c && c < build)),
            "the {name} job doesn't install dist $DIST_VERSION before it builds"
        );
    }
    assert!(jobs >= 2, "every job that builds installs dist");
}
