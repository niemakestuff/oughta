use crate::common;
use crate::helpers::wording::*;
use common::file;

#[test]
fn package_metadata_uses_the_project_wording() {
    let manifest = file("Cargo.toml");
    let release = file(".github/workflows/release.yml");
    // One name everywhere: the crate, the npm package and the wheels.
    assert!(manifest.contains("[package]\nname = \"oughta\"\n"));
    assert!(release.contains("Name: oughta\\n"), "the wheel's name");
    assert!(manifest.contains(&format!("description = \"{SHORT_DESCRIPTION}\"")));
    let keywords = "[\"testing\", \"specification\", \"agents\", \"cli\", \"verification\"]";
    assert!(
        manifest.contains(&format!("keywords = {keywords}")),
        "Cargo.toml keywords"
    );
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(npm["name"], "oughta");
    assert_eq!(npm["description"], SHORT_DESCRIPTION);
    assert_eq!(
        npm["keywords"],
        serde_json::json!(["testing", "specification", "agents", "cli", "verification"])
    );
    assert!(
        release.contains(&format!("Summary: {SHORT_DESCRIPTION}")),
        "the wheel's Summary"
    );
    let dir = tempfile::tempdir().unwrap();
    let help = stdout(dir.path(), &["--help"]);
    assert_eq!(help.lines().next(), Some(SHORT_DESCRIPTION));
}
