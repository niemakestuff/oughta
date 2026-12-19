use crate::common;
use crate::helpers::release::*;
use common::assert_has;

#[test]
fn npm_launcher_downloads_nothing() {
    let package: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(package["name"], "oughta");
    assert_eq!(package["bin"]["oughta"], "bin/oughta.js");
    assert!(
        package.get("scripts").is_none(),
        "npm/package.json has scripts"
    );
    let optional: Vec<&String> = package["optionalDependencies"]
        .as_object()
        .expect("optionalDependencies")
        .keys()
        .collect();
    let expected: Vec<String> = TARGETS
        .iter()
        .map(|(_, p)| format!("@oughta/{p}"))
        .collect();
    assert_eq!(optional, expected.iter().collect::<Vec<_>>());
    let launcher = file("npm/bin/oughta.js");
    assert_has(
        "npm/bin/oughta.js",
        &launcher,
        &[
            "require.resolve(`@oughta/${key}/package.json`)",
            "spawn(exe, process.argv.slice(2), { stdio: \"inherit\" })",
        ],
    );
    for network in ["http", "fetch(", "download("] {
        assert!(
            !launcher.to_lowercase().contains(network),
            "the launcher mentions {network}"
        );
    }
    for (_, platform) in TARGETS {
        assert!(launcher.contains(&format!("\"{platform}\"")), "{platform}");
    }
}
