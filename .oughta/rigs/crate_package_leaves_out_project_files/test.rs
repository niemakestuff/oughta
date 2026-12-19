use crate::common;
use common::{file, root};

#[test]
fn crate_package_leaves_out_project_files() {
    let manifest = file("Cargo.toml");
    assert!(
        manifest.contains(
            "
include = [\"/src/**\", \"/docs/**\", \"/build.rs\", \"/Cargo.toml\", \"/Cargo.lock\", \"/README.md\", \"/CHANGELOG.md\", \"/LICENSE-MIT\", \"/LICENSE-APACHE\"]
"
        ),
        "Cargo.toml include"
    );
    assert!(!manifest.contains("\nexclude = "));
    // What cargo would really publish: nothing but those, plus the two files cargo adds.
    let out = std::process::Command::new(env!("CARGO"))
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let listed = String::from_utf8_lossy(&out.stdout).replace('\\', "/");
    let mut tops: Vec<&str> = listed
        .lines()
        .map(|l| l.split('/').next().unwrap())
        .collect();
    tops.dedup();
    assert_eq!(
        tops,
        [
            ".cargo_vcs_info.json",
            "CHANGELOG.md",
            "Cargo.lock",
            "Cargo.toml",
            "Cargo.toml.orig",
            "LICENSE-APACHE",
            "LICENSE-MIT",
            "README.md",
            "build.rs",
            "docs",
            "src"
        ]
    );
}
